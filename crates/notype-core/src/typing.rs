use crate::{code, learner::Model};
#[derive(Default, Clone, Copy, Debug)]
pub struct Key {
    pub us: u64,
    pub physical: u32,
    pub logical: u32,
    pub ch: Option<char>,
    pub mods: u32,
    pub up: bool,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Event {
    pub key: Key,
    pub at: usize,
    pub expected: Option<char>,
    pub repeat: bool,
    pub overlap: bool,
    pub interruption: bool,
    pub hold: u64,
    pub iki: u64,
}
#[derive(Default, Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Metrics {
    pub elapsed: u64,
    pub printable: u32,
    pub correct: u32,
    pub keys: u32,
    pub attempts: u32,
    pub first: u32,
    pub fixes: u32,
    pub pos: usize,
    pub overlaps: u32,
    pub hold: u64,
    pub releases: u32,
    pub bins: [u32; 8],
    pub consistency: f32,
    pub fatigue: f32,
}
fn ratio(n: u32, d: u32) -> f64 {
    if d == 0 { 0. } else { n as f64 / d as f64 }
}
impl Metrics {
    pub fn cpm(&self) -> f64 {
        if self.elapsed == 0 {
            0.
        } else {
            self.correct as f64 * 60e6 / self.elapsed as f64
        }
    }
    pub fn net(&self) -> f64 {
        self.cpm() / 5.
    }
    pub fn gross(&self) -> f64 {
        if self.elapsed == 0 {
            0.
        } else {
            self.printable as f64 * 12e6 / self.elapsed as f64
        }
    }
    pub fn first_pass(&self) -> f64 {
        ratio(self.first, self.attempts)
    }
    pub fn accuracy(&self) -> f64 {
        ratio(self.correct, self.pos as u32)
    }
    pub fn corrections(&self) -> f64 {
        ratio(self.fixes, self.attempts)
    }
    pub fn kspc(&self) -> f64 {
        ratio(self.keys, self.correct)
    }
    pub fn safe(&self) -> bool {
        self.attempts >= 12
            && self.first_pass() >= 0.97
            && self.corrections() < 0.04
            && self.fatigue < 0.4
    }
}
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
struct Rhythm {
    samples: [f32; 31],
    n: usize,
    baseline: Option<(f32, f32, f32)>,
    error: f32,
}
impl Rhythm {
    fn accept(&mut self, ms: f32, m: &mut Metrics) -> bool {
        let v = ms.ln();
        let n = self.n.min(31);
        let mut a = self.samples;
        if n >= 9 {
            a[..n].sort_unstable_by(f32::total_cmp);
            let med = a[n / 2];
            for x in &mut a[..n] {
                *x = (*x - med).abs()
            }
            a[..n].sort_unstable_by(f32::total_cmp);
            if (v - med).abs() > 4. * 1.4826 * a[n / 2].max(0.08) {
                return false;
            }
        }
        self.samples[self.n % 31] = v;
        self.n += 1;
        let n = self.n.min(31);
        let s = &self.samples[..n];
        let avg = s.iter().sum::<f32>() / n as f32;
        let sd = (s.iter().map(|x| (x - avg).powi(2)).sum::<f32>() / n as f32).sqrt();
        if n >= 4 {
            m.consistency = (-sd).exp()
        }
        if n == 31 {
            let &mut (b, e, d) = self.baseline.get_or_insert((avg, self.error, sd));
            m.fatigue =
                (0.45 * (avg - b) + 0.30 * (self.error - e) + 0.25 * (sd - d)).clamp(0., 1.);
        }
        true
    }
}
/// Only the correctness mask is needed for display and undo. Do not retain
/// arbitrary mistyped characters when raw event recording is disabled.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Progress {
    pub target: String,
    matched: Vec<bool>,
    metrics: Metrics,
    rhythm: Rhythm,
    pub reserve: String,
    pub seed: u64,
    pub last_us: u64,
    #[serde(default)]
    speed: Vec<f64>,
}
impl Progress {
    pub fn valid(&self) -> bool {
        let n = self.target.chars().count();
        let m = self.metrics;
        (1..=32768).contains(&n)
            && !self.target.contains('\0')
            && self.matched.len() == m.pos
            && m.pos <= m.attempts as usize
            && m.attempts as usize <= n
            && m.first <= m.attempts
            && m.correct as usize == self.matched.iter().filter(|x| **x).count()
            && self.reserve.len() < 65536
            && self.last_us < u64::MAX / 2
            && m.elapsed < u64::MAX / 2
    }
}
pub struct Session {
    pub target: Vec<char>,
    pub typed: Vec<char>,
    pub m: Metrics,
    pub events: Vec<Event>,
    pub speed: Vec<f64>,
    last_sample: u64,
    pub model: Model,
    pub ru: bool,
    pub train: bool,
    held: [Option<(u64, bool)>; 512],
    active: usize,
    start: Option<u64>,
    carry: u64,
    pub expired: bool,
    last: Option<u64>,
    rhythm: Rhythm,
    clean: bool,
}
impl Session {
    pub fn new(text: &str, ru: bool, mut model: Model) -> Self {
        let target: Vec<_> = text.chars().collect();
        model.dirty.reserve(1024);
        model.skills.reserve(256);
        Self {
            typed: Vec::with_capacity(target.len()),
            target,
            m: Metrics::default(),
            speed: Vec::new(),
            last_sample: 0,
            events: Vec::with_capacity(256),
            model,
            ru,
            train: true,
            held: [None; 512],
            active: 0,
            start: None,
            carry: 0,
            expired: false,
            last: None,
            rhythm: Rhythm::default(),
            clean: false,
        }
    }
    pub fn checkpoint(&self) -> Progress {
        Progress {
            target: self.target.iter().collect(),
            matched: self
                .typed
                .iter()
                .zip(&self.target)
                .map(|(a, b)| a == b)
                .collect(),
            metrics: self.m,
            rhythm: self.rhythm.clone(),
            reserve: String::new(),
            seed: 0,
            last_us: 0,
            speed: self.speed.clone(),
        }
    }
    pub fn restore(progress: Progress, ru: bool, model: Model, train: bool) -> Self {
        let mut s = Self::new(&progress.target, ru, model);
        for (&ch, matched) in s.target.iter().zip(progress.matched) {
            s.typed.push(if matched { ch } else { '\0' });
        }
        s.train = train;
        s.speed = progress.speed;
        s.last_sample = progress.metrics.elapsed / 1_000_000;
        s.rhythm = progress.rhythm;
        s.m = progress.metrics;
        s.carry = s.m.elapsed;
        s
    }
    pub fn elapsed_at(&self, us: u64) -> u64 {
        self.carry + self.start.map_or(0, |t| us.saturating_sub(t))
    }
    pub fn blur(&mut self) {
        self.held.fill(None);
        self.active = 0;
        self.last = None;
        self.clean = false
    }
    pub fn complete(&self) -> bool {
        self.expired || self.m.pos == self.target.len()
    }
    pub fn input(&mut self, key: Key, now: i64) -> bool {
        let i = self.typed.len();
        let mut e = Event {
            key,
            at: i,
            expected: self.target.get(i).copied(),
            ..Default::default()
        };
        let slot = self.held.get_mut(key.physical as usize);
        let m = &mut self.m;
        if key.up {
            if let Some((t, printable)) = slot.and_then(Option::take) {
                e.hold = key.us.saturating_sub(t);
                if printable {
                    self.active -= 1;
                    m.hold += e.hold;
                    m.releases += 1
                }
                self.events.push(e);
            }
            return false;
        }
        let printable = key.ch.is_some_and(|c| !c.is_control());
        if let Some(s) = slot {
            e.repeat = s.is_some();
            if !e.repeat {
                *s = Some((key.us, printable));
                e.overlap = self.active > 0 && printable;
                self.active += printable as usize
            }
        }
        if e.repeat {
            self.events.push(e);
            return false;
        }
        m.keys += 1;
        let Some(c) = key.ch else {
            self.events.push(e);
            return false;
        };
        if c == '\x08' {
            if let Some(old) = self.typed.pop() {
                m.pos -= 1;
                m.correct -= (old == self.target[m.pos]) as u32;
                m.fixes += 1;
                let id = code(self.target[m.pos]) as u32;
                if self.train
                    && let Some(s) = self.model.skills.get_mut(&id)
                {
                    s.fixes += 1;
                    self.model.dirty.push(id)
                }
                m.elapsed = self.carry + key.us.saturating_sub(*self.start.get_or_insert(key.us))
            }
            self.last = None;
            self.clean = false;
            self.events.push(e);
            return true;
        }
        if !printable || e.expected.is_none() {
            self.events.push(e);
            return false;
        }
        m.elapsed = self.carry + key.us.saturating_sub(*self.start.get_or_insert(key.us));
        e.iki = self
            .last
            .replace(key.us)
            .map_or(0, |t| key.us.saturating_sub(t));
        e.interruption = e.iki > 2_500_000;
        let ok = e.expected == Some(c);
        let first = i == m.attempts as usize;
        let mut ms = 0.;
        if first {
            m.attempts += 1;
            m.first += ok as u32;
            self.rhythm.error = 0.92 * self.rhythm.error + 0.08 * (!ok as u32 as f32);
            if ok && self.clean && !e.interruption && e.iki > 0 {
                m.bins[(e.iki / 80000).min(7) as usize] += 1;
                let dt = e.iki as f32 / 1000.;
                if self.rhythm.accept(dt, m) {
                    ms = dt
                }
            }
            if self.train {
                // GDK_SHIFT_MASK is normalized to bit 0 at the input boundary.
                if key.mods & 1 != 0 {
                    self.model.observe(
                        4 * crate::learner::CONTEXT + u32::from(code(self.target[i])),
                        ok,
                        ms,
                        now,
                    )
                }
                self.model.learn(&self.target, i, ok, ms, now, self.ru)
            }
        }
        self.clean = ok && first;
        m.overlaps += e.overlap as u32;
        m.printable += 1;
        m.correct += ok as u32;
        m.pos += 1;
        // One sample per active second, bounded even in very long sessions.
        let second = m.elapsed / 1_000_000;
        if second > self.last_sample && self.speed.len() < 3600 {
            self.last_sample = second;
            self.speed.push(m.net());
        }
        self.typed.push(c);
        self.events.push(e);
        true
    }
}
