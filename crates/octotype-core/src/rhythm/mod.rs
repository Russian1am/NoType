//! Calibration and persistent skill model are independent of round physics and GTK.
pub mod balance;
mod coach;
mod race;
use crate::typing::{Metrics, Progress};
use balance::*;
pub use coach::{Coach, Phase};
pub use race::{Chase, Outcome, State};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Draft {
    pub ru: bool,
    pub progress: Progress,
    pub samples: Samples,
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Samples {
    pub errors: u32,
    pub intervals: u32,
    pub mean_interval: f64,
    pub pauses: u32,
    pub pause_seconds: f64,
    sum_squares: f64,
}
impl Samples {
    pub fn record(&mut self, correct: bool, interval_us: u64) {
        self.errors += u32::from(!correct);
        if interval_us == 0 {
            return;
        }
        let dt = interval_us as f64 / 1e6;
        self.intervals += 1;
        if dt > PAUSE {
            self.pauses += 1;
            self.pause_seconds += dt;
        }
        let delta = dt - self.mean_interval;
        self.mean_interval += delta / self.intervals as f64;
        self.sum_squares += delta * (dt - self.mean_interval);
    }
    pub fn finish(&self, m: Metrics) -> Option<Calibration> {
        let accuracy = 1. - self.errors as f64 / m.printable.max(1) as f64;
        if accuracy < MIN_ACCURACY || m.net() <= 0. || self.intervals < WORDS as u32 {
            return None;
        }
        let cv = (self.sum_squares / self.intervals as f64).sqrt() / self.mean_interval;
        Some(Calibration {
            wpm: m.net(),
            accuracy,
            error_rate: 1. - accuracy,
            stability: 1. / (1. + cv),
            variation: cv,
            corrections: m.fixes,
            samples: self.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Calibration {
    pub wpm: f64,
    pub accuracy: f64,
    pub error_rate: f64,
    pub stability: f64,
    pub variation: f64,
    pub corrections: u32,
    pub samples: Samples,
}
