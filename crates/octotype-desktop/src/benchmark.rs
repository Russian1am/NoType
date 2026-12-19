use super::*;
pub(super) fn schedule(
    main: glib::MainLoop,
    p: Rc<Practice>,
    start: Instant,
    created: Duration,
    ready: Duration,
) {
    glib::timeout_add_local_once(Duration::from_millis(250), move || {
        let Some(first) = p.area.imp().first.get() else {
            main.quit();
            return;
        };
        println!(
            "startup_to_window_ms {:.4}\nstartup_to_input_ready_ms {:.4}\nstartup_to_first_draw_ms {:.4}",
            created.as_secs_f64() * 1000.,
            ready.as_secs_f64() * 1000.,
            first.duration_since(start).as_secs_f64() * 1000.
        );
        for line in std::fs::read_to_string("/proc/self/smaps_rollup")
            .unwrap_or_default()
            .lines()
        {
            if line.starts_with("Rss:") || line.starts_with("Pss:") {
                let mut parts = line.split_whitespace();
                let name = parts.next().unwrap().trim_end_matches(':').to_lowercase();
                let kib = parts.next().unwrap().parse::<f64>().unwrap();
                println!("{name}_mib {:.3}", kib / 1024.);
            }
        }
        let finish = move || {
            let text = p
                .area
                .imp()
                .session
                .borrow()
                .as_ref()
                .unwrap()
                .target
                .clone();
            for ch in text {
                // GDK maps Cyrillic keysyms differently from Unicode.
                let key = benchmark_key(ch);
                p.key(key, 38, gdk::ModifierType::empty(), false);
                p.key(key, 38, gdk::ModifierType::empty(), true);
            }
            assert_eq!(
                p.area.imp().session.borrow().as_ref().unwrap().m.accuracy(),
                1.
            );
            let mut samples = p.samples.borrow_mut();
            samples.sort_unstable_by(f64::total_cmp);
            for q in [50, 95, 99] {
                println!(
                    "key_event_handler_p{q}_us {:.4}",
                    samples[samples.len() * q / 100]
                )
            }
            main.quit()
        };
        if env::var_os("OCTOTYPE_IDLE").is_some() {
            let mark = Instant::now();
            let cpu = cpu_ticks();
            glib::timeout_add_local_once(Duration::from_secs(2), move || {
                let hz = env::var("OCTOTYPE_IDLE").unwrap().parse::<f64>().unwrap();
                println!(
                    "idle_cpu_percent {:.3}",
                    100. * (cpu_ticks() - cpu) as f64 / hz / mark.elapsed().as_secs_f64()
                );
                finish()
            });
        } else {
            finish()
        }
    });
}
fn benchmark_key(ch: char) -> gdk::Key {
    if ch == ' ' {
        return gdk::Key::space;
    }
    let names = [
        "a", "be", "ve", "ghe", "de", "ie", "zhe", "ze", "i", "shorti", "ka", "el", "em", "en",
        "o", "pe", "er", "es", "te", "u", "ef", "ha", "tse", "che", "sha", "shcha", "hardsign",
        "yeru", "softsign", "e", "yu", "ya", "io",
    ];
    let name = match ch {
        '-' => "minus".to_owned(),
        '\'' => "apostrophe".to_owned(),
        _ => format!("Cyrillic_{}", names[usize::from(code(ch) - 128)]),
    };
    let k = gdk::Key::from_name(name).expect("benchmark keysym");
    assert_eq!(k.to_unicode(), Some(ch));
    k
}
fn cpu_ticks() -> u64 {
    std::fs::read_to_string("/proc/self/stat")
        .unwrap()
        .rsplit_once(')')
        .unwrap()
        .1
        .split_whitespace()
        .skip(11)
        .take(2)
        .map(|v| v.parse::<u64>().unwrap())
        .sum()
}
