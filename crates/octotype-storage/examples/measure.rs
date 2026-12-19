use octotype_core::{
    Mode,
    adaptive::Selector,
    corpus::Corpus,
    learner::Model,
    typing::{Key, Session},
};
use octotype_storage as db;
use std::{env, fs, hint::black_box, path::Path, time::Instant};
fn measure(name: &str, n: usize, units: f64, mut f: impl FnMut()) {
    let mut samples = Vec::with_capacity(n);
    for _ in 0..n {
        let t = Instant::now();
        f();
        samples.push(t.elapsed().as_secs_f64() * units)
    }
    samples.sort_unstable_by(f64::total_cmp);
    println!(
        "{name},{:.5},{:.5},{:.5}",
        samples[n / 2],
        samples[n * 95 / 100],
        samples[n * 99 / 100]
    );
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::temp_dir().join(format!(
        "octotype-bench-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&path)?;
    let file = path.join("synthetic.db");
    let mut conn = db::open(&file, false)?;
    let dict = Path::new("assets/corpus/compiled/ru.vtc");
    measure("corpus_open_ms", 200, 1e3, || {
        black_box(Corpus::open(dict, true).unwrap());
    });
    let mut sel = Selector::new(Corpus::open(dict, true).unwrap(), 8765);
    let mut m = Model::default();
    for i in 0..sel.corpus.size() {
        let w = sel.corpus.word(i).unwrap();
        for g in octotype_core::grams(w.ids) {
            m.observe(g, i % 17 != 0, 180., 1000)
        }
    }
    measure("word_selection_us", 2000, 1e6, || {
        black_box(sel.pick(&m, 100000).unwrap());
    });
    measure("sequence_selection_ms", 120, 1e3, || {
        black_box(sel.block(&m, 100000, 14));
    });
    let text: Vec<_> = "сегодня".chars().collect();
    measure("learner_update_us", 10000, 1e6, || {
        m.learn(&text, 3, true, 190., 1000, true)
    });
    let mut s = Session::new(&"а".repeat(10000), true, Model::default());
    let mut i = 0;
    measure("typing_state_update_us", 10000, 1e6, || {
        i += 1;
        s.input(
            Key {
                us: i * 200000,
                physical: 1,
                ch: Some('а'),
                ..Default::default()
            },
            1,
        );
        s.input(
            Key {
                us: i * 200000 + 10000,
                physical: 1,
                up: true,
                ..Default::default()
            },
            1,
        );
    });
    let mut b = db::Batch::take(&mut s, Mode::Adaptive, 1000, true);
    b.events.truncate(100);
    measure("sqlite_batch_insert_ms", 100, 1e3, || {
        db::write(&mut conn, &mut None, &b).unwrap()
    });
    if env::args().any(|a| a == "--stress") {
        let mut n = 10000;
        for count in [10000, 100000, 1000000, 10000000] {
            if count > n {
                conn.execute(
                    "WITH RECURSIVE gen(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM gen WHERE x<?)
INSERT INTO keystroke_events SELECT 1,x*1000,31,102,102,0,0,x,102,0,0,0,0,1000 FROM gen",
                    [count - n],
                )?;
            }
            n = count;
            assert_eq!(
                count,
                conn.query_row("SELECT count(*) FROM keystroke_events", [], |r| r
                    .get::<_, i32>(0))?
            );
            drop(conn);
            measure(&format!("db_open_and_load_{count}_ms"), 50, 1e3, || {
                let db = db::open(&file, false).unwrap();
                assert!(!db::load(&db, 1).unwrap().skills().is_empty());
                black_box(db::cached(&db, 1).unwrap());
            });
            conn = db::open(&file, false)?;
        }
    }
    drop(conn);
    fs::remove_dir_all(path)?;
    Ok(())
}
