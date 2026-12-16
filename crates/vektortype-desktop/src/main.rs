mod benchmark;
mod palette;
mod toolbar;
use palette::theme;
mod area;
mod config;
mod lesson;
mod ui;
use area::TypingArea;
use config::{Config, dir};
use gtk::{Box as Panel, Orientation::*, gdk, glib, prelude::*, subclass::prelude::*};
use std::{
    cell::{Cell, RefCell},
    env,
    path::Path,
    rc::Rc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use ui::*;
use vektortype_core::{adaptive::Selector, typing::Key, *};
use vektortype_storage as db;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
fn layout_mismatch(x: char, ru: bool) -> bool {
    x.is_alphabetic() && ((x.is_ascii() && ru) || (!ru && code(x) >= 128))
}
#[test]
fn latin_and_cyrillic() {
    assert!(layout_mismatch('D', true) && layout_mismatch('Ё', false));
    assert!(
        !layout_mismatch('!', true) && !layout_mismatch('Й', true) && !layout_mismatch('y', false)
    );
}
struct Practice {
    area: TypingArea,
    sel: RefCell<Selector>,
    config: Rc<Config>,
    worker: RefCell<Option<db::Worker>>,
    started: Cell<i64>,
    origin: Instant,
    offset: u64,
    epoch: i64,
    saving: Cell<bool>,
    clock: Cell<bool>,
    reserve: RefCell<String>,
    pending: Cell<bool>,
    completed_words: Cell<usize>,
    free: String,
    numbers: [gtk::Label; 3],
    hint: gtk::Label,
    keyboard: Option<Keyboard>,
    showing_metrics: Cell<Option<bool>>,
    bar: gtk::ProgressBar,
    lit: Cell<Option<char>>,
    zen: Cell<bool>,
    chrome: Vec<glib::WeakRef<gtk::Widget>>,
    count: gtk::Label,
    bench: bool,
    samples: RefCell<Vec<f64>>,
}
impl Practice {
    fn toggle_zen(&self) {
        self.zen.set(!self.zen.get());
        for w in self.chrome.iter().filter_map(|w| w.upgrade()) {
            w.set_visible(!self.zen.get())
        }
        if !self.zen.get() {
            self.refresh();
        }
        self.area.grab_focus();
    }
    fn refresh(&self) {
        if self.zen.get() {
            return;
        }
        let session = self.area.imp().session.borrow();
        let s = session.as_ref().unwrap();
        let m = s.m;
        let c = &self.config;
        let mode = MODES[c.mode];
        let complete = s.complete();
        let visible = m.attempts > 0;
        let meters = c.metrics && mode != Mode::Benchmark;
        if self.showing_metrics.replace(Some(visible)) != Some(visible) {
            let opacity = if visible { 1. } else { 0. };
            if meters && let Some(panel) = self.numbers[0].parent() {
                panel.set_opacity(opacity)
            }
            self.count.set_opacity(opacity);
            self.bar.set_opacity(opacity);
        }
        if let Some(keyboard) = &self.keyboard {
            let next = s.target.get(m.pos).copied();
            keyboard.light(self.lit.replace(next), next);
        }
        let fraction = if c.timed() {
            (m.elapsed as f64 / 1e6 / c.seconds as f64).min(1.)
        } else {
            m.pos as f64 / s.target.len() as f64
        };
        if self.bar.fraction() != fraction {
            self.bar.set_fraction(fraction);
        }
        set_changed(&self.count, &format!("{} / {}", m.pos, s.target.len()));
        if meters {
            self.refresh_meters(m, mode, complete);
        }
        let msg = if complete {
            c.t(
                "Готово   ·   Enter  следующий блок",
                "Done   ·   Enter  next block",
            )
        } else if m.fatigue > 0.4 {
            c.t("Попробуйте сделать перерыв", "Consider a short break")
        } else {
            match mode {
                Mode::Accuracy => c.t(
                    "Цель   ·   98% с первой попытки",
                    "Target   ·   98% first pass",
                ),
                Mode::Speed if !m.safe() => c.t(
                    "Сначала 97% точности и менее 4% исправлений",
                    "First reach 97% accuracy with fewer than 4% corrections",
                ),
                Mode::Smooth => c.t("Сохраняйте ровный ритм", "Keep a steady rhythm"),
                Mode::Benchmark => c.t(
                    "Новый текст   ·   без подсказок",
                    "Unseen text   ·   no hints",
                ),
                Mode::Learn => c.t(
                    "Цвета от краёв к центру   ·   мизинец, безымянный, средний, указательный",
                    "Outside in   ·   little, ring, middle, index",
                ),
                _ if m.attempts == 0 => "",
                _ => c.t("Тренировка", "Practice"),
            }
        };
        if complete && matches!(mode, Mode::Benchmark | Mode::Speed | Mode::Accuracy) {
            self.hint.set_text(&format!(
                "{}   ·   {:.1} WPM   /   {:.1}%   ·   Enter",
                if mode == Mode::Speed && !m.safe() {
                    c.t("Сначала точность", "Accuracy first")
                } else {
                    modes(c)[c.mode]
                },
                m.net(),
                100. * m.accuracy()
            ));
        } else if m.attempts == 0 && mode == Mode::Adaptive {
            let review = weak(&s.model);
            if review.is_empty() {
                set_changed(&self.hint, msg);
            } else {
                set_changed(
                    &self.hint,
                    &format!("{}   ·   {review}", c.t("Для повторения", "Review")),
                );
            }
        } else {
            set_changed(&self.hint, msg)
        }
    }
    fn refresh_meters(&self, m: typing::Metrics, mode: Mode, complete: bool) {
        let c = &self.config;
        let values = if m.attempts == 0 {
            ["—".into(), "—".into(), "0:00".into()]
        } else {
            let sec = if c.timed() {
                u64::from(c.seconds).saturating_sub(m.elapsed / 1000000)
            } else {
                m.elapsed / 1000000
            };
            [
                if m.elapsed < 500000
                    || mode == Mode::Accuracy && !complete
                    || mode == Mode::Speed && !m.safe()
                {
                    "—".into()
                } else {
                    format!("{:.0}", m.net())
                },
                if mode == Mode::Smooth {
                    format!("{:.0}%", 100. * m.consistency)
                } else {
                    format!("{:.1}%", 100. * m.first_pass())
                },
                format!("{}:{:02}", sec / 60, sec % 60),
            ]
        };
        for (l, v) in self.numbers.iter().zip(values) {
            set_changed(l, &v)
        }
    }
    fn micros(&self) -> u64 {
        self.offset + self.origin.elapsed().as_micros() as u64
    }
    fn flush(&self, finish: bool, drain: bool) {
        let mut binding = self.area.imp().session.borrow_mut();
        let Some(s) = binding.as_mut() else { return };
        let Some(ref w) = *self.worker.borrow() else {
            return;
        };
        if w.failed() {
            self.hint.set_text("SQLite · ошибка записи / save failed");
            return;
        }
        if !drain && s.events.is_empty() {
            return;
        }
        if s.m.keys == 0
            && s.events.is_empty()
            && !matches!(
                MODES[self.config.mode],
                Mode::Transfer | Mode::Benchmark | Mode::Free
            )
        {
            return;
        }
        let mode = MODES[self.config.mode];
        let mut b = Box::new(db::Batch::take(s, mode, self.started.get(), finish));
        if !finish && mode == Mode::Free && self.config.remember_free {
            b.progress = Some(s.checkpoint())
        }
        if let Some(state) = &mut b.progress {
            state.seed = self.sel.borrow().seed;
            state.reserve = self.reserve.borrow().clone();
            state.last_us = self.micros();
        }
        if mode == Mode::Free || self.config.raw_days == 0 {
            b.events.clear()
        }
        if finish && mode == Mode::Adaptive {
            b.next = Some(self.reserve.borrow().clone())
        }
        if drain {
            if w.drain(b).is_err() {
                eprintln!("SQLite disconnected")
            }
        } else if let Err(err) = w.send(b) {
            use std::sync::mpsc::TrySendError::*;
            let (Full(b) | Disconnected(b)) = err;
            s.events = b.events;
            s.model.dirty.extend(b.skills.into_iter().map(|v| v.0));
            self.hint
                .set_text("SQLite · очередь заполнена / queue full")
        }
    }
    fn schedule(self: &Rc<Self>) {
        if self.pending.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(p) = weak.upgrade() {
                p.pending.set(false);
                p.refresh();
                let mut sel = p.sel.borrow_mut();
                let binding = p.area.imp().session.borrow();
                let s = binding.as_ref().unwrap();
                let completed = p.completed_words.take();
                if completed > 0
                    && matches!(
                        sel.mode,
                        Mode::Adaptive
                            | Mode::Speed
                            | Mode::Accuracy
                            | Mode::Review
                            | Mode::Smooth
                            | Mode::Drill
                            | Mode::Retrain
                    )
                {
                    sel.ease = s.m.attempts >= 10 && !s.m.safe();
                    let mut reserve = p.reserve.borrow_mut();
                    let limit = if sel.mode == Mode::Drill {
                        7
                    } else {
                        p.config.words.min(50)
                    };
                    let mut available = limit.saturating_sub(reserve.split_whitespace().count());
                    for _ in 0..completed {
                        if available == 0 {
                            break;
                        }
                        if let Some(word) = sel.pick(&s.model, now()) {
                            available -= 1;
                            if !reserve.is_empty() {
                                reserve.push(' ')
                            }
                            reserve.push_str(word)
                        }
                    }
                }
                let extend = p.config.timed() && !s.expired && s.target.len() - s.m.pos < 80;
                drop(binding);
                drop(sel);
                if extend {
                    let rest = p.reserve.take();
                    if !rest.is_empty() {
                        p.area.extend(&lesson::punctuate(&p.config, rest))
                    }
                }
                if !p.saving.replace(true) {
                    let weak = Rc::downgrade(&p);
                    glib::timeout_add_local_once(Duration::from_millis(200), move || {
                        if let Some(p) = weak.upgrade() {
                            p.saving.set(false);
                            p.flush(false, false)
                        }
                    });
                }
            }
        });
    }
    fn next(&self) -> Result<()> {
        self.flush(true, true);
        let old = self
            .area
            .imp()
            .session
            .borrow_mut()
            .as_mut()
            .map(|s| std::mem::take(&mut s.model))
            .unwrap();
        let c = &self.config;
        if MODES[c.mode] == Mode::Learn {
            *self.sel.borrow_mut() = lesson::selector(c, &old)
        }
        let next = lesson::create(
            c,
            old,
            &mut self.sel.borrow_mut(),
            &self.reserve.take(),
            &self.free,
        )?;
        self.completed_words.set(0);
        self.area.set(next);
        self.started.set(now());
        self.refresh();
        self.area.grab_focus();
        Ok(())
    }
    fn key(self: &Rc<Self>, k: gdk::Key, physical: u32, mods: gdk::ModifierType, up: bool) {
        let begin = Instant::now();
        let ch = if k == gdk::Key::BackSpace {
            Some('\x08')
        } else {
            k.to_unicode().filter(|c| !c.is_control())
        };
        let mut binding = self.area.imp().session.borrow_mut();
        let Some(s) = binding.as_mut() else { return };
        if ch.is_none()
            && !matches!(
                k,
                gdk::Key::Shift_L | gdk::Key::Shift_R | gdk::Key::Caps_Lock
            )
            && !up
        {
            return;
        }
        if !up && (s.expired || s.complete() && k != gdk::Key::BackSpace) {
            return;
        }
        if !up
            && let Some(x) = ch
            && MODES[self.config.mode] != Mode::Free
            && layout_mismatch(x, s.ru)
        {
            self.hint.set_text(if s.ru {
                "Переключите раскладку · ЙЦУКЕН"
            } else {
                "Switch layout · QWERTY"
            });
            s.blur();
            return;
        }
        use glib::translate::IntoGlib;
        let us = self.offset + begin.duration_since(self.origin).as_micros() as u64;
        if !up
            && self.config.timed()
            && s.elapsed_at(us) >= u64::from(self.config.seconds) * 1000000
        {
            return;
        }
        let attempts = s.m.attempts;
        let changed = s.input(
            Key {
                us,
                physical,
                logical: k.into_glib(),
                mods: mods.bits(),
                ch,
                up,
            },
            self.epoch + (us - self.offset) as i64 / 1_000_000,
        );
        if s.m.attempts > attempts && (s.complete() || s.target[s.m.pos - 1].is_whitespace()) {
            self.completed_words.set(self.completed_words.get() + 1)
        }
        if changed && self.config.timed() && !self.clock.replace(true) {
            let weak = Rc::downgrade(self);
            glib::timeout_add_local(Duration::from_millis(100), move || {
                let Some(p) = weak.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                let mut binding = p.area.imp().session.borrow_mut();
                let s = binding.as_mut().unwrap();
                if s.complete() || s.m.attempts == 0 {
                    p.clock.set(false);
                    return glib::ControlFlow::Break;
                }
                let limit = u64::from(p.config.seconds) * 1000000;
                let elapsed = s.elapsed_at(p.micros()).min(limit);
                let update = elapsed / 1000000 != s.m.elapsed / 1000000 || elapsed == limit;
                s.m.elapsed = elapsed;
                s.expired = elapsed == limit;
                if update {
                    drop(binding);
                    p.refresh();
                    if elapsed == limit {
                        p.area.queue_draw();
                    }
                }
                glib::ControlFlow::Continue
            });
        }
        if changed {
            self.area.queue_draw()
        }
        if changed || s.events.len() >= 96 {
            self.schedule()
        }
        if self.bench {
            self.samples
                .borrow_mut()
                .push(begin.elapsed().as_secs_f64() * 1e6)
        }
    }
}
fn run(
    c: &Config,
    free: &str,
    start: Instant,
    bench: bool,
    size: &mut (i32, i32, bool, bool),
) -> Result<Option<(Config, String)>> {
    let path = dir("DATA").join("vektortype.db");
    let conn = db::open(&path, c.full_sync)?;
    let m = db::load(&conn, c.profile())?;
    let mut sel = lesson::selector(c, &m);
    let saved = db::resume(&conn, c.profile(), MODES[c.mode])?;
    let mut resume_id = None;
    let mut started = now();
    let mut offset = 0;
    let mut remaining = String::new();
    let mut custom = free.to_owned();
    let resumed = saved.is_some();
    let s = if let Some(mut item) = saved {
        resume_id = Some(item.id);
        started = item.started;
        offset = item.state.last_us;
        remaining = std::mem::take(&mut item.state.reserve);
        sel.seed = item.state.seed;
        if c.mode == 12 {
            custom = item.state.target.clone();
        }
        vektortype_core::typing::Session::restore(
            item.state,
            c.ru,
            m,
            !matches!(MODES[c.mode], Mode::Benchmark | Mode::Free),
        )
    } else {
        let reserve = if c.mode == 0 && c.vocabulary == 12000 {
            db::cached(&conn, c.profile())?.unwrap_or_default()
        } else {
            String::new()
        };
        lesson::create(c, m, &mut sel, &reserve, free)?
    };
    let win = gtk::Window::builder()
        .title("VektorType")
        .default_width(size.0)
        .default_height(size.1)
        .maximized(size.2)
        .fullscreened(size.3)
        .build();
    let area: TypingArea = glib::Object::new();
    area.set_focusable(true);
    let focus = gtk::GestureClick::new();
    let weak_area = area.downgrade();
    focus.connect_pressed(move |_, _, _, _| {
        if let Some(w) = weak_area.upgrade() {
            w.grab_focus();
        }
    });
    area.add_controller(focus);
    area.set_vexpand(true);
    area.set_size_request(500, 130);
    area.set_overflow(gtk::Overflow::Hidden);
    area.set(s);
    let provider = theme(c, &area);
    let root = Panel::new(Vertical, 0);
    win.set_child(Some(&root));
    let main = glib::MainLoop::new(None, false);
    let restart = Rc::new(RefCell::new(None));
    let change: toolbar::Change = {
        let main = main.clone();
        let restart = restart.clone();
        let text = custom.clone();
        Rc::new(move |n| {
            restart.replace(Some((n, text.clone())));
            main.quit()
        })
    };
    let stat = toolbar::icon(
        "view-statistics-symbolic",
        c.t("Статистика · F3", "Statistics · F3"),
    );
    let pref = toolbar::icon(
        "preferences-system-symbolic",
        c.t("Настройки · F2", "Settings · F2"),
    );
    let colors = toolbar::icon("weather-clear-symbolic", c.t("Цвета · F4", "Colors · F4"));
    let config = Rc::new(c.clone());
    let (head, zen) = toolbar::header(&config, &stat, &pref, &colors, &change);
    root.append(&head);
    let body = Panel::new(Vertical, 12);
    body.set_margin_start(45);
    body.set_margin_end(45);
    body.set_margin_top(68);
    body.set_margin_bottom(28);
    root.append(&body);
    let choose = button("");
    let skip = toolbar::icon(
        "view-refresh-symbolic",
        c.t("Следующий блок · Enter", "Next block · Enter"),
    );
    let deck = toolbar::deck(&config, &win, &change, &choose, &skip);
    body.append(&deck);
    let strip = Panel::new(Horizontal, 12);
    strip.set_halign(gtk::Align::Center);
    strip.set_margin_top(8);
    let meters = Panel::new(Horizontal, 10);
    let numbers = std::array::from_fn(|i| {
        let l = label("—", "number");
        l.set_width_chars([4, 6, 5][i]);
        l.set_xalign(1.);
        meters.append(&l);
        meters.append(&label(
            [
                "WPM",
                if c.mode == 4 {
                    c.t("ритм", "rhythm")
                } else {
                    c.t("точность", "accuracy")
                },
                c.t("время", "time"),
            ][i],
            "dim",
        ));
        l
    });
    strip.append(&meters);
    meters.set_visible(c.metrics && c.mode != 11);
    body.append(&strip);
    body.append(&area);
    let bar = gtk::ProgressBar::new();
    body.append(&bar);
    let info = Panel::new(Horizontal, 8);
    let hint = label("", "tag");
    hint.set_xalign(0.);
    hint.set_hexpand(true);
    let count = label("", "dim");
    info.append(&hint);
    info.append(&count);
    body.append(&info);
    let mut chrome: Vec<gtk::Widget> = vec![
        head.upcast(),
        deck.upcast(),
        strip.upcast(),
        bar.clone().upcast(),
        info.upcast(),
    ];
    let keyboard = ((c.keyboard || MODES[c.mode] == Mode::Learn)
        && MODES[c.mode] != Mode::Benchmark)
        .then(|| {
            let keyboard = Keyboard::new(c.ru, None);
            keyboard.view.set_margin_top(10);
            body.append(&keyboard.view);
            chrome.push(keyboard.view.clone().upcast());
            keyboard
        });
    let p = Rc::new(Practice {
        area,
        config,
        worker: RefCell::new(Some(db::Worker::continuing(conn, c.raw_days, resume_id))),
        started: Cell::new(started),
        offset,
        epoch: now(),
        saving: Cell::new(false),
        clock: Cell::new(false),
        origin: Instant::now(),
        reserve: RefCell::new(remaining),
        pending: Cell::new(false),
        completed_words: Cell::new(0),
        sel: RefCell::new(sel),
        free: custom,
        numbers,
        hint,
        keyboard,
        showing_metrics: Cell::new(None),
        bar,
        count,
        lit: Cell::new(None),
        zen: Cell::new(false),
        chrome: chrome.iter().map(|w| w.downgrade()).collect(),
        bench,
        samples: RefCell::new(Vec::new()),
    });
    let appearance = Rc::new(RefCell::new(c.clone()));
    p.refresh();
    if resumed {
        p.hint
            .set_text(c.t("Продолжайте с курсора", "Resume at the caret"))
    }
    {
        let p = p.clone();
        zen.connect_clicked(move |_| p.toggle_zen());
    }
    {
        let p = p.clone();
        let provider = provider.clone();
        let parent = win.downgrade();
        let appearance = appearance.clone();
        colors.connect_clicked(move |_| {
            let active = appearance.clone();
            let current = active.borrow().clone();
            palette::editor(
                &parent.upgrade().unwrap(),
                &p.area,
                &provider,
                &current,
                move |n| {
                    active.replace(n);
                },
            );
        });
    }
    for b in [&pref, &choose] {
        let parent = win.downgrade();
        let p = p.clone();
        let main = main.clone();
        let restart = restart.clone();
        let color_btn = colors.downgrade();
        b.connect_clicked(move |_| {
            let main = main.clone();
            let restart = restart.clone();
            settings(
                &parent.upgrade().unwrap(),
                &p.config,
                &p.free,
                color_btn.clone(),
                move |c, t| {
                    restart.replace(Some((c, t)));
                    main.quit()
                },
            )
        });
    }
    {
        let parent = win.downgrade();
        let p = p.clone();
        stat.connect_clicked(move |button| {
            if !button.is_sensitive() {
                return;
            }
            button.set_sensitive(false);
            let button = button.downgrade();
            let practice = Rc::downgrade(&p);
            let parent = parent.clone();
            let profile = p.config.profile();
            let path = path.clone();
            glib::spawn_future_local(async move {
                // A competing WAL writer can delay open. No GTK object crosses threads.
                let result = gtk::gio::spawn_blocking(move || {
                    db::open(&path, false).and_then(|db| db::stats(&db, profile))
                })
                .await;
                let (Some(button), Some(parent), Some(p)) =
                    (button.upgrade(), parent.upgrade(), practice.upgrade())
                else {
                    return;
                };
                button.set_sensitive(true);
                match result {
                    Ok(Ok(data)) => stats(
                        &parent,
                        &p.config,
                        &p.area.imp().session.borrow().as_ref().unwrap().model,
                        data,
                    ),
                    Ok(Err(e)) => p.hint.set_text(&e.to_string()),
                    Err(_) => p
                        .hint
                        .set_text(p.config.t("Ошибка статистики", "Statistics failed")),
                }
            });
        });
    }
    {
        let p = p.clone();
        let main = main.clone();
        skip.connect_clicked(move |_| {
            if let Err(e) = p.next() {
                eprintln!("{e}");
                main.quit()
            }
        });
    }
    let keys = gtk::EventControllerKey::new();
    {
        let p = p.clone();
        let parent = win.downgrade();
        let main = main.clone();
        keys.connect_key_pressed(move |_, k, id, mods| {
            use glib::Propagation::*;
            let win = parent.upgrade().unwrap();
            match k {
                gdk::Key::F2 => pref.emit_clicked(),
                gdk::Key::F3 => stat.emit_clicked(),
                gdk::Key::F4 if !mods.contains(gdk::ModifierType::ALT_MASK) => {
                    colors.emit_clicked()
                }
                gdk::Key::F9 => p.toggle_zen(),
                gdk::Key::F11 => {
                    if win.is_fullscreen() {
                        win.unfullscreen()
                    } else {
                        win.fullscreen()
                    }
                }
                gdk::Key::F5 => skip.emit_clicked(),
                gdk::Key::Escape => {
                    p.area.grab_focus();
                }
                gdk::Key::F4 if mods.contains(gdk::ModifierType::ALT_MASK) => main.quit(),
                gdk::Key::Tab | gdk::Key::ISO_Left_Tab => return Proceed,
                _ if !p.area.has_focus()
                    || mods.intersects(
                        gdk::ModifierType::CONTROL_MASK
                            | gdk::ModifierType::ALT_MASK
                            | gdk::ModifierType::SUPER_MASK,
                    ) =>
                {
                    return Proceed;
                }
                gdk::Key::Return | gdk::Key::KP_Enter => skip.emit_clicked(),
                _ => p.key(k, id, mods, false),
            }
            Stop
        });
    }
    {
        let p = p.clone();
        keys.connect_key_released(move |_, k, id, m| p.key(k, id, m, true));
    }
    win.add_controller(keys);
    {
        let p = p.clone();
        win.connect_is_active_notify(move |w| {
            if !w.is_active() {
                p.area.imp().session.borrow_mut().as_mut().unwrap().blur()
            }
        });
    }
    {
        let main = main.clone();
        win.connect_close_request(move |_| {
            main.quit();
            glib::Propagation::Stop
        });
    }
    let created = start.elapsed();
    win.present();
    p.area.grab_focus();
    let ready = start.elapsed();
    if bench {
        benchmark::schedule(main.clone(), p.clone(), start, created, ready);
    }
    main.run();
    if bench && p.samples.borrow().is_empty() {
        return Err("Benchmark window not rendered".into());
    }
    let switched = restart.borrow().as_ref().is_some_and(|(new, text)| {
        !c.same_lesson(new) || (c.mode == 12 && (*text != p.free || !new.remember_free))
    });
    let complete = p.area.imp().session.borrow().as_ref().unwrap().complete();
    if switched {
        p.reserve.borrow_mut().clear()
    }
    p.flush(
        switched || complete || (c.mode == 12 && !c.remember_free),
        true,
    );
    let saved = p.worker.take().unwrap().close();
    size.2 = win.is_maximized();
    size.3 = win.is_fullscreen();
    if !size.2 && !size.3 {
        size.0 = win.width();
        size.1 = win.height();
    }
    win.destroy();
    gtk::style_context_remove_provider_for_display(&gdk::Display::default().unwrap(), &provider);
    saved?;
    let mut next = restart.take();
    if let Some((n, _)) = &mut next {
        let color = appearance.borrow();
        n.colors = color.colors.clone();
        n.theme = color.theme;
        n.good = color.good.clone();
        n.bad = color.bad.clone();
    }
    Ok(next)
}
fn main() -> Result<()> {
    let start = Instant::now();
    let args: Vec<_> = env::args().collect();
    let bench = args.get(1).is_some_and(|s| s == "--benchmark");
    let _isolation = if bench {
        Some(config::isolate()?)
    } else {
        None
    };
    let mut c = Config::load()?;
    if let Some(cmd) = args.get(1)
        && !bench
    {
        let db = db::open(&dir("DATA").join("vektortype.db"), c.full_sync)?;
        match cmd.as_str() {
            "--export" => db::export(&db, &mut std::io::stdout())?,
            "--backup" => db::backup(
                &db,
                Path::new(args.get(2).ok_or("provide backup filename")?),
            )?,
            _ => return Err("usage: vektortype [--export | --backup FILE]".into()),
        }
        return Ok(());
    }
    gtk::init().map_err(|_| "Нет графической сессии. Check DISPLAY or WAYLAND_DISPLAY.")?;
    let mut free = String::new();
    if matches!(MODES[c.mode], Mode::Benchmark | Mode::Transfer | Mode::Free) {
        let db = db::open(&dir("DATA").join("vektortype.db"), c.full_sync)?;
        if db::resume(&db, c.profile(), MODES[c.mode])?.is_none() {
            c.mode = 0
        }
    }
    let mut size = (1125, 790, false, false);
    while let Some((n, t)) = run(&c, &free, start, bench, &mut size)? {
        let mut saved = n.clone();
        if n.mode == 12 && !n.remember_free {
            saved.mode = 0
        }
        saved.save()?;
        c = n;
        free = t
    }
    Ok(())
}
