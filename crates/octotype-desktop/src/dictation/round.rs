//! Fragment boundaries are offsets in the shared typing session. Visual
//! separators between recordings are not counted as user keystrokes.
use super::*;
use octotype_core::typing::{Metrics, Session};
use std::ops::Range;

#[derive(Clone, Debug)]
pub(super) struct Phrase {
    pub id: usize,
    pub text: String,
    pub words: Range<usize>,
    pub chars: Range<usize>,
    pub faults: Vec<(usize, char)>,
    pub recording: Option<(u64, u64, u64)>,
}

pub(super) fn split(text: &str) -> Vec<Phrase> {
    let words: Vec<_> = text.split_whitespace().collect();
    let mut phrases = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let left = words.len() - i;
        let size = if left <= 5 { left } else { 3 };
        let end = i + size;
        phrases.push(Phrase {
            id: phrases.len(),
            text: words[i..end].join(" "),
            words: i..end,
            chars: 0..0,
            faults: vec![],
            recording: None,
        });
        i = end;
    }
    phrases
}

#[derive(Default)]
pub(super) struct Alt {
    down: Option<(u32, u64)>,
    pub visible: bool,
}
impl Alt {
    pub fn press(&mut self, code: u32, us: u64) {
        self.down.get_or_insert((code, us));
    }
    pub fn reveal(&mut self, us: u64) -> bool {
        if !self.visible
            && self
                .down
                .is_some_and(|(_, start)| us.saturating_sub(start) >= 300_000)
        {
            self.visible = true;
            return true;
        }
        false
    }
    pub fn release(&mut self, code: u32, us: u64) -> bool {
        let Some((id, start)) = self.down else {
            return false;
        };
        if code != id {
            return false;
        }
        let replay = !self.visible && us.saturating_sub(start) < 300_000;
        *self = Self::default();
        replay
    }
}

pub(super) struct Round {
    pub id: u64,
    pub phrases: Vec<Phrase>,
    pub at: usize,
    pub enabled: bool,
    pub session: Session,
    pub review: bool,
    pub hints: usize,
    pub replays: usize,
    pub alt: Alt,
    pub words: usize,
    pub correct: usize,
    pub total: usize,
    pub errors: usize,
    pub missed: usize,
}
impl Round {
    pub fn new(id: u64, mut phrases: Vec<Phrase>, ru: bool, review: bool) -> Self {
        let mut text = String::new();
        let mut i = 0;
        let mut total = 0;
        for phrase in &mut phrases {
            let end = i + phrase.text.chars().count();
            phrase.chars = i..end;
            phrase.faults.clear();
            total += phrase.words.len();
            text.push_str(&phrase.text);
            i = end;
        }
        let mut session = Session::new(&text, ru, Default::default());
        session.train = false;
        session.disable_speed_chart();
        Self {
            id,
            phrases,
            session,
            review,
            at: 0,
            enabled: false,
            hints: 0,
            replays: 0,
            alt: Alt::default(),
            total,
            words: 0,
            correct: 0,
            errors: 0,
            missed: 0,
        }
    }
    pub fn done(&self) -> bool {
        self.at == self.phrases.len()
    }
    pub fn mistakes(&self) -> Vec<Phrase> {
        self.phrases
            .iter()
            .filter(|p| !p.faults.is_empty())
            .cloned()
            .collect()
    }
    pub fn metrics(&self, us: u64) -> Metrics {
        let mut m = self.session.m;
        m.elapsed = self.session.elapsed_at(us);
        m
    }
    pub fn summary(&self) -> String {
        let m = self.session.m;
        format!(
            "{:.1} WPM   ·   {:.1}% accuracy   ·   {:.1} s\nCorrect words  {} / {}   ·   Errors  {}   ·   Missed clips  {}\nHints  {}   ·   Replays  {}",
            m.net(),
            m.accuracy() * 100.,
            m.elapsed as f64 / 1e6,
            self.correct,
            self.total,
            self.errors,
            self.missed,
            self.hints,
            self.replays
        )
    }
    pub fn plan(&self, opts: Settings, version: u64, completed: Option<bool>) -> Value {
        let plan: Vec<_> = self.phrases[self.at..]
            .iter()
            .take(3)
            .map(|p| (p.id, p.text.as_str()))
            .collect();
        let mut v = json!({"cmd":"plan","round":self.id,"version":version,"voice":opts.voice,"speed":opts.speed,"plan":plan,"review":self.review});
        if let Some(bad) = completed {
            v["completed"] = json!(self.phrases[self.at - 1].id);
            v["mistake"] = json!(bad);
        }
        v
    }
    pub fn pause(&mut self, us: u64) {
        self.alt = Alt::default();
        self.session.pause(us);
    }
    pub fn input(&mut self, key: Key) -> Option<bool> {
        if !self.enabled || self.done() {
            return None;
        }
        let s = &mut self.session;
        let phrase = &mut self.phrases[self.at];
        let pos = s.m.pos;
        // A trailing space between clips is optional. Backspace cannot
        // change a submitted clip whose audio has already been released.
        if !key.up && pos == phrase.chars.start && matches!(key.ch, Some(' ' | '\x08')) {
            return None;
        }
        if s.input(key, 0) && s.m.pos > pos && s.target[pos] != s.typed[pos] {
            phrase.faults.push((pos - phrase.chars.start, s.typed[pos]));
            self.errors += 1;
        }
        s.events.clear();
        if s.m.pos != phrase.chars.end {
            return None;
        }
        let mut correct = true;
        for i in phrase.chars.clone() {
            if s.target[i] == ' ' {
                self.correct += usize::from(correct);
                correct = true;
            } else {
                correct &= s.target[i] == s.typed[i]
            }
        }
        self.correct += usize::from(correct);
        self.words += phrase.words.len();
        let bad = !phrase.faults.is_empty();
        self.missed += usize::from(bad);
        self.at += 1;
        self.enabled = false;
        self.pause(key.us);
        Some(bad)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundaries() {
        for n in 2..=100 {
            let text = (0..n)
                .map(|i| format!("w{i}"))
                .collect::<Vec<_>>()
                .join(" ");
            let parts = split(&text);
            assert!(parts.iter().all(|p| (2..=5).contains(&p.words.len())));
            assert_eq!(
                text,
                parts
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
    #[test]
    fn alt_tap_hold_repeat_and_blur() {
        let mut a = Alt::default();
        a.press(1, 2);
        assert!(a.release(1, 299_999));
        a.press(2, 10);
        a.press(2, 200_000);
        assert!(a.reveal(300_010));
        assert!(!a.reveal(500_000));
        assert!(!a.release(2, 600_000));
        assert!(!a.visible);
        assert!(!a.release(2, 700_000));
    }
    #[test]
    fn corrected_clip_is_retained_and_review_is_independent() {
        let mut r = Round::new(1, split("a b c d e f"), false, false);
        r.enabled = true;
        for (i, ch) in "x\x08a b c".chars().enumerate() {
            r.input(Key {
                ch: Some(ch),
                us: i as u64,
                physical: i as u32,
                ..Default::default()
            });
        }
        assert_eq!((r.at, r.missed, r.errors, r.correct), (1, 1, 1, 3));
        assert!(!r.enabled);
        let review = Round::new(2, r.mistakes(), false, true);
        assert_eq!(review.total, 3);
        assert_eq!(r.errors, 1);
        assert_eq!(review.errors, 0);
        assert_eq!(review.phrases[0].id, 0);
    }
}
