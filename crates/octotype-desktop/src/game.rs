use super::*;
use race::{Race, Winner};
use rhythm::{Chase, Coach, State};

pub fn title(winner: Winner) -> &'static str {
    match winner {
        Winner::Player => "You win!",
        Winner::Octopus => "Octopus wins!",
        Winner::Draw => "Draw",
    }
}

impl Practice {
    pub fn new_game(&self) {
        let enabled = self.mode() == Mode::Rhythm;
        let mut game = None;
        if enabled {
            let idx = self.rules.get().ru as usize;
            let mut profiles = self.coaches.borrow_mut();
            if profiles[idx].is_none() {
                profiles[idx] = profiles[1 - idx]
                    .as_ref()
                    .map(|other| Coach::new(other.baseline.clone()));
            }
            game = profiles[idx].as_ref().map(Chase::new);
        }
        let race = (self.mode() == Mode::Race).then(|| {
            let state = self.area.imp().session.borrow();
            Race::new(
                &state.as_ref().unwrap().target,
                self.rules.get().opponent_wpm,
                self.micros(),
            )
        });
        self.area.set_opponent(race.as_ref().map(|_| 0));
        self.sea.set_visible(game.is_some() || race.is_some());
        self.race.replace(race);
        self.game.replace(game);
        self.sea.queue_draw();
    }
    pub fn race_tick(&self, s: &mut typing::Session, us: u64, before_key: bool) -> bool {
        let mut race = self.race.borrow_mut();
        let Some(r) = race.as_mut() else { return false };
        let elapsed = s.elapsed_at(us);
        if r.winner.is_none() && !(before_key && elapsed == r.duration()) {
            r.advance(elapsed);
            self.area.set_opponent(Some(r.opponent));
        }
        if r.winner == Some(Winner::Octopus) {
            s.expired = true;
            s.m.elapsed = r.duration();
            self.sea.queue_draw();
            return true;
        }
        false
    }
    pub fn check_catch(&self, s: &mut typing::Session, us: u64) -> bool {
        if s.complete() {
            return false;
        }
        if let Some(game) = self.game.borrow_mut().as_mut() {
            game.advance(s.elapsed_at(us) as f64 / 1e6);
            if game.state == State::Caught {
                s.expired = true;
                s.m.elapsed = (game.seconds() * 1e6) as u64;
                return true;
            }
        }
        false
    }

    pub fn game_key(&self, s: &mut typing::Session, ch: Option<char>) {
        let ok = if ch == Some('\x08') {
            None
        } else {
            Some(s.m.correct as usize == s.m.pos)
        };
        if let Some(r) = self.race.borrow_mut().as_mut() {
            r.input(s.m.elapsed, s.cursor(), ok);
            self.area.set_opponent(Some(r.opponent));
            self.sea.queue_draw();
            return;
        }
        let mut game = self.game.borrow_mut();
        let Some(g) = game.as_mut() else { return };
        let mut coaches = self.coaches.borrow_mut();
        let coach = coaches[s.ru as usize].as_mut().unwrap();
        g.input(
            coach,
            s.m.elapsed as f64 / 1e6,
            s.m.correct as usize,
            s.target.len(),
            ok,
        );
        if g.state == State::Idle {
            s.reset_clock();
        }
        if !self.sea.settings().is_gtk_enable_animations() {
            self.sea.queue_draw();
        }
    }

    pub fn add_game_result(&self, b: &mut db::Batch, s: &typing::Session) {
        if let Some(r) = self.race.borrow().as_ref() {
            b.game_accuracy = Some(r.accuracy());
            if let Some(d) = &mut b.details {
                d.parameters.race = r.result();
                d.mistakes = r.mistakes.clone();
                d.mistakes.sort_unstable();
                d.mistakes.dedup();
            }
            return;
        }
        let game = self.game.borrow();
        let Some(g) = game.as_ref() else { return };
        let profiles = self.coaches.borrow();
        let coach = profiles[s.ru as usize].as_ref().unwrap();
        b.coach = Some(Box::new(coach.clone()));
        b.game_accuracy = Some(g.accuracy());
        if let Some(d) = &mut b.details {
            d.mistakes = g.mistakes.clone();
            d.mistakes.sort_unstable();
            d.mistakes.dedup();
            d.parameters.rhythm = Some(g.outcome(coach, &s.target, s.m.correct as usize));
        }
    }
    pub fn round_summary(&self, m: typing::Metrics) {
        let (title, accuracy) = if let Some(r) = self.race.borrow().as_ref() {
            (title(r.winner.expect("completed race")), r.accuracy())
        } else {
            let game = self.game.borrow();
            let g = game.as_ref().unwrap();
            (
                if g.state == State::Victory {
                    "Victory!"
                } else {
                    "The shark caught you!"
                },
                g.accuracy(),
            )
        };
        self.summary.set_label(&format!(
            "{title}   ·   {:.1} WPM   ·   {:.1}%   ·   {:.1} s    ↵ Try again",
            m.net(),
            100. * accuracy,
            m.elapsed as f64 / 1e6
        ));
        self.sea.queue_draw();
    }
}
