use super::*;
use rhythm::{Chase, Coach, State};

impl Practice {
    pub fn new_chase(&self) {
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
        self.sea.set_visible(game.is_some());
        self.game.replace(game);
        self.sea.queue_draw();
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
        let mut game = self.game.borrow_mut();
        let Some(g) = game.as_mut() else { return };
        let mut coaches = self.coaches.borrow_mut();
        let coach = coaches[s.ru as usize].as_mut().unwrap();
        let ok = if ch == Some('\x08') {
            None
        } else {
            Some(s.m.correct as usize == s.m.pos)
        };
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
        let game = self.game.borrow();
        let g = game.as_ref().unwrap();
        let title = if g.state == State::Victory {
            "Victory!"
        } else {
            "The shark caught you!"
        };
        self.summary.set_label(&format!(
            "{title}   ·   {:.1} WPM   ·   {:.1}%   ·   {:.1} s    ↵ Try again",
            m.net(),
            100. * g.accuracy(),
            m.elapsed as f64 / 1e6
        ));
        self.sea.queue_draw();
    }
}
