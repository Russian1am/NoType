//! Transfer a complete autosave to the storage queue, or restore ownership on backpressure.
use super::*;

impl Practice {
    pub(super) fn batch(&self, finish: bool, force: bool) -> Option<Box<db::Batch>> {
        let mut binding = self.area.imp().session.borrow_mut();
        let s = binding.as_mut()?;
        let r = self.rules.get();
        let mode = MODES[r.mode];
        let c = self.config.borrow();
        if !force && s.events.is_empty() {
            return None;
        }
        if s.m.keys == 0
            && s.events.is_empty()
            && !matches!(mode, Mode::Transfer | Mode::Benchmark | Mode::Free)
        {
            return None;
        }
        let mut b = Box::new(db::Batch::take(s, mode, self.started.get(), finish));
        if let Some(details) = &mut b.details {
            details.parameters = db::Parameters {
                race: None,
                rhythm: None,
                words: r.words,
                seconds: if self.timed() { r.seconds } else { 0 },
                vocabulary: r.vocabulary,
                punctuation: if mode == Mode::Full {
                    r.full.punctuation
                } else {
                    r.punctuation
                },
                full: (mode == Mode::Full).then_some(r.full),
                visible: c.display.half.then_some(c.display.visible as usize),
                pixels: c.display.pixels,
            };
            if mode == Mode::Free && c.remember_free {
                details.target = Some(s.target.iter().collect());
            }
        }
        if !finish && mode == Mode::Free && c.remember_free {
            b.progress = Some(s.checkpoint());
        }
        if let Some(state) = &mut b.progress {
            state.seed = self.sel.borrow().as_ref()?.seed;

            state.last_us = self.micros();
        }
        if mode == Mode::Free || c.raw_days == 0 {
            b.keep_raw = false;
        }
        if mode == Mode::Exam {
            b.done = finish && (s.expired || (!self.timed() && s.complete())) && s.m.attempts > 0;
            if !b.done {
                b.details = None;
            }
        }
        if matches!(mode, Mode::Rhythm | Mode::Race) {
            self.add_game_result(&mut b, s);
        }
        Some(b)
    }
    pub(super) fn flush(&self, closing: bool) {
        let Some(ref w) = *self.worker.borrow() else {
            return;
        };
        let finish = closing
            && (matches!(self.mode(), Mode::Exam | Mode::Rhythm | Mode::Race)
                || self.complete()
                || self.mode() == Mode::Free && !self.config.borrow().remember_free);
        let Some(b) = self.batch(finish, closing) else {
            return;
        };
        if closing {
            if w.drain(b).is_err() {
                eprintln!("SQLite disconnected");
            }
        } else if let Err(e) = w.send(b) {
            use std::sync::mpsc::TrySendError::*;
            let (Full(b) | Disconnected(b)) = e;
            let mut binding = self.area.imp().session.borrow_mut();
            let s = binding.as_mut().unwrap();
            s.events = b.events;
            s.model.requeue(b.skills);
            drop(binding);
            self.backpressure.set(true);
            self.sync_gate();
            self.hint.set_text("Save queue full · Waiting for storage");
        } else if self.backpressure.replace(false) {
            self.sync_gate();
            self.refresh();
        }
    }
}
