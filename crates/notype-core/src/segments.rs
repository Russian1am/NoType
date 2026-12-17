//! Display boundaries in Unicode scalar positions. A trailing space still
//! belongs to the previous unit and must be typed before moving on.
pub fn segments(text: &[char]) -> Vec<std::ops::Range<usize>> {
    let sentences = text
        .windows(2)
        .any(|w| matches!(w[0], '.' | '?' | '!') && w[1] == ' ')
        || text.last().is_some_and(|c| matches!(c, '.' | '?' | '!'));
    let mut ranges = Vec::new();
    let (mut start, mut words) = (0, 0);
    for (i, pair) in text.windows(2).enumerate() {
        if pair[1] != ' ' {
            continue;
        }
        words += 1;
        if matches!(pair[0], '.' | '?' | '!') || (!sentences && (words >= 6 || i + 2 - start >= 38))
        {
            ranges.push(start..i + 2);
            start = i + 2;
            words = 0;
        }
    }
    if start < text.len() {
        ranges.push(start..text.len());
    }
    ranges
}
#[test]
fn segment_offsets_preserve_spaces_and_unicode() {
    for (s, n) in [
        ("Ёж идёт. Стой! Да?", 3),
        ("a b c d e f g h", 2),
        ("🦑 ё", 1),
    ] {
        let text: Vec<_> = s.chars().collect();
        let parts = segments(&text);
        assert_eq!(parts.len(), n);
        assert_eq!(
            parts
                .iter()
                .flat_map(|r| text[r.clone()].iter())
                .collect::<String>(),
            s
        );
        for r in &parts[..n - 1] {
            assert_eq!(text[r.end - 1], ' ');
        }
    }
}
