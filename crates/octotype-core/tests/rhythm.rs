use octotype_core::{
    rhythm::{Chase, Coach, Phase, Samples, State, balance::*},
    typing::{Key, Metrics, Session},
};

fn profile(wpm: f64) -> Coach {
    let mut samples = Samples::default();
    for _ in 0..100 {
        samples.record(true, (12e6 / wpm) as u64);
    }
    Coach::new(
        samples
            .finish(Metrics {
                correct: 100,
                printable: 100,
                elapsed: (1200e6 / wpm) as u64,
                ..Default::default()
            })
            .unwrap(),
    )
}

fn type_at(c: &mut Coach, n: usize, wpm: f64) {
    for _ in 0..n {
        c.observe(true, true, 12. / wpm);
    }
}

#[test]
fn calibration_keeps_corrected_errors_and_natural_pauses() {
    let mut s = Samples::default();
    let m = Metrics {
        correct: 100,
        printable: 101,
        elapsed: 16_000_000,
        fixes: 1,
        ..Default::default()
    };
    assert!(s.finish(m).is_none());
    for _ in 0..99 {
        s.record(true, 150_000);
    }
    s.record(false, 1_150_000);
    let b = s.finish(m).unwrap();
    assert_eq!((b.wpm, b.samples.pauses, b.corrections), (75., 1, 1));
    assert!(b.stability < 1. && b.error_rate > 0. && b.accuracy > 0.99);
    assert_eq!(b.samples.pause_seconds, 1.15);
    assert!(Coach::new(b).target < 75.);
}

#[test]
fn plateau_spike_and_deliberate_slowdown_do_not_move_baseline() {
    let mut c = profile(80.);
    type_at(&mut c, 144, 80.);
    type_at(&mut c, 24, 96.);
    assert_eq!(c.phase, Phase::Stable);
    type_at(&mut c, 2400, 80.);
    type_at(&mut c, 24, 160.);
    type_at(&mut c, 1200, 40.);
    assert_eq!((c.stable, c.target, c.passed, c.failed), (80., 80., 0, 0));
}

#[test]
fn sustained_pace_needs_validation_then_growth_tapers() {
    let mut c = profile(80.);
    type_at(&mut c, 144, 90.);
    assert_eq!(c.phase, Phase::Stable);
    type_at(&mut c, 24, 90.);
    assert_eq!(c.phase, Phase::Increasing);
    let first = c.target;
    assert!((80.2..=81.6).contains(&first));
    type_at(&mut c, 24, 90.);
    assert_eq!(c.phase, Phase::Validation);
    assert_eq!(c.stable, 80.);
    type_at(&mut c, 168, 90.);
    assert_eq!((c.stable, c.passed), (first, 1));
    let mut previous = c.stable;
    let mut last_delta = 0.;
    for _ in 0..500 {
        type_at(&mut c, 24, 90.);
        if c.stable > previous {
            last_delta = c.stable - previous;
            previous = c.stable;
        }
    }
    assert!(c.stable > 89. && c.stable <= 90. && c.failed == 0);
    assert!(last_delta > 0. && last_delta < first - 80.);
    type_at(&mut c, 12000, 90.);
    assert_eq!(c.stable, previous);
}

#[test]
fn isolated_error_is_tolerated_but_sustained_errors_reduce_the_next_step() {
    let mut c = profile(80.);
    type_at(&mut c, 168, 90.);
    let step = c.target - c.stable;
    c.observe(false, false, 0.12);
    type_at(&mut c, 23, 90.);
    assert_eq!(c.phase, Phase::Validation);
    let mut isolated = c.clone();
    type_at(&mut isolated, 192, 90.);
    assert_eq!((isolated.failed, isolated.passed), (0, 1));
    for _ in 0..4 {
        c.observe(false, false, 0.12);
    }
    type_at(&mut c, 20, 90.);
    assert_eq!((c.phase, c.target, c.failed), (Phase::Rollback, 80., 1));
    assert_eq!(c.cooldown, RECOVER_TIME);
    type_at(&mut c, 288, 90.);
    assert_eq!(c.phase, Phase::Recovery);
    assert_eq!(c.target, 80.);
    type_at(&mut c, 24, 90.);
    assert_eq!(c.phase, Phase::Stable);
    type_at(&mut c, 168, 90.);
    assert!(c.target > 80. && c.target - 80. <= step / 2. + 1e-8);
}

#[test]
fn repeated_short_wins_carry_evidence_across_rounds() {
    let mut c = profile(80.);
    for round in 0..50 {
        let mut g = Chase::new(&c);
        for i in 0..10 {
            g.input(&mut c, i as f64 * 0.13, i + 1, 10, Some(true));
        }
        assert_eq!(g.state, State::Victory);
        if round == 0 {
            assert_eq!(c.target, 80.);
        }
    }
    assert!(c.passed >= 1);
}

#[test]
fn idle_and_frame_independent_catch() {
    for wpm in [30., 150.] {
        let mut c = profile(wpm);
        let mut g = Chase::new(&c);
        g.input(&mut c, 0., 0, 20, Some(false));
        g.advance(120.);
        assert_eq!((g.state, g.progress, g.gap), (State::Idle, 0., START_LEAD));
        g.input(&mut c, 0., 1, 20, Some(true));
        assert_eq!(g.live, wpm);
        let mut delayed = Chase::new(&c);
        delayed.input(&mut c, 0., 1, 20, Some(true));
        delayed.advance(10.);
        let mut states = Vec::new();
        for frame in 1..=600 {
            g.advance(frame as f64 / 60.);
            if states.last() != Some(&g.state) {
                states.push(g.state);
            }
        }
        assert_eq!(
            states,
            [State::Safe, State::Warning, State::Danger, State::Caught]
        );
        assert_eq!(g.seconds(), delayed.seconds());
        g.input(&mut c, 11., 20, 20, Some(true));
        assert_eq!(g.state, State::Caught);
    }
}

#[test]
fn gap_tracks_relative_pace_and_is_bounded() {
    for wpm in [30., 150.] {
        let mut c = profile(wpm);
        let mut g = Chase::new(&c);
        let mut t = 0.;
        let mut pos = 0;
        for pace in [1., 0.65, 1.7] {
            for _ in 0..(12. * wpm * pace / 12.) as usize {
                pos += 1;
                g.input(&mut c, t, pos, 3000, Some(true));
                t += 12. / (pace * wpm);
            }
            if pace == 1. {
                assert!((START_LEAD - g.gap).abs() < 0.03);
            } else if pace < 1. {
                assert!(g.gap < START_LEAD && g.gap > 0.);
            } else {
                assert_eq!(g.gap, 1.);
            }
        }
    }
}

#[test]
fn full_text_distance_counts_only_correct_characters_and_first_finish_wins() {
    for words in [1, 10, 25, 50, 100, 300] {
        let mut c = profile(80.);
        let mut g = Chase::new(&c);
        let text: Vec<_> = "ёж ".repeat(words).trim().chars().collect();
        let n = text.len();
        for i in 0..n {
            g.input(&mut c, i as f64 * 0.15, i + 1, n, Some(true));
            assert_eq!(g.progress, (i + 1) as f64 / n as f64);
            assert_eq!(g.ended(), i + 1 == n);
        }
        g.advance(1000.);
        let result = g.outcome(&c, &text, n);
        assert!(result.victory);
        assert_eq!(result.words, words);
    }
}

#[test]
fn retry_last_letter_with_or_without_backspace_and_pause() {
    for undo in [true, false] {
        let mut s = Session::new("ab", false, Default::default());
        s.strict = true;
        let mut c = profile(80.);
        let mut g = Chase::new(&c);
        let mut press = |s: &mut Session, g: &mut Chase, ch: char, us| {
            let k = Key {
                ch: Some(ch),
                us,
                ..Default::default()
            };
            assert!(s.input(k, 0));
            s.input(Key { up: true, ..k }, 0);
            let pos = s.m.correct as usize;
            g.input(
                &mut c,
                s.m.elapsed as f64 / 1e6,
                pos,
                2,
                (ch != '\x08').then_some(s.m.pos == pos),
            );
        };
        press(&mut s, &mut g, 'a', 100);
        s.pause(200_100);
        g.advance(s.elapsed_at(90_000_000) as f64 / 1e6);
        press(&mut s, &mut g, 'x', 90_000_000);
        assert_eq!(g.progress, 0.5);
        assert!(!s.complete());
        if undo {
            press(&mut s, &mut g, '\x08', 90_100_000);
        }
        press(&mut s, &mut g, 'b', 90_200_000);
        assert!(s.complete());
        assert_eq!((s.m.attempts, s.m.first, s.m.elapsed), (2, 1, 400000));
        assert_eq!(g.state, State::Victory);
        assert_eq!(g.mistakes, [1]);
        assert!((g.accuracy() - 2. / 3.).abs() < 1e-8);
    }
}
