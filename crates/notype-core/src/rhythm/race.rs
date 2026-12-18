use super::{Coach, balance::*};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Safe,
    Warning,
    Danger,
    Victory,
    Caught,
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub victory: bool,
    pub words: usize,
    pub progress: f64,
    pub start: f64,
    pub end: f64,
    pub stable: f64,
    pub delta: f64,
    pub passed: u32,
    pub failed: u32,
    pub errors: u32,
    pub accuracy: f64,
}

/// All timestamps come from Session's pause-aware clock. No wall-clock or GTK
/// dependencies. A fixed integration step makes catch time independent of FPS.
pub struct Chase {
    pub state: State,
    pub gap: f64,
    pub progress: f64,
    pub target: f64,
    pub live: f64,
    pub mistakes: Vec<usize>,
    start: f64,
    passed: u32,
    failed: u32,
    elapsed: f64,
    last_key: Option<f64>,
    grace: f64,
    goal: f64,
    high: usize,
    count: u32,
    errors: u32,
    recent: VecDeque<(f64, usize)>,
}
impl Chase {
    pub fn new(coach: &Coach) -> Self {
        Self {
            state: State::Idle,
            gap: START_LEAD,
            progress: 0.,
            target: coach.target,
            live: coach.target,
            mistakes: Vec::new(),
            start: coach.target,
            passed: coach.passed,
            failed: coach.failed,
            elapsed: 0.,
            last_key: None,
            grace: 0.,
            goal: coach.target,
            high: 0,
            count: 0,
            errors: 0,
            recent: VecDeque::with_capacity(128),
        }
    }
    pub fn ended(&self) -> bool {
        matches!(self.state, State::Victory | State::Caught)
    }
    pub fn accuracy(&self) -> f64 {
        1. - self.errors as f64 / self.count.max(1) as f64
    }
    pub fn seconds(&self) -> f64 {
        self.elapsed
    }
    pub fn advance(&mut self, now: f64) {
        if self.state == State::Idle || self.ended() {
            return;
        }
        while self.elapsed + TICK <= now {
            self.elapsed += TICK;
            let from = self.elapsed - WINDOW;
            while self.recent.get(1).is_some_and(|s| s.0 <= from) {
                self.recent.pop_front();
            }
            let base = self.recent.front().map_or(0, |s| s.1);
            let gained = self.recent.back().map_or(0, |s| s.1).saturating_sub(base);
            // Fill the unobserved part of the window with calibrated pace.
            let raw =
                12. * gained as f64 / WINDOW + self.start * (1. - self.elapsed / WINDOW).max(0.);
            self.live += (raw - self.live) * (1. - (-TICK / LIVE_SMOOTHING).exp());
            self.target += (self.goal - self.target) * (1. - (-TICK / RAMP).exp());
            let drift = self.live / self.target - 1.;
            let rate = if drift < -TOLERANCE {
                let deficit = ((-drift - TOLERANCE) / (1. - TOLERANCE)).min(1.);
                -CATCH_RATE
                    * deficit.powf(DEFICIT_POWER)
                    * if self.elapsed < self.grace {
                        GRACE_FACTOR
                    } else {
                        1.
                    }
            } else {
                ESCAPE_RATE * (drift - TOLERANCE).clamp(0., 1.)
            };
            self.gap = (self.gap + rate * TICK).clamp(0., 1.);
            self.state = if self.gap <= 0. {
                State::Caught
            } else if self.gap < DANGER {
                State::Danger
            } else if self.gap < WARNING {
                State::Warning
            } else {
                State::Safe
            };
            if self.ended() {
                break;
            }
        }
    }

    /// None means Backspace. Typing a previously erased position again is not
    /// new evidence of speed. Incorrect presses still count on every retry.
    pub fn input(
        &mut self,
        coach: &mut Coach,
        now: f64,
        position: usize,
        len: usize,
        key: Option<bool>,
    ) {
        self.advance(now);
        if self.ended() {
            return;
        }
        if let Some(ok) = key {
            self.count += 1;
            if !ok {
                self.errors += 1;
                if self.mistakes.last() != Some(&position) {
                    self.mistakes.push(position);
                }
            }
            if self.state == State::Idle && ok {
                self.state = State::Safe;
            }
            let dt = self.last_key.map_or(0., |t| (now - t).max(0.));
            if !ok || position > self.high {
                if self.state != State::Idle {
                    self.last_key = Some(now);
                }
                coach.observe(ok, ok && position > self.high, dt);
                self.high = self.high.max(position);
            }
            if coach.target > self.goal {
                self.grace = self.elapsed + RAMP;
            }
            self.goal = coach.target;
        }
        if self.state != State::Idle {
            self.recent.push_back((now, position));
            self.progress = position as f64 / len.max(1) as f64;
            if position == len {
                self.state = State::Victory;
            }
        }
    }
    pub fn outcome(&self, coach: &Coach, text: &[char], pos: usize) -> Outcome {
        let victory = self.state == State::Victory;
        Outcome {
            victory,
            words: text[..pos].iter().filter(|&&c| c == ' ').count() + usize::from(victory),
            progress: self.progress,
            start: self.start,
            end: coach.target,
            delta: coach.target - self.start,
            stable: coach.stable,
            passed: coach.passed - self.passed,
            failed: coach.failed - self.failed,
            errors: self.errors,
            accuracy: self.accuracy(),
        }
    }
}
