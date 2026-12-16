use notype_core::{
    Mode,
    learner::Model,
    typing::{Key, Session},
};
use notype_storage::*;
#[test]
fn restart_and_prune() {
    let path = std::env::temp_dir().join(format!(
        "notype-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let db = open(&path, true).unwrap();
    let w = Worker::start(db, 30);
    for i in 0..40 {
        let mut s = Session::new("st", false, Model::default());
        for (j, ch) in "st".chars().enumerate() {
            s.input(
                Key {
                    us: j as u64 * 90000,
                    physical: j as u32,
                    ch: Some(ch),
                    ..Default::default()
                },
                1,
            );
        }
        let mut b = Batch::take(
            &mut s,
            Mode::Adaptive,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
            true,
        );
        b.next = Some(format!("next {i}"));
        w.drain(Box::new(b)).unwrap()
    }
    w.close().unwrap();
    let mut db = open(&path, false).unwrap();
    assert_eq!(cached(&db, 0).unwrap().unwrap(), "next 39");
    db.execute("UPDATE settings SET value='bad cache'", [])
        .unwrap();
    assert!(cached(&db, 0).unwrap().is_none());
    assert_eq!(load(&db, 0).unwrap().skills[&0x7374].n, 1);
    assert!(load(&db, 1).unwrap().skills.is_empty());
    let stats = stats(&db, 0).unwrap();
    assert_eq!(stats.periods[0].0, 40);
    assert_eq!(stats.history.len(), 30);
    let first = runs(&db, i64::MAX).unwrap();
    assert_eq!(first.len(), 30);
    assert_eq!(runs(&db, first.last().unwrap().id).unwrap().len(), 10);
    assert_eq!(reserve(&mut db, 0, "test").unwrap(), 0);
    assert_eq!(reserve(&mut db, 0, "test").unwrap(), 1);
    db.execute("UPDATE sessions SET started=0", []).unwrap();
    assert_eq!(prune(&db, 1).unwrap(), 80);
    drop(db);
    std::fs::remove_file(path).unwrap()
}

#[test]
fn migrate_resume_and_finish_once() {
    let path = std::env::temp_dir().join(format!(
        "v2-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let old = rusqlite::Connection::open(&path).unwrap();
    old.execute_batch(include_str!("../src/schema.sql"))
        .unwrap();
    old.execute("INSERT INTO settings VALUES (1,'test','9')", [])
        .unwrap();
    drop(old);
    let mut db = open(&path, false).unwrap();
    assert_eq!(reserve(&mut db, 1, "test").unwrap(), 9);
    let mut s = Session::new("ёлка и дуб", true, Model::default());
    let press = |s: &mut Session, ch: char, us| {
        let k = Key {
            us,
            physical: 42,
            ch: Some(ch),
            ..Default::default()
        };
        s.input(k, 1000);
        s.input(
            Key {
                up: true,
                us: us + 10,
                ..k
            },
            1000,
        );
    };
    for (i, c) in "ёжк\x08".chars().enumerate() {
        press(&mut s, c, i as u64 * 180000)
    }
    let mut b = Batch::take(&mut s, Mode::Adaptive, 1000, false);
    b.progress.as_mut().unwrap().reserve = "остров".into();
    let w = Worker::start(db, 0);
    w.drain(Box::new(b)).unwrap();
    w.close().unwrap();
    let mut db = open(&path, false).unwrap();
    assert!(resume(&db, 0, Mode::Adaptive).unwrap().is_none());
    assert!(resume(&db, 1, Mode::Benchmark).unwrap().is_none());
    let r = resume(&db, 1, Mode::Adaptive).unwrap().unwrap();
    assert_eq!(r.state.reserve, "остров");
    let mut next = Session::restore(r.state, true, load(&db, 1).unwrap(), true);
    assert_eq!(next.m, s.m);
    assert_eq!(next.typed[0], 'ё');
    assert_ne!(next.typed[1], 'л');
    assert_eq!(next.target, s.target);
    press(&mut next, '\x08', 9_000_000);
    assert_eq!(next.m.elapsed, s.m.elapsed);
    for (i, c) in "лка и дуб".chars().enumerate() {
        press(&mut next, c, 9_100_000 + i as u64 * 100000);
    }
    assert!(next.complete());
    assert_eq!(next.m.accuracy(), 1.);
    assert_eq!(next.m.first_pass(), 0.9);
    let completed = Batch::take(&mut next, Mode::Adaptive, r.started, true);
    write(&mut db, &mut Some(r.id), &completed).unwrap();
    assert!(resume(&db, 1, Mode::Adaptive).unwrap().is_none());
    for sql in [
        "SELECT count(*) FROM sessions",
        "SELECT sum(blocks) FROM daily_statistics",
    ] {
        assert_eq!(db.query_row(sql, [], |r| r.get::<_, usize>(0)).unwrap(), 1)
    }
    assert_eq!(
        load(&db, 1).unwrap().skills[&(notype_core::code('л') as u32)].n,
        1
    );
    drop(db);
    std::fs::remove_file(path).unwrap()
}

#[test]
fn corrupt_checkpoint_does_not_replace_skills() {
    let mut db = open(std::path::Path::new(":memory:"), false).unwrap();
    let mut s = Session::new("text", false, Model::default());
    s.input(
        Key {
            ch: Some('t'),
            ..Default::default()
        },
        10,
    );
    let b = Batch::take(&mut s, Mode::Adaptive, 100, false);
    write(&mut db, &mut None, &b).unwrap();
    db.execute("UPDATE resume SET state=x'FF'", []).unwrap();
    assert!(resume(&db, 0, Mode::Adaptive).unwrap().is_none());
    assert_eq!(load(&db, 0).unwrap().skills[&116].n, 1);
    assert!(
        Batch::take(&mut s, Mode::Free, 100, false)
            .progress
            .is_none()
    );
}

#[test]
fn successive_autosaves_replace_mask_and_preserve_bin_bytes() {
    let mut db = open(std::path::Path::new(":memory:"), false).unwrap();
    let mut s = Session::new("ё аб", true, Model::default());
    let mut current = None;
    for (i, ch) in "ё я".chars().enumerate() {
        s.input(
            Key {
                physical: i as u32,
                ch: Some(ch),
                us: i as u64 * 180000,
                ..Default::default()
            },
            1,
        );
        s.m.bins = [1, 256, 65536, 16777216, 0, 6, 7, u32::MAX];
        let b = Batch::take(&mut s, Mode::Adaptive, 123, false);
        write(&mut db, &mut current, &b).unwrap();
        let r = resume(&db, 1, Mode::Adaptive).unwrap().unwrap();
        assert_eq!(current, Some(r.id));
        let restored = Session::restore(r.state, true, Model::default(), true);
        assert_eq!(restored.m, s.m);
        assert_eq!(stats(&db, 1).unwrap().bins, s.m.bins.map(u64::from));
    }
    assert_eq!(
        db.query_row("SELECT count(*) FROM sessions", [], |row| row
            .get::<_, usize>(0))
            .unwrap(),
        1
    );
}

#[test]
fn history_keeps_unicode_positions_and_respects_private_text() {
    let mut db = open(std::path::Path::new(":memory:"), false).unwrap();
    for mode in [Mode::Adaptive, Mode::Free] {
        let mut session = Session::new("ёжик", true, Model::default());
        let mut current = None;
        for (i, ch) in "ёжук".chars().enumerate() {
            session.input(
                Key {
                    us: i as u64 * 600_000,
                    physical: i as u32,
                    ch: Some(ch),
                    ..Default::default()
                },
                1,
            );
            let mut b = Batch::take(&mut session, mode, 100, i == 3);
            if let Some(d) = &mut b.details {
                d.parameters.visible = Some(5);
            }
            write(&mut db, &mut current, &b).unwrap();
        }
    }
    let history = runs(&db, i64::MAX).unwrap();
    assert_eq!(history.len(), 2);
    assert!(history[0].details.as_ref().unwrap().target.is_none());
    let last = &history[1];
    let detail = last.details.as_ref().unwrap();
    assert_eq!(detail.target.as_deref(), Some("ёжик"));
    assert_eq!(detail.mistakes, [2]);
    assert_eq!(detail.parameters.visible, Some(5));
    assert_eq!(detail.speed.len(), 1);
    assert_eq!(last.correct, 3);
    assert_eq!(last.accuracy, 0.75);
}
