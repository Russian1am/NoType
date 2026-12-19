//! A lazy, local CPU worker. Audio data never travels over the control pipe.
use serde_json::Value;
use std::{
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
    thread,
    time::Duration,
};

const WORKER: &str = concat!(include_str!("download.py"), "\n", include_str!("engine.py"));
const MANIFEST: &str = include_str!("assets.json");

pub struct Worker {
    tx: Option<SyncSender<Value>>,
    pub events: Receiver<Value>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    /// Invoke on demand, after entering the audio screen. Missing Python,
    /// unsupported hardware and early worker exits arrive on the event queue.
    pub fn spawn(root: PathBuf, language: &'static str) -> Self {
        let (tx, rx) = mpsc::sync_channel(32);
        let (notify, events) = mpsc::channel();
        let thread = thread::spawn(move || {
            let result = supervise(root, language, rx, notify.clone());
            if let Err(e) = result {
                let _ = notify.send(serde_json::json!({"event":"error","text":e.to_string()}));
            }
            let _ = notify.send(serde_json::json!({"event":"closed"}));
        });
        Self {
            tx: Some(tx),
            events,
            thread: Some(thread),
        }
    }

    /// The caller retains the command on backpressure.
    pub fn send(&self, msg: Value) -> Result<(), TrySendError<Value>> {
        self.tx.as_ref().unwrap().try_send(msg)
    }

    /// Dropping the handle schedules stop. Join explicitly during app shutdown.
    pub fn shutdown(mut self) {
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn supervise(
    root: PathBuf,
    language: &str,
    commands: Receiver<Value>,
    notify: mpsc::Sender<Value>,
) -> io::Result<()> {
    let mut child =
        Command::new(std::env::var_os("OCTOTYPE_PYTHON").unwrap_or_else(|| "python3".into()))
            .args(["-I", "-S", "-B", "-u", "-c", WORKER])
            .arg(root)
            .arg(MANIFEST)
            .arg(language)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
    let stdout = child.stdout.take().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Ok(msg) = serde_json::from_str::<Value>(&line)
                && notify.send(msg).is_err()
            {
                break;
            }
        }
    });
    let outcome = (|| {
        loop {
            match commands.recv_timeout(Duration::from_millis(100)) {
                Ok(msg) => writeln!(stdin, "{msg}")?,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(status) = child.try_wait()? {
                        return if status.success() {
                            Ok(())
                        } else {
                            Err(io::Error::other(format!("Audio process exited: {status}")))
                        };
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        let _ = writeln!(stdin, "{{\"cmd\":\"quit\"}}");
        drop(stdin);
        for _ in 0..30 {
            if child.try_wait()?.is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    })();
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Instant;

    fn until(worker: &Worker, name: &str) -> Value {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            let msg = worker
                .events
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
            assert!(msg["event"] != "error" && msg["event"] != "closed", "{msg}");
            if msg["event"] == name {
                return msg;
            }
        }
    }

    #[test]
    #[ignore = "explicitly downloads a voice into OCTOTYPE_TEST_VOICES. Use SDL_AUDIODRIVER=dummy"]
    fn english_cpu_pipeline() {
        let Some(root) = std::env::var_os("OCTOTYPE_TEST_VOICES") else {
            eprintln!("Set OCTOTYPE_TEST_VOICES to enable the download test");
            return;
        };
        assert_eq!(std::env::var("SDL_AUDIODRIVER").unwrap(), "dummy");
        let root = PathBuf::from(root);
        let installed = root.join("en").exists();
        let worker = Worker::spawn(root, "en");
        if !installed {
            until(&worker, "state");
            worker.send(json!({"cmd":"download"})).unwrap();
        }
        eprintln!("{}", until(&worker, "ready"));
        let first = json!({"cmd":"plan","round":1,"version":1,"voice":0,"speed":100,
            "plan":[[0,"hello world"],[1,"day and night"],[2,"do my best"]]});
        worker.send(first.clone()).unwrap();
        for index in 0..2 {
            let event = until(&worker, "generated");
            eprintln!("{event}");
            assert_eq!(event["index"], index);
        }
        assert_eq!(until(&worker, "playing")["index"], 0);
        assert_eq!(until(&worker, "generated")["index"], 2);
        let mut changed = first;
        changed["version"] = json!(2);
        changed["voice"] = json!(1);
        changed["speed"] = json!(115);
        worker.send(changed.clone()).unwrap();
        assert_eq!(until(&worker, "generated")["index"], 1);
        worker.send(json!({"cmd":"replay"})).unwrap();
        let replay = until(&worker, "playing");
        assert_eq!(replay["speaker"], 0);
        assert_eq!(replay["replay"], true);
        for index in 0..3 {
            changed["completed"] = json!(index);
            changed["mistake"] = json!(index == 0);
            changed["plan"].as_array_mut().unwrap().remove(0);
            worker.send(changed.clone()).unwrap();
            if index < 2 {
                assert_eq!(until(&worker, "playing")["speaker"], 1);
            }
        }
        assert_eq!(until(&worker, "finished")["count"], 1);
        let mut review = json!({"cmd":"plan","round":2,"version":2,"voice":1,"speed":115,
            "plan":[[0,"hello world"]],"review":true});
        worker.send(review.clone()).unwrap();
        assert_eq!(until(&worker, "playing")["speaker"], 0);
        review["completed"] = json!(0);
        review["mistake"] = json!(false);
        review["plan"] = json!([]);
        worker.send(review).unwrap();
        assert_eq!(until(&worker, "finished")["cache"], 0);
        worker.shutdown();
    }
}
