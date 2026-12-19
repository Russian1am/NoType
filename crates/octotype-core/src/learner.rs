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
#[derive(Clone, Copy)]
struct Focus {
    best: Option<(u32, f32)>,
    checked: usize,
}

#[derive(Default)]
pub struct Model {
    skills: HashMap<u32, Skill>,
    dirty: Vec<u32>,
    // Only the common adaptive query is cached. Model moves between the
    // worker and the UI, it is never concurrently shared.
    focus: std::cell::Cell<Option<Focus>>,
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
fn outranks((id, score): (u32, f32), (other, best): (u32, f32)) -> std::cmp::Ordering {
    score.total_cmp(&best).then(id.cmp(&other))
}

impl Model {
    pub fn skills(&self) -> &HashMap<u32, Skill> {
        &self.skills
    }

    pub(crate) fn reserve_skills(&mut self, additional: usize) {
        self.dirty.reserve(1024);
        self.skills.reserve(additional);
    }

    pub fn restore_skill(&mut self, id: u32, skill: Skill) {
        self.focus.take();
        self.skills.insert(id, skill);
    }

    pub(crate) fn record_fix(&mut self, id: u32) {
        if let Some(skill) = self.skills.get_mut(&id) {
            skill.fixes += 1;
            self.dirty.push(id);
        }
    }

    /// Restore the dirty flags when the storage queue rejected an entire batch.
    pub fn requeue(&mut self, batch: Vec<(u32, Skill)>) {
        self.dirty.extend(batch.into_iter().map(|(id, _)| id));
    }

    // Reuse the persistence log instead of ranking on every keystroke.
    // A falling maximum invalidates the cache. Only selection can rescan.
    fn refreshed_focus(&self) -> Option<Focus> {
        let mut focus = self.focus.get()?;
        let pending = &self.dirty[focus.checked..];
        if pending.len() > self.skills.capacity() {
            return None;
        }
        for &id in pending {
            if !(33..CONTEXT).contains(&id) {
                continue;
            }
            let skill = self.skills[&id];
            if skill.n < 4 {
                continue;
            }
            let candidate = (id, skill.deficit());
            if focus
                .best
                .is_none_or(|old| !outranks(candidate, old).is_lt())
            {
                focus.best = Some(candidate);
            } else if focus.best.is_some_and(|old| old.0 == id) {
                return None;
            }
        }
        focus.checked = self.dirty.len();
        Some(focus)
    }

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
        self.dirty.push(id);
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
        let best = if (len, min) == (0, 4) {
            let focus = self.refreshed_focus().unwrap_or_else(|| Focus {
                best: self.scan(len, min),
                checked: self.dirty.len(),
            });
            self.focus.set(Some(focus));
            focus.best
        } else {
            self.scan(len, min)
        };
        best.map(|(id, _)| id)
    }

    fn scan(&self, len: usize, min: u32) -> Option<(u32, f32)> {
        self.skills
            .iter()
            .filter(|&(&g, s)| {
                s.n >= min
                    && g < CONTEXT
                    && g > 32
                    && (len == 0 || (g.ilog2() / 8 + 1) as usize == len)
            })
            .map(|(&id, skill)| (id, skill.deficit()))
            .max_by(|&a, &b| outranks(a, b))
    }
    pub fn changes(&mut self) -> Vec<(u32, Skill)> {
        self.focus
            .set(self.refreshed_focus().map(|f| Focus { checked: 0, ..f }));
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

#[test]
fn cached_focus_matches_scan_after_each_mutation() {
    let mut m = Model::default();
    assert_eq!(m.weakest(0, 4), None);
    for i in 0..2000 {
        let id = [32, 97, 98, 0x6162, 0x636465, CONTEXT + 97][i % 6];
        m.observe(id, i % 7 != 0, (i % 19 * 12) as f32, i as i64);
        if i % 17 == 0 {
            m.record_fix(97);
        }
        if i % 13 == 0 {
            let batch = m.changes();
            if i % 26 == 0 {
                m.requeue(batch);
            }
        }
        if i % 5 == 0 {
            continue;
        }
        assert_eq!(m.weakest(0, 4), m.scan(0, 4).map(|v| v.0));
        assert_eq!(m.weakest(2, 1), m.scan(2, 1).map(|v| v.0));
    }
    let best = m.weakest(0, 4).unwrap();
    m.restore_skill(best, Skill::default());
    assert_ne!(m.weakest(0, 4), Some(best));
}
