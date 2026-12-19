//! Synthetic profiles only. Run from the repository root after ./setup.sh.
use octotype_core::{
    Mode,
    adaptive::Selector,
    corpus::Corpus,
    learner::Model,
    typing::{Key, Session},
};
use octotype_storage::Batch;
use std::{hint::black_box, path::Path, time::Instant};

fn measure(name: &str, count: usize, mut work: impl FnMut()) {
    let mut times = Vec::with_capacity(count);
    for _ in 0..count {
        let start = Instant::now();
        work();
        times.push(start.elapsed().as_nanos());
    }
    times.sort_unstable();
    println!(
        "{name},{},{},{}",
        times[count / 2],
        times[count * 95 / 100],
        times[count * 99 / 100]
    );
}
fn main() {
    println!("workload_ns,p50,p95,p99");
    for lang in ["ru", "en"] {
        let ru = lang == "ru";
        let mut sel = Selector::new(
            Corpus::open(Path::new(&format!("assets/corpus/compiled/{lang}.vtc")), ru).unwrap(),
            123,
        );
        sel.limit = 12000;
        sel.mode = Mode::Practice;
        let mut m = Model::default();
        measure(&format!("{lang}_practice_new_30"), 100, || {
            black_box(sel.block(&m, 100000, 30));
        });
        for i in 0..sel.corpus.size() {
            for g in octotype_core::grams(sel.corpus.word(i).unwrap().ids) {
                m.observe(g, i % 17 != 0, 130. + (i % 117) as f32, 1000);
            }
        }
        m.changes();
        for (mode, n) in [(Mode::Practice, 30), (Mode::Weak, 300), (Mode::Race, 300)] {
            sel.mode = mode;
            measure(
                &format!("{lang}_{mode:?}_{n}"),
                if mode == Mode::Weak { 40 } else { 120 },
                || {
                    black_box(sel.block(&m, 100000, n));
                },
            );
        }
    }
    let mut s = Session::new(&"word ".repeat(60), false, Model::default());
    for seconds in [0, 600, 3600] {
        s.speed = (1..=seconds).map(|i| 60. + (i % 17) as f64 / 17.).collect();
        let size = serde_json::to_vec(
            &Batch::take(&mut s, Mode::Practice, 1, false)
                .progress
                .unwrap(),
        )
        .unwrap()
        .len();
        eprintln!("Practice {seconds}s {size} bytes");
        measure(&format!("practice_save_{seconds}s"), 1000, || {
            let batch = Batch::take(&mut s, Mode::Practice, 1, false);
            black_box(serde_json::to_vec(batch.progress.as_ref().unwrap()).unwrap());
        });
    }
    let mut s = Session::new(&"a".repeat(20000), false, Model::default());
    let mut us = 0u64;
    let mut seed = 123u32;
    measure("jitter_typing_pair", 20000, || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        us += 80000 + (seed % 250000) as u64;
        let key = Key {
            us,
            ch: Some('a'),
            physical: 38,
            ..Default::default()
        };
        black_box(s.input(key, 1));
        black_box(s.input(
            Key {
                us: us + 10000,
                up: true,
                ..key
            },
            1,
        ));
        s.events.clear();
    });
}
