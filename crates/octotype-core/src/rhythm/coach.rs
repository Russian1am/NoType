use super::{Calibration, balance::*};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Phase {
    Stable,
    Increasing,
    Validation,
    Rollback,
    Recovery,
}

/// Independent, non-overlapping evidence blocks prevent counting one bad key
/// repeatedly as the overlapping accuracy window slides.
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
struct Evidence {
    n: u32,
    errors: u32,
    correct: u32,
    seconds: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Coach {
    pub baseline: Calibration,
    pub stable: f64,
    pub stable_accuracy: f64,
    pub target: f64,
    pub phase: Phase,
    pub passed: u32,
    pub failed: u32,
    pub growth: f64,
    pub confidence: f64,
    pub cooldown: f64,
    pub speed: f64,
    pub variance: f64,
    pub accuracy: f64,
    recent: VecDeque<bool>,
    chunk: Evidence,
    evidence: Evidence,
    bad: u8,
    faster: u8,
}

impl Coach {
    pub fn new(baseline: Calibration) -> Self {
        // A variable natural rhythm warrants a modest initial margin.
        let initial = baseline.wpm * (1. - START_MARGIN * (1. - baseline.stability));
        Self {
            stable: initial,
            stable_accuracy: baseline.accuracy,
            target: initial,
            phase: Phase::Stable,
            passed: 0,
            failed: 0,
            growth: MAX_STEP,
            confidence: 0.,
            cooldown: 0.,
            speed: baseline.wpm,
            variance: 0.,
            accuracy: baseline.accuracy,
            recent: VecDeque::with_capacity(ACCURACY_WINDOW),
            chunk: Evidence::default(),
            evidence: Evidence::default(),
            bad: 0,
            faster: 0,
            baseline,
        }
    }

    pub fn valid(&self) -> bool {
        self.target.is_finite()
            && self.target > 0.
            && self.stable > 0.
            && self.baseline.wpm > 0.
            && self.recent.len() <= ACCURACY_WINDOW
            && self.chunk.n < CHUNK
    }

    pub fn observe(&mut self, ok: bool, advance: bool, dt: f64) {
        if self.recent.len() == ACCURACY_WINDOW {
            self.recent.pop_front();
        }
        self.recent.push_back(ok);
        let c = &mut self.chunk;
        c.n += 1;
        c.errors += u32::from(!ok);
        // No time interval exists for a first key. It cannot provide speed credit.
        if dt > 0. {
            c.seconds += dt;
            c.correct += u32::from(advance);
            self.cooldown = (self.cooldown - dt).max(0.);
        }
        if c.n < CHUNK {
            return;
        }
        let c = std::mem::take(&mut self.chunk);
        self.accuracy =
            self.recent.iter().filter(|&&b| b).count() as f64 / self.recent.len() as f64;
        if c.seconds <= 0. {
            return;
        }
        let speed = 12. * c.correct as f64 / c.seconds;
        let delta = speed - self.speed;
        self.speed += SPEED_EMA * delta;
        self.variance = (1. - SPEED_EMA) * (self.variance + SPEED_EMA * delta * delta);
        let spread = self.variance.sqrt() / self.speed.max(0.01);
        let quality = 1. - c.errors as f64 / c.n as f64;
        let floor = self.stable_accuracy - MAX_DROP;
        let goal = ACCURACY_GOAL
            .min(self.baseline.accuracy + ACCURACY_INCREMENT)
            .max(floor);
        let clean = quality >= floor && self.accuracy >= floor;
        self.bad = if !clean && c.errors > 0 {
            self.bad.saturating_add(1)
        } else {
            0
        };
        match self.phase {
            Phase::Rollback => self.phase = Phase::Recovery,
            Phase::Recovery => {
                if self.cooldown == 0. && clean && self.accuracy >= goal {
                    self.phase = Phase::Stable;
                    self.bad = 0;
                }
            }
            Phase::Stable => {
                if self.accuracy < goal
                    || spread > MAX_VARIATION
                    || speed < self.target * (1. - TOLERANCE)
                {
                    self.evidence = Evidence::default();
                    self.confidence = 0.;
                    self.faster = 0;
                    return;
                }
                self.faster = if speed >= self.stable * HEADROOM {
                    self.faster.saturating_add(1)
                } else {
                    0
                };
                // Keep a long plateau from drowning out later improvements.
                if self.evidence.n >= 2 * EVIDENCE && self.evidence.seconds >= 2. * STABLE_TIME {
                    self.evidence = Evidence::default();
                }
                self.evidence.add(&c);
                let e = &self.evidence;
                self.confidence = (e.seconds / STABLE_TIME)
                    .min(e.n as f64 / EVIDENCE as f64)
                    .min(1.);
                let pace = (12. * e.correct as f64 / e.seconds).min(self.speed);
                if self.faster < FAST_CHUNKS
                    || self.confidence < 1.
                    || pace < self.stable * HEADROOM
                    || !clean
                {
                    return;
                }
                let margin = ((pace / self.stable - 1.) / FULL_MARGIN).clamp(0., 1.);
                let quality = (1. - (1. - self.accuracy) * ERROR_WEIGHT).clamp(0.3, 1.);
                let reliability = (1. - spread / MAX_VARIATION).max(0.);
                let step = (self.growth * margin * quality * reliability).clamp(MIN_STEP, MAX_STEP);
                self.stable_accuracy = self.accuracy;
                self.target = self.stable * (1. + step);
                self.phase = Phase::Increasing;
                self.faster = 0;
                self.evidence = Evidence::default();
                self.bad = 0;
            }
            Phase::Increasing | Phase::Validation => {
                self.phase = Phase::Validation;
                self.evidence.add(&c);
                let e = &self.evidence;
                let enough = e.n >= EVIDENCE && e.seconds >= VALIDATE_TIME;
                let sustained = self.bad >= BAD_CHUNKS && e.errors >= 3;
                if !enough && !sustained {
                    return;
                }
                let accuracy = 1. - e.errors as f64 / e.n as f64;
                let mastered = 12. * e.correct as f64 / e.seconds >= self.target
                    && accuracy >= floor
                    && self.accuracy >= floor
                    && spread <= MAX_VARIATION;
                if sustained || (!mastered && e.errors != 1) || (!mastered && e.n >= 2 * EVIDENCE) {
                    self.failed += 1;
                    let attempted = self.target / self.stable - 1.;
                    self.growth = (attempted * STEP_REDUCTION).max(MIN_STEP);
                    self.target = self.stable;
                    self.phase = Phase::Rollback;
                    self.cooldown = RECOVER_TIME;
                } else if mastered {
                    self.passed += 1;
                    self.stable = self.target;
                    self.stable_accuracy = accuracy;
                    self.growth = (self.growth * GROWTH_REWARD).min(MAX_STEP);
                    self.phase = Phase::Stable;
                } else {
                    return;
                }
                self.evidence = Evidence::default();
                self.bad = 0;
                self.confidence = 0.;
            }
        }
    }
}
impl Evidence {
    fn add(&mut self, c: &Self) {
        self.n += c.n;
        self.correct += c.correct;
        self.errors += c.errors;
        self.seconds += c.seconds;
    }
}
