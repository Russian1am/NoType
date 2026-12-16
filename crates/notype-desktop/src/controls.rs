use super::*;

impl Practice {
    pub(super) fn persist(self: &Rc<Self>) {
        let cfg = self.disk_config();
        let sequence = self.revision.get() + 1;
        self.revision.set(sequence);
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
            if let Ok(Err(message)) = task.await
                && let Some(p) = weak.upgrade()
            {
                p.hint.set_text(&message);
            }
        });
    }
    pub(super) fn disk_config(&self) -> Config {
        let mut c = self.config.borrow().clone();
        if MODES[c.mode] == Mode::Free && !c.remember_free {
            c.mode = 0;
        }
        c.unfinished = (self.rules.get() != c.rules()).then_some(self.rules.get());
        c
    }
    fn update(self: &Rc<Self>, c: Config, free: Option<String>) {
        let new_text = free.is_some_and(|text| {
            let changed = c.mode == 12 && *self.free.borrow() != text;
            self.free.replace(text);
            changed
        });
        let different = c.rules() != self.rules.get() || new_text;
        let empty = self
            .area
            .imp()
            .session
            .borrow()
            .as_ref()
            .unwrap()
            .m
            .attempts
            == 0;
        palette::apply(&c, &self.area, &self.provider);
        self.config.replace(c);
        self.persist();
        self.rebuild();
        if different && empty {
            self.next();
        } else {
            self.refresh();
        }
        self.area.grab_focus();
    }
    pub(super) fn rebuild(self: &Rc<Self>) {
        let Some(win) = self.win.upgrade() else {
            return;
        };
        let c = Rc::new(self.config.borrow().clone());
        let weak = Rc::downgrade(self);
        let change: toolbar::Change = Rc::new(move |mut cfg| {
            if let Some(p) = weak.upgrade() {
                let current = p.config.borrow();
                cfg.display = current.display;
                cfg.colors = current.colors.clone();
                cfg.profiles = current.profiles.clone();
                cfg.smooth = current.smooth;
                drop(current);
                p.update(cfg, None);
            }
        });
        let stat = toolbar::icon(
            "view-statistics-symbolic",
            c.t("Статистика · F3", "Statistics · F3"),
        );
        let pref = toolbar::icon(
            "preferences-system-symbolic",
            c.t("Настройки · F2", "Settings · F2"),
        );
        let colors = toolbar::icon("weather-clear-symbolic", c.t("Цвета · F4", "Colors · F4"));
        let runs = button(c.t("Забеги", "Runs"));
        runs.add_css_class("tool");
        runs.set_tooltip_text(Some(c.t("История · F6", "History · F6")));
        let skip = toolbar::icon("view-refresh-symbolic", c.t("Дальше · F5", "Next · F5"));
        let choose = button("");
        let (header, zen) = toolbar::header(&c, &runs, &stat, &pref, &colors, &change);
        let deck = toolbar::deck(&c, &win, &change, &choose, &skip);
        let weak = Rc::downgrade(self);
        let quick = options::controls(&c, &self.area, move |cfg| {
            if let Some(p) = weak.upgrade() {
                let mut current = p.config.borrow_mut();
                let color_changed = current.colors != cfg.colors;
                current.display = cfg.display;
                current.smooth = cfg.smooth;
                if color_changed {
                    current.colors = cfg.colors;
                    current.profiles = cfg.profiles;
                    palette::apply(&current, &p.area, &p.provider);
                }
                drop(current);
                p.persist();
            }
        });
        deck.append(&quick);
        while let Some(child) = self.controls.first_child() {
            self.controls.remove(&child);
        }
        self.controls.append(&header);
        self.controls.append(&deck);
        let weak = Rc::downgrade(self);
        zen.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.toggle_zen()
            }
        });
        let weak = Rc::downgrade(self);
        skip.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.advance()
            }
        });
        let weak = Rc::downgrade(self);
        runs.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade()
                && let Some(w) = p.win.upgrade()
            {
                history::show(&w, &p.config.borrow())
            }
        });
        let weak = Rc::downgrade(self);
        colors.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade()
                && let Some(w) = p.win.upgrade()
            {
                let weak = Rc::downgrade(&p);
                palette::editor(&w, &p.area, &p.provider, &p.config.borrow(), move |c| {
                    if let Some(p) = weak.upgrade() {
                        p.update(c, None)
                    }
                });
            }
        });
        for b in [&pref, &choose] {
            let weak = Rc::downgrade(self);
            let btn = colors.downgrade();
            b.connect_clicked(move |_| {
                if let Some(p) = weak.upgrade()
                    && let Some(w) = p.win.upgrade()
                {
                    let weak = Rc::downgrade(&p);
                    settings(
                        &w,
                        &p.config.borrow(),
                        &p.free.borrow(),
                        btn.clone(),
                        move |c, t| {
                            if let Some(p) = weak.upgrade() {
                                p.update(c, Some(t))
                            }
                        },
                    );
                }
            });
        }
        let weak = Rc::downgrade(self);
        stat.connect_clicked(move |b| {
            if !b.is_sensitive() {
                return;
            }
            let Some(p) = weak.upgrade() else { return };
            let profile = p.active_config().profile();
            let weak = weak.clone();
            b.set_sensitive(false);
            let btn = b.downgrade();
            glib::spawn_future_local(async move {
                let result = gtk::gio::spawn_blocking(move || {
                    db::open(&dir("DATA").join("notype.db"), false)
                        .and_then(|db| db::stats(&db, profile))
                })
                .await;
                let (Some(p), Some(btn)) = (weak.upgrade(), btn.upgrade()) else {
                    return;
                };
                btn.set_sensitive(true);
                if let Ok(Ok(data)) = result
                    && let Some(w) = p.win.upgrade()
                {
                    stats(
                        &w,
                        &p.active_config(),
                        &p.area.imp().session.borrow().as_ref().unwrap().model,
                        data,
                    )
                } else {
                    p.hint.set_text("SQLite · ошибка чтения / read failed");
                }
            });
        });
        self.keys.replace(vec![pref, stat, colors, skip, runs]);
        let mode = MODES[self.rules.get().mode];
        self.labels[1].set_text(if mode == Mode::Smooth {
            c.t("ритм", "rhythm")
        } else {
            c.t("точность", "accuracy")
        });
        self.labels[2].set_text(c.t("время", "time"));
        self.numbers[0]
            .parent()
            .unwrap()
            .set_visible(c.metrics && mode != Mode::Benchmark);
        self.showing_metrics.set(None);
        if let Some(k) = self.keyboard.take() {
            self.keyboard_slot.remove(&k.view);
        }
        if (c.keyboard || mode == Mode::Learn) && mode != Mode::Benchmark {
            let k = Keyboard::new(self.rules.get().ru, None);
            self.keyboard_slot.append(&k.view);
            self.keyboard.replace(Some(k));
            self.lit.set(None);
        }
    }
    pub(super) fn advance(self: &Rc<Self>) {
        if self.summary.is_visible() {
            if self.summary.is_sensitive() {
                self.summary.set_visible(false);
            }
            self.area.grab_focus();
        } else if !self.preparing.get() {
            self.next();
        }
    }
}
