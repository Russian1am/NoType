use octotype_core::{adaptive::Selector, corpus::Corpus, learner::*, typing::*, *};
fn press(s: &mut Session, c: char, t: u64) {
    let k = Key {
        ch: Some(c),
        physical: 1,
        us: t,
        ..Key::default()
    };
    s.input(k, 100);
    s.input(
        Key {
            up: true,
            us: t + 10,
            ..k
        },
        100,
    );
}
#[test]
fn corrections() {
    let mut s = Session::new("ёлка!", true, Model::default());
    for (i, c) in "ях\x08\x08ёлка!".chars().enumerate() {
        press(&mut s, c, i as u64 * 7500000)
    }
    assert_eq!(s.m.first_pass(), 0.6);
    assert_eq!(s.m.accuracy(), 1.);
    assert_eq!(s.m.net(), 1.);
    assert_eq!(s.m.cpm(), 5.);
    assert_eq!(s.m.gross(), 1.4);
    assert_eq!(s.m.kspc(), 1.8);
    assert_eq!(s.m.corrections(), 0.4);
    assert!(s.events[2].interruption);
    assert_eq!(s.m.bins, [0; 8]);
}
#[test]
fn repeat_overlap_and_blur() {
    let mut s = Session::new("aaa", false, Model::default());
    let k = Key {
        physical: 20,
        ch: Some('a'),
        ..Default::default()
    };
    s.input(k, 1);
    s.input(k, 1);
    assert!(s.events[1].repeat);
    s.input(Key { physical: 21, ..k }, 1);
    s.blur();
    s.input(k, 1);
    assert_eq!(s.m.overlaps, 1);
    assert!(s.complete());
    assert_eq!(s.model.skills()[&97].n, 3);
}
#[test]
fn indexed_drill() {
    let c = Corpus::builtin(false);
    let g = gram(&['t', 'h', 'e'], 2, 3).unwrap();
    assert!(c.matching(g).any(|i| c.word(i).unwrap().text == "the"));
    let mut m = Model::default();
    for _ in 0..12 {
        m.observe(g, false, 0., 1)
    }
    let mut sel = Selector::new(c, 99);
    sel.mode = Mode::Drill;
    let a = sel.pick(&m, 2).unwrap().to_owned();
    assert!(a.contains("the"));
    assert_ne!(sel.pick(&m, 2), Some(a.as_str()));
}
#[test]
fn long_session() {
    let mut s = Session::new(&"st ".repeat(50000), false, Model::default());
    for i in 0..150000 {
        let c = s.target[i];
        press(&mut s, c, i as u64 * 20000);
        if i % 100 == 0 {
            s.events.clear();
            s.model.changes();
        }
    }
    assert!(s.complete());
    assert_eq!(s.m.accuracy(), 1.);
    assert_eq!(s.model.skills()[&0x7374].n, 50000);
}

#[test]
fn deterministic_selection() {
    let m = Model::default();
    let mut a = Selector::new(Corpus::builtin(true), 1234);
    let mut b = Selector::new(Corpus::builtin(true), 1234);
    let block = a.block(&m, 1, 14);
    assert_eq!(block, b.block(&m, 1, 14));
    assert_eq!(
        block
            .split_whitespace()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        14
    );
}
#[test]
fn first_error_survives_retries() {
    let mut s = Session::new("ab", false, Model::default());
    assert_eq!(s.m.net(), 0.);
    for (i, c) in "x\x08y\x08ab".chars().enumerate() {
        press(&mut s, c, 100000 * i as u64)
    }
    assert_eq!(s.m.first_pass(), 0.5);
    assert_eq!(s.m.accuracy(), 1.);
    assert_eq!(s.model.skills()[&97].errors, 1);
    assert_eq!(s.model.skills()[&97].fixes, 2);
    assert_eq!(s.m.hold, 40);
}

#[test]
fn block_preserves_pick_order_and_adapts_between_blocks() {
    for mode in [Mode::Drill, Mode::Adaptive, Mode::Learn, Mode::Smooth] {
        let selector = || {
            let mut s = Selector::new(Corpus::builtin(false), 8731);
            s.mode = mode;
            if mode == Mode::Learn {
                s.allowed = (1 << 19) - 1;
            }
            s
        };
        let (mut single, mut batch) = (selector(), selector());
        let mut m = Model::default();
        for word in ["th", "the", "and"] {
            let id = word.bytes().fold(0, |v, c| v << 8 | u32::from(c));
            for _ in 0..6 {
                m.observe(id, false, 0., 4);
            }
            assert!(batch.block(&m, 5, 0).is_empty());
            let expected = (0..35)
                .filter_map(|_| single.pick(&m, 5).map(str::to_owned))
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(batch.block(&m, 5, 35), expected);
            assert_eq!(batch.seed, single.seed);
        }
        // Equal deficits must be resolved by key, independent of HashMap order.
        assert_eq!(m.weakest(3, 4), Some(0x746865));
    }
}
