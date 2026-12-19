//! An independent TypingArea in the same window protects the user's resume
//! slot while onboarding. Only the writer thread serializes the draft.
use super::*;
use rhythm::{Coach, Draft, Samples, balance::WORDS};

pub struct Intro {
    pub page: Panel,
    area: TypingArea,
    samples: RefCell<Samples>,
    status: gtk::Label,
    progress: gtk::ProgressBar,
    saving: Cell<bool>,
    mandatory: bool,
    dirty: Cell<bool>,
    writing: Cell<bool>,
    scheduled: Cell<bool>,
}

impl Intro {
    pub fn focus(&self) {
        self.area.grab_focus();
    }
    fn draft(&self) -> Draft {
        let session = self.area.imp().session.borrow();
        let s = session.as_ref().unwrap();
        Draft {
            ru: s.ru,
            progress: s.checkpoint(),
            samples: self.samples.borrow().clone(),
        }
    }

    pub fn checkpoint(self: &Rc<Self>, p: &Rc<Practice>, closing: bool) {
        if !self.mandatory || self.saving.get() {
            return;
        }
        if !closing && self.writing.replace(true) {
            self.dirty.set(true);
            return;
        }
        let rx = p
            .worker
            .borrow()
            .as_ref()
            .unwrap()
            .calibration(db::CalibrationWrite::Pending(self.draft()));
        if closing {
            return;
        }
        let weak = Rc::downgrade(self);
        let owner = Rc::downgrade(p);
        glib::timeout_add_local(Duration::from_millis(100), move || {
            use std::sync::mpsc::TryRecvError;
            let (Some(i), Some(p)) = (weak.upgrade(), owner.upgrade()) else {
                return glib::ControlFlow::Break;
            };
            match rx.try_recv() {
                Err(TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Ok(Ok(())) => (),
                _ => i
                    .status
                    .set_text("Could not save progress. Check storage and keep this window open."),
            }
            i.writing.set(false);
            if i.dirty.take() {
                i.checkpoint(&p, false);
            }
            glib::ControlFlow::Break
        });
    }

    pub fn busy(&self) {
        self.status
            .set_text("Database busy · Saving will resume automatically");
    }

    pub fn pause(&self, p: &Practice) {
        if let Some(s) = self.area.imp().session.borrow_mut().as_mut() {
            s.pause(p.micros());
        }
    }

    fn set_text(self: &Rc<Self>, p: &Rc<Practice>, ru: bool, draft: Option<Draft>) {
        if self.saving.get() {
            return;
        }
        let s = if let Some(d) = draft {
            self.samples.replace(d.samples);
            typing::Session::restore(d.progress, ru, Default::default(), false)
        } else {
            self.samples.replace(Samples::default());
            let mut sel = Selector::new(lesson::corpus(ru), now() as u64);
            sel.mode = Mode::Exam;
            sel.limit = 2000;
            let mut session = typing::Session::new(
                &sel.block(&Default::default(), now(), WORDS),
                ru,
                Default::default(),
            );
            session.train = false;
            session
        };
        let complete = s.complete();
        self.area.set(s);
        self.refresh();
        if complete {
            self.status
                .set_text("Press Backspace and retype the final letter to retry saving.");
        }
        self.checkpoint(p, false);
        self.area.grab_focus();
    }

    fn refresh(&self) {
        let current = self.area.imp().session.borrow();
        let s = current.as_ref().unwrap();
        let words =
            s.target[..s.m.pos].iter().filter(|&&c| c == ' ').count() + usize::from(s.complete());
        self.status.set_text(&format!(
            "{}   ·   {words} / {WORDS} words",
            if s.ru { "Russian" } else { "English" }
        ));
        self.progress
            .set_fraction(s.m.pos as f64 / s.target.len() as f64);
        self.area.imp().hidden.set(false);
        self.area.queue_draw();
    }

    pub fn key(self: &Rc<Self>, p: &Rc<Practice>, key: typing::Key) -> glib::Propagation {
        use glib::Propagation::*;
        if self.saving.get() {
            return Stop;
        }
        if !self.area.has_focus() {
            return Proceed;
        }
        let mut current = self.area.imp().session.borrow_mut();
        let s = current.as_mut().unwrap();
        if key.ch.is_some_and(|x| layout_mismatch(x, s.ru)) && !key.up {
            self.status.set_text(if s.ru {
                "Switch to the Russian layout"
            } else {
                "Switch to the English layout"
            });
            s.pause(key.us);
            return Stop;
        }
        let changed = s.input(key, now());
        if changed
            && let Some(e) = s.events.last()
            && key.ch != Some('\x08')
        {
            self.samples
                .borrow_mut()
                .record(key.ch == e.expected, e.iki);
        }
        s.events.clear();
        if !changed {
            return Stop;
        }
        let complete = s.complete();
        let ru = s.ru;
        let m = s.m;
        drop(current);
        self.refresh();
        if complete {
            let sample = self.samples.borrow().finish(m);
            if let Some(baseline) = sample {
                let mut coach = Coach::new(baseline);
                if let Some(old) = &p.coaches.borrow()[ru as usize] {
                    coach.passed = old.passed;
                    coach.failed = old.failed;
                }
                self.save(p, ru, coach);
            } else {
                self.set_text(p, ru, None);
                self.status.set_text(
                    "Please try again at a comfortable pace. Aim for at least 50% accuracy.",
                );
            }
        } else if self.mandatory && !self.scheduled.replace(true) {
            let weak = Rc::downgrade(p);
            let page = Rc::downgrade(self);
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                if let (Some(p), Some(i)) = (weak.upgrade(), page.upgrade()) {
                    i.scheduled.set(false);
                    i.checkpoint(&p, false);
                }
            });
        }
        Stop
    }

    fn save(self: &Rc<Self>, p: &Rc<Practice>, ru: bool, coach: Coach) {
        self.saving.set(true);
        self.status.set_text("Saving calibration…");
        let rx = p
            .worker
            .borrow()
            .as_ref()
            .unwrap()
            .calibration(db::CalibrationWrite::Complete(ru, coach.clone()));
        let weak = Rc::downgrade(p);
        glib::spawn_future_local(async move {
            let result = gtk::gio::spawn_blocking(move || rx.recv()).await;
            let Some(p) = weak.upgrade() else { return };
            if matches!(result, Ok(Ok(Ok(())))) {
                p.coaches.borrow_mut()[ru as usize] = Some(coach);
                p.leave_intro(Some(ru));
            } else if let Some(i) = p.intro.borrow().as_ref() {
                i.saving.set(false);
                i.status.set_text(
                    "Could not save. Press Backspace and retype the final letter to retry.",
                );
            }
        });
    }
}
impl Practice {
    pub fn calibrate(self: &Rc<Self>, draft: Option<Draft>) {
        if self.intro.borrow().is_some() || self.preparing.get() {
            return;
        }
        let mandatory = self.coaches.borrow().iter().all(Option::is_none);
        let c = self.config.borrow().clone();
        let ru = draft.as_ref().map_or(c.ru, |d| d.ru);
        let page = Panel::new(Vertical, 14);
        page.set_margin_top(36);
        page.set_margin_bottom(32);
        page.set_margin_start(30);
        page.set_margin_end(30);
        let logo = gtk::Image::from_icon_name("io.github.Russian1am.OctoType");
        logo.set_pixel_size(50);
        page.append(&logo);
        page.append(&label(
            if mandatory {
                "Calibration required"
            } else {
                "Recalibrate"
            },
            "headline",
        ));
        let msg = label(
            "Let’s find your natural typing rhythm. Type the following 20 words at a comfortable pace. Focus on accuracy rather than speed.",
            "dim",
        );
        msg.set_wrap(true);
        msg.set_max_width_chars(64);
        msg.set_halign(gtk::Align::Center);
        msg.set_justify(gtk::Justification::Center);
        page.append(&msg);
        let controls = Panel::new(Horizontal, 8);
        controls.set_halign(gtk::Align::Center);
        page.append(&controls);
        let area: TypingArea = glib::Object::new();
        area.set_vexpand(true);
        area.set_size_request(320, 68);
        area.set_focusable(true);
        area.set_overflow(gtk::Overflow::Hidden);
        let mut style = c.clone();
        style.display.half = false;
        palette::apply(&style, &area, &self.provider);
        let focus = gtk::GestureClick::new();
        let w = area.downgrade();
        focus.connect_pressed(move |_, _, _, _| {
            if let Some(a) = w.upgrade() {
                a.grab_focus();
            }
        });
        area.add_controller(focus);
        let status = label("", "tag");
        status.set_wrap(true);
        let progress = gtk::ProgressBar::new();
        page.append(&area);
        page.append(&progress);
        page.append(&status);
        let i = Rc::new(Intro {
            page,
            area,
            status,
            progress,
            samples: RefCell::default(),
            saving: Cell::new(false),
            mandatory,
            dirty: Cell::new(false),
            writing: Cell::new(false),
            scheduled: Cell::new(false),
        });
        for (name, language) in [
            ("English", Some(false)),
            ("Russian", Some(true)),
            ("Calibrate", None),
        ] {
            let b = button(name);
            if language.is_none() {
                b.add_css_class("primary");
            }
            let weak = Rc::downgrade(self);
            b.connect_clicked(move |button| {
                let Some(p) = weak.upgrade() else { return };
                if let Some(i) = p.intro.borrow().as_ref() {
                    if let Some(ru) = language {
                        let changed = i
                            .area
                            .imp()
                            .session
                            .borrow()
                            .as_ref()
                            .is_some_and(|s| s.ru != ru);
                        if changed {
                            i.set_text(&p, ru, None);
                        }
                    } else {
                        button.set_label("Typing…");
                        button.set_sensitive(false);
                    }
                    i.area.grab_focus();
                }
            });
            controls.append(&b);
        }
        if !mandatory {
            let cancel = button("Cancel");
            let weak = Rc::downgrade(self);
            cancel.connect_clicked(move |_| {
                if let Some(p) = weak.upgrade()
                    && p.intro.borrow().as_ref().is_some_and(|i| !i.saving.get())
                {
                    p.leave_intro(None);
                }
            });
            controls.append(&cancel);
        }
        let weak = Rc::downgrade(self);
        i.area.connect_has_focus_notify(move |a| {
            if !a.has_focus()
                && let Some(p) = weak.upgrade()
                && let Some(i) = p.intro.borrow().as_ref()
            {
                i.pause(&p);
            }
        });
        self.intro.replace(Some(i.clone()));
        self.stack.add_named(&i.page, Some("calibration"));
        self.stack.set_visible_child(&i.page);
        i.set_text(self, ru, draft);
        self.sync_gate();
    }
    fn leave_intro(self: &Rc<Self>, language: Option<bool>) {
        let Some(i) = self.intro.take() else { return };
        self.stack.set_visible_child_name("practice");
        self.stack.remove(&i.page);
        palette::apply(&self.config.borrow(), &self.area, &self.provider);
        self.area.grab_focus();
        self.sync_gate();
        if i.mandatory {
            let mut cfg = self.config.borrow().clone();
            if let Some(ru) = language
                && ru != cfg.ru
                && self
                    .area
                    .imp()
                    .session
                    .borrow()
                    .as_ref()
                    .is_some_and(|s| s.m.keys == 0)
            {
                cfg.ru = ru;
                if let Some(t) = &mut cfg.rhythm {
                    t.ru = ru;
                }
                if let Some(t) = &mut cfg.race {
                    t.ru = ru;
                }
                self.update(cfg);
                return;
            }
            if self.complete() {
                self.next();
                return;
            }
        }
        if language.is_some() {
            self.new_game();
        }
        self.rebuild();
        self.refresh();
    }
}
