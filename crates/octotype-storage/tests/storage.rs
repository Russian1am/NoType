use octotype_core::{
    Mode,
    learner::Model,
    typing::{Key, Session},
};
use octotype_storage::*;
#[test]
fn restart_and_prune() {
    let path = std::env::temp_dir().join(format!(
        "octotype-{}-{}.db",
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
    assert_eq!(load(&db, 0).unwrap().skills()[&0x7374].n, 1);
    assert!(load(&db, 1).unwrap().skills().is_empty());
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
        load(&db, 1).unwrap().skills()[&(octotype_core::code('л') as u32)].n,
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
    assert_eq!(load(&db, 0).unwrap().skills()[&116].n, 1);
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
    let page = summaries(&db, i64::MAX).unwrap();
    assert_eq!(page.len(), 2);
    assert_eq!(summaries(&db, page[0].id).unwrap()[0].id, history[1].id);
    assert!(summaries(&db, page[1].id).unwrap().is_empty());
    assert!(
        run(&db, page[0].id)
            .unwrap()
            .details
            .unwrap()
            .target
            .is_none()
    );
    let selected = run(&db, page[1].id).unwrap();
    assert_eq!(selected.date, page[1].date);
    assert_eq!(selected.details.unwrap().mistakes, [2]);
    assert!(run(&db, -1).is_err());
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

#[test]
fn reset_is_atomic_behind_queued_writes_and_preserves_settings() {
    let path = std::env::temp_dir().join(format!("octotype-reset-{}.db", std::process::id()));
    let mut db = open(&path, false).unwrap();
    db.execute_batch("INSERT INTO settings VALUES (1,'test','9');
        INSERT INTO settings VALUES (1,'next1','old');
        CREATE TRIGGER reject_reset BEFORE DELETE ON sessions BEGIN SELECT RAISE(ABORT,'test failure'); END;").unwrap();
    let mut s = Session::new("x", false, Model::default());
    s.input(
        Key {
            ch: Some('x'),
            ..Default::default()
        },
        10,
    );
    write(
        &mut db,
        &mut None,
        &Batch::take(&mut s, Mode::Adaptive, 100, true),
    )
    .unwrap();
    assert!(reset_statistics(&mut db).is_err());
    assert_eq!(
        runs(&db, i64::MAX).unwrap()[0]
            .details
            .as_ref()
            .unwrap()
            .target
            .as_deref(),
        Some("x")
    );
    db.execute_batch("DROP TRIGGER reject_reset").unwrap();
    let worker = Worker::start(db, 30);
    let mut s = Session::new("ёж", true, Model::default());
    s.input(
        Key {
            ch: Some('ё'),
            ..Default::default()
        },
        12,
    );
    worker
        .drain(Box::new(Batch::take(&mut s, Mode::Review, 123, false)))
        .unwrap();
    worker.sender().reset().unwrap();
    worker.close().unwrap();
    let mut db = open(&path, false).unwrap();
    for name in [
        "keystroke_events",
        "sessions",
        "skill_states",
        "daily_statistics",
        "run_details",
        "resume",
    ] {
        assert_eq!(
            db.query_row(&format!("SELECT count(*) FROM {name}"), [], |r| r
                .get::<_, usize>(0))
                .unwrap(),
            0
        );
    }
    assert_eq!(reserve(&mut db, 1, "test").unwrap(), 9);
    assert!(cached(&db, 1).unwrap().is_none());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn v2_history_remains_readable_with_v3_and_new_full_text_parameters() {
    let path = std::env::temp_dir().join(format!("octotype-v2-history-{}.db", std::process::id()));
    let old = rusqlite::Connection::open(&path).unwrap();
    old.execute_batch(include_str!("../src/schema.sql"))
        .unwrap();
    old.execute_batch(include_str!("../src/resume.sql"))
        .unwrap();
    old.execute_batch(
        "INSERT INTO profiles VALUES(0);
        INSERT INTO sessions(profile,mode,started,us,net,cpm,accuracy,done,chars)
        VALUES(0,0,100,2000000,60,300,1,1,10);",
    )
    .unwrap();
    drop(old);
    let mut db = open(&path, false).unwrap();
    assert_eq!(
        db.pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))
            .unwrap(),
        4
    );
    assert!(runs(&db, i64::MAX).unwrap()[0].details.is_none());
    db.execute(
        "INSERT INTO run_details VALUES(1,'old','[]','{\"visible\":7}','[]')",
        [],
    )
    .unwrap();
    let mut s = Session::new("x", false, Model::default());
    s.input(
        Key {
            ch: Some('x'),
            ..Default::default()
        },
        10,
    );
    let mut b = Batch::take(&mut s, Mode::Full, 200, true);
    let mut f = octotype_core::full::FullText::default();
    f.toggle(2);
    b.details.as_mut().unwrap().parameters.full = Some(f);
    write(&mut db, &mut None, &b).unwrap();
    drop(db);
    let db = open(&path, false).unwrap();
    let page = runs(&db, i64::MAX).unwrap();
    assert_eq!(page[0].details.as_ref().unwrap().parameters.full, Some(f));
    let old = &page[1].details.as_ref().unwrap().parameters;
    assert_eq!(old.visible, Some(7));
    assert_eq!(old.full, None);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn separate_rank_from_diagnostics_without_raw_logging() {
    let mut db = open(std::path::Path::new(":memory:"), false).unwrap();
    let mut current = None;
    let mut time = 0;
    for (mode, finished) in [
        (Mode::Practice, true),
        (Mode::Weak, true),
        (Mode::Exam, false),
        (Mode::Exam, true),
    ] {
        let text = "test ".repeat(6);
        let mut s = Session::new(&text, false, load(&db, 0).unwrap());
        for (i, c) in text.chars().enumerate() {
            if !finished && i == 3 {
                break;
            }
            time += if c == 'e' { 250_000 } else { 100_000 };
            s.input(
                Key {
                    ch: Some(if i == 1 { 'a' } else { c }),
                    us: time,
                    physical: i as u32,
                    ..Default::default()
                },
                1,
            );
        }
        let mut b = Batch::take(&mut s, mode, 1, true);
        b.keep_raw = false;
        write(&mut db, &mut current, &b).unwrap();
        let result = report(&db, 0).unwrap();
        assert_eq!(result.exams, u64::from(mode == Mode::Exam && finished));
        if result.exams == 0 {
            assert_eq!(result.performance, [None; 5]);
        }
    }
    let result = report(&db, 0).unwrap();
    assert_eq!(result.performance[3], Some(1.));
    assert_eq!(result.keys[&101].errors, 4);
    assert_eq!(result.times[&101].ms(), 250.);
    assert!(result.worst[0].iter().any(|x| x.0 == 0x7465 && x.1.n == 19));
    assert!(
        result.worst[1]
            .iter()
            .any(|x| x.0 == 0x74657374 && x.1.ms() == 150.)
    );
    assert_eq!(report(&db, 1).unwrap().exams, 0);
    let cards = summaries(&db, i64::MAX).unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].errors, Some(1));
    assert_eq!(
        db.query_row("SELECT count(*) FROM keystroke_events", [], |r| r
            .get::<_, u64>(0))
            .unwrap(),
        0
    );
    reset_statistics(&mut db).unwrap();
    assert!(report(&db, 0).unwrap().times.is_empty());
}

#[test]
fn statistics_read_includes_last_autosave() {
    let tmp = std::env::temp_dir().join(format!("octotype-report-{}.db", std::process::id()));
    let writer = Worker::start(open(&tmp, false).unwrap(), 0);
    let mut s = Session::new("a", false, Default::default());
    s.input(
        Key {
            ch: Some('a'),
            ..Default::default()
        },
        0,
    );
    writer
        .drain(Box::new(Batch::take(&mut s, Mode::Practice, 0, false)))
        .unwrap();
    writer
        .barrier()
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap();
    let reader = open(&tmp, false).unwrap();
    assert_eq!(report(&reader, 0).unwrap().keys[&97].n, 1);
    drop(reader);
    writer.close().unwrap();
    std::fs::remove_file(tmp).unwrap();
}

#[test]
fn rhythm_trial_survives_restart_and_recalibration_keeps_history() {
    use octotype_core::rhythm::{Coach, Draft, Outcome, Phase, Samples};
    use octotype_core::typing::Metrics;
    let path = std::env::temp_dir().join(format!(
        "octotype-trial-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let db = open(&path, false).unwrap();
    let writer = Worker::start(db, 0);
    let mut samples = Samples::default();
    for _ in 0..100 {
        samples.record(true, 150000);
    }
    let baseline = samples
        .finish(Metrics {
            correct: 100,
            printable: 100,
            elapsed: 15_000_000,
            ..Default::default()
        })
        .unwrap();
    let mut c = Coach::new(baseline.clone());
    let draft_session = Session::new("one ".repeat(20).trim(), false, Model::default());
    writer
        .calibration(CalibrationWrite::Pending(Draft {
            progress: draft_session.checkpoint(),
            ru: false,
            samples: Samples::default(),
        }))
        .recv()
        .unwrap()
        .unwrap();
    let reader = open(&path, false).unwrap();
    assert!(draft(&reader).unwrap().is_some() && coach(&reader, 0).unwrap().is_none());
    writer
        .calibration(CalibrationWrite::Complete(false, c.clone()))
        .recv()
        .unwrap()
        .unwrap();
    assert!(draft(&reader).unwrap().is_none());
    for _ in 0..200 {
        c.observe(true, true, 12. / 90.);
    }
    assert_eq!(c.phase, Phase::Validation);
    let mut s = Session::new("go", false, Default::default());
    for (i, ch) in "go".chars().enumerate() {
        s.input(
            Key {
                ch: Some(ch),
                physical: i as u32,
                us: 150000 * i as u64,
                ..Default::default()
            },
            0,
        );
    }
    let mut b = Batch::take(&mut s, Mode::Rhythm, 1, true);
    b.coach = Some(Box::new(c));
    b.details.as_mut().unwrap().parameters.rhythm = Some(Outcome {
        victory: true,
        progress: 1.,
        errors: 2,
        words: 1,
        ..Default::default()
    });
    b.game_accuracy = Some(0.5);
    writer.drain(Box::new(b)).unwrap();
    writer.close().unwrap();
    drop(reader);
    let db = open(&path, false).unwrap();
    let mut loaded = coach(&db, 0).unwrap().unwrap();
    assert!(coach(&db, 1).unwrap().is_none());
    assert_eq!(loaded.phase, Phase::Validation);
    for _ in 200..360 {
        loaded.observe(true, true, 12. / 90.);
    }
    assert_eq!(loaded.passed, 1);
    assert_eq!(stats(&db, 0).unwrap().practice, 0.);
    assert_eq!(report(&db, 0).unwrap().exams, 0);
    let writer = Worker::start(db, 0);
    let mut new = Coach::new(baseline);
    new.target = 72.;
    writer
        .calibration(CalibrationWrite::Complete(false, new))
        .recv()
        .unwrap()
        .unwrap();
    writer.close().unwrap();
    let db = open(&path, false).unwrap();
    assert_eq!(coach(&db, 0).unwrap().unwrap().target, 72.);
    let record = summaries(&db, i64::MAX).unwrap().pop().unwrap();
    assert_eq!((record.errors, record.accuracy), (Some(2), 0.5));
    assert!(
        run(&db, record.id)
            .unwrap()
            .details
            .unwrap()
            .parameters
            .rhythm
            .unwrap()
            .victory
    );
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn practice_checkpoint_omits_unused_chart_but_keeps_progress() {
    let mut s = Session::new("ёжик", true, Default::default());
    s.input(
        Key {
            ch: Some('ё'),
            us: 10,
            ..Default::default()
        },
        1,
    );
    s.speed = vec![42.3; 3600];
    let practice = Batch::take(&mut s, Mode::Practice, 1, false)
        .progress
        .unwrap();
    let weak = Batch::take(&mut s, Mode::Weak, 1, false).progress.unwrap();
    assert!(practice.valid() && weak.valid());
    assert!(serde_json::to_vec(&practice).unwrap().len() < 1000);
    let restored = Session::restore(weak, true, Default::default(), true);
    assert_eq!(restored.speed.len(), 3600);
    let mut resumed = Session::restore(practice, true, Default::default(), true);
    assert_eq!(resumed.cursor(), 1);
    assert_eq!(resumed.typed, ['ё']);
    assert_eq!(resumed.m, s.m);
    resumed.disable_speed_chart();
    for (i, ch) in "жик".chars().enumerate() {
        resumed.input(
            Key {
                ch: Some(ch),
                physical: i as u32,
                us: 2_000_000 * i as u64,
                ..Default::default()
            },
            1,
        );
    }
    assert!(resumed.complete() && resumed.speed.is_empty());
}

#[test]
fn old_checkpoint_can_keep_a_longer_rhythm_history_than_current_text() {
    let mut value =
        serde_json::to_value(Session::new("word", false, Default::default()).checkpoint()).unwrap();
    value["rhythm"]["n"] = serde_json::json!(92);
    let progress: octotype_core::typing::Progress = serde_json::from_value(value).unwrap();
    assert!(progress.valid());
}
