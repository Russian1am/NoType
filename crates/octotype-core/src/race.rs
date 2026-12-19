//! An opponent types the same Unicode scalars as the player. Build a schedule
//! once per exercise, then query it with the session's active-time clock.
use serde::{Deserialize, Serialize};

pub const DEFAULT_WPM: u32 = 60;
pub const MIN_WPM: u32 = 5;
pub const MAX_WPM: u32 = 300;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Winner {
    Player,
    Octopus,
    Draw,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Result {
    pub winner: Winner,
    pub wpm: u32,
    pub opponent: usize,
    pub total: usize,
    pub errors: u32,
}

pub struct Race {
    deadlines: Vec<u64>,
    pub wpm: u32,
    pub opponent: usize,
    pub player: usize,
    pub winner: Option<Winner>,
    pub mistakes: Vec<usize>,
    errors: u32,
    attempts: u32,
}

impl Race {
    pub fn new(target: &[char], wpm: u32, mut seed: u64) -> Self {
        assert!(!target.is_empty());
        let wpm = wpm.clamp(MIN_WPM, MAX_WPM);
        // Correlated bursts, pauses between words and an occasional hesitation.
        // Normalize cumulative weights, avoiding per-keystroke rounding drift.
        let mut random = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as f64 / (u32::MAX as f64)
        };
        let mut pace = 1.;
        let mut sum = 0.;
        let mut weights = Vec::with_capacity(target.len());
        for (i, ch) in target.iter().enumerate() {
            if i % 5 == 0 || *ch == ' ' {
                pace = 0.81 + 0.38 * random();
            }
            let pause = if i > 0 && matches!(target[i - 1], '.' | ',' | '!' | '?') {
                0.85
            } else if *ch == ' ' {
                0.24 + random() * 0.32
            } else if random() < 0.035 {
                0.73
            } else {
                0.
            };
            sum += pace * (0.83 + random() * 0.34) + pause;
            weights.push(sum);
        }
        let duration = target.len() as f64 * 12_000_000. / f64::from(wpm);
        let deadlines = weights
            .into_iter()
            .map(|x| (x / sum * duration).round() as u64)
            .collect();
        Self {
            deadlines,
            wpm,
            opponent: 0,
            player: 0,
            winner: None,
            mistakes: Vec::new(),
            errors: 0,
            attempts: 0,
        }
    }
    pub fn waiting(&self) -> bool {
        self.attempts == 0 && self.winner.is_none()
    }
    pub fn length(&self) -> usize {
        self.deadlines.len()
    }
    pub fn duration(&self) -> u64 {
        *self.deadlines.last().unwrap()
    }

    pub fn accuracy(&self) -> f64 {
        1. - self.errors as f64 / self.attempts.max(1) as f64
    }

    pub fn input(&mut self, us: u64, player: usize, key: Option<bool>) {
        if self.winner.is_some() {
            return;
        }
        if us <= self.duration() {
            self.player = player;
            if let Some(ok) = key {
                self.attempts += 1;
                if !ok {
                    self.errors += 1;
                    if self.mistakes.last() != Some(&player) {
                        self.mistakes.push(player);
                    }
                }
            }
        }
        self.advance(us);
    }

    pub fn advance(&mut self, us: u64) {
        if self.winner.is_some() {
            return;
        }
        self.opponent = self.deadlines.partition_point(|&at| at <= us);
        self.winner = match (self.player == self.length(), self.opponent == self.length()) {
            (true, true) => Some(Winner::Draw),
            (true, false) => Some(Winner::Player),
            (false, true) => Some(Winner::Octopus),
            _ => None,
        };
    }

    pub fn result(&self) -> Option<Result> {
        Some(Result {
            winner: self.winner?,
            wpm: self.wpm,
            opponent: self.opponent,
            total: self.length(),
            errors: self.errors,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn natural_intervals_keep_exact_mean() {
        for wpm in [5, 43, 60, 125, 300] {
            for n in [1, 20, 300] {
                let text: Vec<_> = "ёж, жук. ".repeat(n).chars().collect();
                let race = Race::new(&text, wpm, 0);
                let mut gaps: Vec<_> = race.deadlines.windows(2).map(|p| p[1] - p[0]).collect();
                gaps.sort_unstable();
                assert!(gaps[0] > 0 && gaps[0] < gaps[gaps.len() - 1]);
                assert!(
                    (race.duration() as f64 - text.len() as f64 * 12e6 / wpm as f64).abs() <= 0.5
                );
                assert_ne!(race.deadlines, Race::new(&text, wpm, 1).deadlines);
            }
        }
    }
    #[test]
    fn photo_finish_and_late_keys_are_independent_of_timer_ticks() {
        for (us, winner) in [
            (399999, Winner::Player),
            (400000, Winner::Draw),
            (400001, Winner::Octopus),
        ] {
            let mut r = Race::new(&['a', 'b'], 60, 6);
            r.input(0, 1, Some(true));
            r.input(us, 2, Some(true));
            r.advance(1_000_000);
            assert_eq!(r.winner, Some(winner));
            assert_eq!(r.player, if winner == Winner::Octopus { 1 } else { 2 });
        }
    }
    #[test]
    fn opponent_keeps_typing_and_corrections_count_once() {
        let mut r = Race::new(&['a', 'b', 'c'], 60, 7);
        r.input(0, 0, Some(false));
        r.input(5000, 0, None);
        r.input(12000, 1, Some(true));
        assert_eq!(r.accuracy(), 0.5);
        let t = r.deadlines[1];
        r.advance(t);
        r.advance(t);
        assert_eq!(r.opponent, 2);
        r.advance(900000);
        assert_eq!(r.winner, Some(Winner::Octopus));
        assert_eq!(r.result().unwrap().errors, 1);
        assert_eq!(r.opponent, 3);
    }
}
