use super::*;

impl Practice {
    pub(super) fn persist(self: &Rc<Self>) {
        self.revision.set(self.revision.get() + 1);
        if !self.config_writing.replace(true) {
            self.write_config();
        }
    }

    // While a write is in flight the live Config is the pending value. Never
    // queue an unbounded number of snapshots behind slow filesystem writes.
    fn write_config(self: &Rc<Self>) {
        let sequence = self.revision.get();
        let cfg = self.disk_config();
        let lock = self.save_version.clone();
        let weak = Rc::downgrade(self);
        let task = gtk::gio::spawn_blocking(move || {
            let mut last = lock.lock().unwrap();
            if sequence <= *last {
                return Ok(());
            }
            *last = sequence;
            cfg.save().map_err(|e| e.to_string())
        });
        glib::spawn_future_local(async move {
            let result = task.await;
            let Some(p) = weak.upgrade() else { return };
            if p.revision.get() != sequence {
                p.write_config();
                return;
            }
            p.config_writing.set(false);
            match result {
                Ok(Ok(())) => (),
                Ok(Err(message)) => p.hint.set_text(&message),
                Err(_) => p.hint.set_text("NoType · settings writer failed"),
            }
        });
    }
    pub(super) fn disk_config(&self) -> Config {
        let mut c = self.config.borrow().clone();
        c.unfinished = (self.rules.get() != c.rules()).then_some(self.rules.get());
        c
    }
    pub fn update(self: &Rc<Self>, c: Config) {
        let changed = c.rules() != self.config.borrow().rules();
        palette::apply(&c, &self.area, &self.provider);
        self.config.replace(c);
        self.persist();
        if changed {
            self.summary.set_visible(false);
            self.next();
        } else {
            self.rebuild();
            self.refresh();
        }
        self.area.grab_focus();
        self.sync_gate();
    }
    pub fn rebuild(self: &Rc<Self>) {
        let c = self.config.borrow().clone();
        let stat = toolbar::icon("view-statistics-symbolic", "Statistics · F3");
        let pref = toolbar::icon("emblem-system-symbolic", "Settings · F2");
        let runs = button("Runs");
        runs.add_css_class("tool");
        runs.set_tooltip_text(Some("Runs · F6"));
        for (btn, which) in [
            (&runs, Drawer::Runs),
            (&pref, Drawer::Settings),
            (&stat, Drawer::Statistics),
        ] {
            let weak = Rc::downgrade(self);
            btn.connect_clicked(move |_| {
                if let Some(p) = weak.upgrade() {
                    p.panel(which)
                }
            });
        }
        let head = toolbar::header(self, &runs, &stat, &pref);
        let deck = toolbar::deck(self);
        self.area.imp().deck.set(Some(&deck));
        while let Some(child) = self.controls.first_child() {
            self.controls.remove(&child);
        }
        self.controls.append(&head);
        self.controls.append(&deck);
        if matches!(self.mode(), Mode::Practice | Mode::Weak | Mode::Exam) {
            self.controls.append(&parameters::strip(self, &c));
        }
        self.keys.replace(vec![pref, stat, runs]);
        self.controls_state();
        let mode = self.mode();
        self.labels[1].set_text("accuracy");
        self.labels[2].set_text(if self.timed() { "remaining" } else { "time" });
        self.bar
            .set_visible(!self.zen.get() && mode != Mode::Practice);
        self.numbers[0]
            .parent()
            .unwrap()
            .set_visible(c.metrics && mode != Mode::Benchmark);
        self.showing_metrics.set(None);
        let visible = (c.keyboard || mode == Mode::Learn) && mode != Mode::Benchmark;
        let ru = self.rules.get().ru;
        if visible && self.keyboard.borrow().as_ref().is_none_or(|k| k.ru != ru) {
            if let Some(k) = self.keyboard.take() {
                self.keyboard_slot.remove(&k.view);
            }
            let k = Keyboard::new(ru, None);
            self.keyboard_slot.append(&k.view);
            self.keyboard.replace(Some(k));
            self.lit.set(None);
        }
        self.keyboard_reveal.set_reveal_child(visible);
    }
    pub(super) fn advance(self: &Rc<Self>) {
        if self.summary.is_visible() {
            if self.summary.is_sensitive() {
                self.summary.set_visible(false);
                self.flow.exam.set(Exam::Ready);
                self.refresh();
                self.sync_gate();
            }
            self.area.grab_focus();
        } else if !self.preparing.get() {
            self.next();
        }
    }
}
