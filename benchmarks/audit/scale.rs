use std::{hint::black_box, path::Path, time::Instant};
use vektortype_core::{
    adaptive::Selector,
    corpus::Corpus,
    grams,
    learner::Model,
    typing::{Key, Session},
};
fn series(label: &str, count: usize, mut f: impl FnMut()) {
    for i in 0..count + 4 {
        let t = Instant::now();
        f();
        let ns = t.elapsed().as_nanos();
        if i >= 4 {
            println!("{label} {ns}");
        }
    }
}
fn main() {
    let path = Path::new("assets/corpus/compiled/ru.vtc");
    for limit in [10, 1000, 12000] {
        let mut sel = Selector::new(Corpus::open(path, true).unwrap(), 123);
        let mut m = Model::default();
        for i in 0..limit {
            for g in grams(sel.corpus.word(i).unwrap().ids) {
                m.observe(g, i % 17 != 0, 180., 1000);
            }
        }
        eprintln!("{limit} words {} skills", m.skills.len());
        series(&format!("weak_{limit}"), 500, || {
            black_box(m.weakest(0, 4));
        });
        series(&format!("pick_{limit}"), 500, || {
            black_box(sel.pick(&m, 100000));
        });
        series(&format!("block_{limit}"), 100, || {
            black_box(sel.block(&m, 100000, 25));
        });
        let mut session = Session::new(&"аб".repeat(limit), true, Model::default());
        for i in 0..limit {
            session.input(
                Key {
                    ch: Some('а'),
                    physical: 777,
                    us: 1000 * i as u64,
                    ..Default::default()
                },
                1,
            );
        }
        series(&format!("checkpoint_{limit}"), 250, || {
            black_box(session.checkpoint());
        });
    }
    let src = std::fs::read_to_string("assets/corpus/source/ru.txt").unwrap();
    series("compile", 20, || {
        black_box(vektortype_core::corpus::compile(&src, true).unwrap());
    });
}
