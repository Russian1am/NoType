use crate::{code, positions};
use std::collections::HashMap;
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    pub n: u32,
    pub errors: u32,
    pub mean: f32,
    pub var: f32,
    pub last: i64,
    pub fixes: u32,
}
impl Skill {
    pub fn risk(self) -> f32 {
        (self.errors as f32 + 1.) / (self.n as f32 + 32.)
    }
    pub fn confidence(self) -> f32 {
        self.n as f32 / (self.n as f32 + 12.)
    }
    pub fn retention(self, now: i64) -> f32 {
        if self.last == 0 {
            return 1.;
        }
        (-(now - self.last).max(0) as f32 / 86400. / (2. + (self.n - self.errors) as f32 * 0.5))
            .exp()
    }
    pub fn deficit(self) -> f32 {
        (5. * self.risk()
            + self.mean / 650.
            + self.var.sqrt() / 400.
            + self.fixes as f32 / (self.n + 5) as f32)
            .min(1.5)
    }
}
#[derive(Default)]
pub struct Model {
    pub skills: HashMap<u32, Skill>,
    pub dirty: Vec<u32>,
}
pub const CONTEXT: u32 = 1 << 24;
fn right(c: char, ru: bool) -> bool {
    let i = positions(ru)[code(c) as usize];
    if ru {
        matches!(i,5..12|17..23|28..32)
    } else {
        matches!(i,5..10|15..19|24..26)
    }
}
pub fn gram(t: &[char], i: usize, len: usize) -> Option<u32> {
    let mut g = 0;
    for &c in t.get((i + 1).checked_sub(len)?..=i)? {
        if c.is_whitespace() || code(c) == 0 {
            return None;
        }
        g = g << 8 | code(c) as u32;
    }
    Some(g)
}
impl Model {
    pub fn observe(&mut self, id: u32, ok: bool, ms: f32, now: i64) {
        let s = self.skills.entry(id).or_default();
        s.n += 1;
        s.errors += (!ok) as u32;
        s.last = now;
        if ok && ms > 0. {
            if s.mean == 0. {
                s.mean = ms
            } else {
                let delta = ms - s.mean;
                s.mean += 0.15 * delta;
                s.var = 0.85 * (s.var + 0.15 * delta * delta)
            }
        }
        self.dirty.push(id)
    }
    pub fn learn(&mut self, t: &[char], i: usize, ok: bool, ms: f32, now: i64, ru: bool) {
        let c = t[i];
        let key = code(c) as u32;
        if key == 0 {
            return;
        }
        self.observe(key, ok, ms, now);
        for len in 2..=3 {
            if let Some(g) = gram(t, i, len) {
                self.observe(g, ok, ms, now)
            }
        }
        let pos = t[..i]
            .iter()
            .rev()
            .take(4)
            .take_while(|x| !x.is_whitespace())
            .count();
        self.observe(CONTEXT | (pos as u32) << 8 | key, ok, ms, now);
        if i > 0 && t[i - 1].is_alphabetic() && c.is_alphabetic() {
            self.observe(
                2 * CONTEXT + 2 * right(t[i - 1], ru) as u32 + right(c, ru) as u32,
                ok,
                ms,
                now,
            )
        }
        if c.is_uppercase() {
            self.observe(3 * CONTEXT + key, ok, ms, now)
        }
    }
    pub fn weakest(&self, len: usize, min: u32) -> Option<u32> {
        self.skills
            .iter()
            .filter(|&(&g, s)| {
                s.n >= min
                    && g < CONTEXT
                    && g > 32
                    && (len == 0 || (g.ilog2() / 8 + 1) as usize == len)
            })
            .map(|(&id, skill)| (id, skill.deficit()))
            .max_by(|(a, x), (b, y)| x.total_cmp(y).then(a.cmp(b)))
            .map(|(id, _)| id)
    }
    pub fn changes(&mut self) -> Vec<(u32, Skill)> {
        self.dirty.sort_unstable();
        self.dirty.dedup();
        self.dirty
            .drain(..)
            .map(|id| (id, self.skills[&id]))
            .collect()
    }
}
#[test]
fn posterior_and_decay() {
    let mut m = Model::default();
    m.observe(1, false, 0., 10);
    let s = m.skills[&1];
    assert!(s.risk() > Skill::default().risk());
    m.observe(1, true, 200., 20);
    let t = m.skills[&1];
    assert!(
        t.risk() < s.risk() && t.retention(90000) > s.retention(90000) && t.retention(90000) < 1.
    );
}

#[test]
fn keyboard_positions_match_both_layouts() {
    for ru in [false, true] {
        let letters = crate::alphabet(ru);
        for c in format!("{}{} 12,-🚀", crate::RU, crate::EN).chars() {
            for ch in [c, c.to_uppercase().next().unwrap()] {
                let index = letters
                    .chars()
                    .position(|x| code(x) == code(ch))
                    .unwrap_or(63);
                assert_eq!(positions(ru)[code(ch) as usize] as usize, index);
                assert_eq!(
                    right(ch, ru),
                    if ru {
                        matches!(index,5..12|17..23|28..32)
                    } else {
                        matches!(index,5..10|15..19|24..26)
                    }
                );
            }
        }
    }
}
