mod benchmark;
mod controls;
mod history;
mod options;
mod palette;
mod reset;
mod toolbar;
use palette::theme;
mod area;
mod config;
mod lesson;
mod ui;
use area::TypingArea;
use config::{Config, dir};
use gtk::{Box as Panel, Orientation::*, gdk, glib, prelude::*, subclass::prelude::*};
use notype_core::{adaptive::Selector, typing::Key, *};
use notype_storage as db;
use std::{
    cell::{Cell, RefCell},
    env,
    path::Path,
    rc::Rc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use ui::*;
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
    sel: RefCell<Option<Selector>>,
    config: RefCell<Config>,
    rules: Cell<config::Rules>,
    win: glib::WeakRef<gtk::Window>,
    controls: Panel,
    keys: RefCell<Vec<gtk::Button>>,
    keyboard_slot: Panel,
    summary: gtk::Button,
    provider: gtk::CssProvider,
    preparing: Cell<bool>,
    generation: Cell<u64>,
    revision: Cell<u64>,
    config_writing: Cell<bool>,
    save_version: std::sync::Arc<std::sync::Mutex<u64>>,
    labels: [gtk::Label; 3],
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
    free: RefCell<String>,
    numbers: [gtk::Label; 3],
    hint: gtk::Label,
    keyboard: RefCell<Option<Keyboard>>,
    showing_metrics: Cell<Option<bool>>,
    bar: gtk::ProgressBar,
    lit: Cell<Option<char>>,
    zen: Cell<bool>,
    zen_hint: gtk::Revealer,
    keyboard_reveal: gtk::Revealer,
    reset_pending: Cell<bool>,
    chrome: Vec<glib::WeakRef<gtk::Widget>>,
    count: gtk::Label,
    bench: bool,
    samples: RefCell<Vec<f64>>,
}
impl Practice {
    fn toggle_zen(&self) {
        self.zen.set(!self.zen.get());
        self.zen_hint.set_reveal_child(self.zen.get());
        if !self.zen.get() {
            fade(&self.controls);
        }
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
        let c = &*self.config.borrow();
        let mode = MODES[self.rules.get().mode];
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
        if let Some(keyboard) = &*self.keyboard.borrow() {
            let next = s.target.get(m.pos).copied();
            keyboard.light(self.lit.replace(next), next);
        }
        let fraction = if self.timed() {
            (m.elapsed as f64 / 1e6 / self.rules.get().seconds as f64).min(1.)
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
        let msg = if c.rules() != self.rules.get() {
            c.t(
                "Новые параметры со следующего забега",
                "New settings apply next run",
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
                    modes(c)[self.rules.get().mode]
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
        let values = if m.attempts == 0 {
            ["—".into(), "—".into(), "0:00".into()]
        } else {
            let sec = if self.timed() {
                u64::from(self.rules.get().seconds).saturating_sub(m.elapsed / 1000000)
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
    fn timed(&self) -> bool {
        let r = self.rules.get();
        r.mode == 0 && r.seconds > 0
    }
    fn active_config(&self) -> Config {
        let mut c = self.config.borrow().clone();
        c.set_rules(self.rules.get());
        c
    }
    fn complete(&self) -> bool {
        let binding = self.area.imp().session.borrow();
        let s = binding.as_ref().unwrap();
        s.expired || (!self.timed() && s.complete())
    }
    fn batch(&self, finish: bool, force: bool) -> Option<Box<db::Batch>> {
        let mut binding = self.area.imp().session.borrow_mut();
        let s = binding.as_mut()?;
        let r = self.rules.get();
        let mode = MODES[r.mode];
        let c = self.config.borrow();
        if !force && s.events.is_empty() {
            return None;
        }
        if s.m.keys == 0
            && s.events.is_empty()
            && !matches!(mode, Mode::Transfer | Mode::Benchmark | Mode::Free)
        {
            return None;
        }
        let mut b = Box::new(db::Batch::take(s, mode, self.started.get(), finish));
        if let Some(details) = &mut b.details {
            details.parameters = db::Parameters {
                words: r.words,
                seconds: if self.timed() { r.seconds } else { 0 },
                vocabulary: r.vocabulary,
                punctuation: if mode == Mode::Full {
                    r.full.punctuation
                } else {
                    r.mode == 0 && r.punctuation
                },
                full: (mode == Mode::Full).then_some(r.full),
                visible: c.display.half.then_some(c.display.visible as usize),
                pixels: c.display.pixels,
            };
            if mode == Mode::Free && c.remember_free {
                details.target = Some(s.target.iter().collect());
            }
        }
        if !finish && mode == Mode::Free && c.remember_free {
            b.progress = Some(s.checkpoint());
        }
        if let Some(state) = &mut b.progress {
            state.seed = self.sel.borrow().as_ref()?.seed;
            state.reserve = self.reserve.borrow().clone();
            state.last_us = self.micros();
        }
        if mode == Mode::Free || c.raw_days == 0 {
            b.events.clear();
        }
        if finish && mode == Mode::Adaptive && r.vocabulary == 12000 && r == c.rules() {
            b.next = Some(self.reserve.borrow().clone());
        }
        Some(b)
    }
    fn flush(&self, closing: bool) {
        let Some(ref w) = *self.worker.borrow() else {
            return;
        };
        let finish = closing
            && (self.complete()
                || self.rules.get().mode == 12 && !self.config.borrow().remember_free);
        let Some(b) = self.batch(finish, closing) else {
            return;
        };
        if closing {
            if w.drain(b).is_err() {
                eprintln!("SQLite disconnected");
            }
        } else if let Err(e) = w.send(b) {
            use std::sync::mpsc::TrySendError::*;
            let (Full(b) | Disconnected(b)) = e;
            let mut binding = self.area.imp().session.borrow_mut();
            let s = binding.as_mut().unwrap();
            s.events = b.events;
            s.model.requeue(b.skills);
            self.hint.set_text("SQLite · save failed");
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
                if p.preparing.get() {
                    return;
                }
                let mut selection = p.sel.borrow_mut();
                let Some(sel) = selection.as_mut() else {
                    return;
                };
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
                        p.rules.get().words.min(50)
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
                let extend = p.timed() && !s.expired && s.target.len() - s.m.pos < 80;
                drop(binding);
                drop(selection);
                if extend {
                    let rest = p.reserve.take();
                    if !rest.is_empty() {
                        p.area.extend(&lesson::punctuate(&p.active_config(), rest))
                    }
                }
                if p.complete() && !p.bench {
                    p.next();
                    return;
                }
                p.refresh();
                if !p.saving.replace(true) {
                    let weak = Rc::downgrade(&p);
                    glib::timeout_add_local_once(Duration::from_millis(200), move || {
                        if let Some(p) = weak.upgrade() {
                            p.saving.set(false);
                            if !p.preparing.get() {
                                p.flush(false)
                            }
                        }
                    });
                }
            }
        });
    }
    fn next(self: &Rc<Self>) {
        self.prepare(false);
    }
    fn prepare(self: &Rc<Self>, reset: bool) {
        if self.preparing.replace(true) {
            if reset {
                self.reset_pending.set(true);
            }
            return;
        }
        self.generation.set(self.generation.get() + 1);
        self.clock.set(false);
        self.controls.set_sensitive(false);
        let old = self.active_config();
        let mut c = self.config.borrow().clone();
        let done = !reset && self.complete();
        let batch = if reset {
            self.summary.set_visible(false);
            None
        } else {
            self.batch(true, true)
        };
        let sender = self.worker.borrow().as_ref().unwrap().sender();
        let mut sel = self.sel.take().unwrap();
        let model = {
            let mut binding = self.area.imp().session.borrow_mut();
            let s = binding.as_mut().unwrap();
            if done {
                let m = s.m;
                self.summary.set_label(&format!(
                    "{:.1} WPM   {:.0} CPM   {} {:.1}%   {} {}   {:.1} s    ↵ Enter",
                    m.net(),
                    m.cpm(),
                    c.t("точность", "accuracy"),
                    100. * m.accuracy(),
                    m.pos - m.correct as usize,
                    c.t("ошибок", "errors"),
                    m.elapsed as f64 / 1e6
                ));
                if let Some(meters) = self.numbers[0].parent() {
                    meters.set_opacity(0.);
                }
                self.showing_metrics.set(None);
                self.summary.set_sensitive(false);
                self.summary.set_visible(true);
                fade(&self.summary);
            }
            std::mem::take(&mut s.model)
        };
        let free = self.free.borrow().clone();
        let reserve = self.reserve.take();
        self.completed_words.set(0);
        let weak = Rc::downgrade(self);
        let task = gtk::gio::spawn_blocking(move || -> std::result::Result<_, String> {
            let mut receipt = None;
            if let Some(mut batch) = batch {
                let (tx, rx) = std::sync::mpsc::channel();
                batch.committed = Some(tx);
                sender.send(batch).map_err(|_| "SQLite disconnected")?;
                receipt = Some(rx);
            }
            let mut model = model;
            if reset {
                sender.reset().map_err(|e| e.to_string())?;
                model = Default::default();
            } else if old.profile() != c.profile() {
                let db = db::open(&dir("DATA").join("notype.db"), c.full_sync)
                    .map_err(|e| e.to_string())?;
                model = db::load(&db, c.profile()).map_err(|e| e.to_string())?;
            }
            let changed = reset || old.rules() != c.rules();
            if changed || MODES[c.mode] == Mode::Learn {
                sel = lesson::selector(&c, &model);
            }
            let requested = c.mode;
            let next = lesson::create(
                &mut c,
                model,
                &mut sel,
                if changed { "" } else { &reserve },
                &free,
                |profile, name| Ok(sender.reserve(profile, name)?),
            )
            .map_err(|e| e.to_string())?;
            if let Some(rx) = receipt {
                rx.recv().map_err(|_| "SQLite save failed")?;
            }
            Ok((next, sel, c.rules(), requested != c.mode))
        });
        glib::spawn_future_local(async move {
            let result = task.await;
            let Some(p) = weak.upgrade() else {
                return;
            };
            match result {
                Ok(Ok((session, sel, rules, exhausted))) => {
                    let changed = p.rules.replace(rules) != rules;
                    p.sel.replace(Some(sel));
                    p.area.set(session);
                    if changed || reset {
                        fade(&p.area);
                    }
                    p.started.set(now());
                    p.preparing.set(false);
                    p.summary.set_sensitive(true);
                    if p.reset_pending.take() {
                        p.prepare(true);
                        return;
                    }
                    p.controls.set_sensitive(true);
                    if exhausted {
                        p.config.borrow_mut().mode = rules.mode;
                    }
                    if changed || exhausted {
                        p.rebuild();
                        p.persist();
                    }
                    p.refresh();
                    if reset {
                        p.hint.set_text("Statistics reset");
                    }
                    if exhausted {
                        p.hint.set_text(lesson::EXHAUSTED);
                    }
                    p.area.grab_focus();
                }
                failure => {
                    let message = match failure {
                        Ok(Err(e)) => e,
                        _ => "NoType · worker failed".into(),
                    };
                    p.hint.set_text(&message);
                    p.hint.set_visible(true);
                    eprintln!("{message}");
                    p.summary.set_label(&message);
                    p.summary.set_sensitive(false);
                    p.summary.set_visible(true);
                }
            }
        });
    }
    fn key(self: &Rc<Self>, k: gdk::Key, physical: u32, mods: gdk::ModifierType, up: bool) {
        if self.preparing.get() || self.summary.is_visible() {
            return;
        }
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
        if !up && (s.expired || s.complete() && !self.timed()) {
            return;
        }
        if !up
            && let Some(x) = ch
            && MODES[self.rules.get().mode] != Mode::Free
            && layout_mismatch(x, s.ru)
        {
            self.hint.set_text(if s.ru {
                "Switch to the Russian layout"
            } else {
                "Switch layout · QWERTY"
            });
            s.blur();
            return;
        }
        use glib::translate::IntoGlib;
        let us = self.offset + begin.duration_since(self.origin).as_micros() as u64;
        if !up && self.timed() && s.elapsed_at(us) >= u64::from(self.rules.get().seconds) * 1000000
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
        if attempts == 0 && s.m.attempts > 0 {
            self.started.set(now());
        }
        if s.m.attempts > attempts && (s.complete() || s.target[s.m.pos - 1].is_whitespace()) {
            self.completed_words.set(self.completed_words.get() + 1)
        }
        if changed && self.timed() && !self.clock.replace(true) {
            let weak = Rc::downgrade(self);
            let generation = self.generation.get();
            glib::timeout_add_local(Duration::from_millis(100), move || {
                let Some(p) = weak.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                if p.generation.get() != generation || p.preparing.get() {
                    return glib::ControlFlow::Break;
                }
                let mut binding = p.area.imp().session.borrow_mut();
                let s = binding.as_mut().unwrap();
                if s.expired || s.m.attempts == 0 {
                    p.clock.set(false);
                    return glib::ControlFlow::Break;
                }
                let limit = u64::from(p.rules.get().seconds) * 1000000;
                let elapsed = s.elapsed_at(p.micros()).min(limit);
                let update = elapsed / 1000000 != s.m.elapsed / 1000000 || elapsed == limit;
                s.m.elapsed = elapsed;
                s.expired = elapsed == limit;
                if update {
                    drop(binding);
                    if elapsed == limit {
                        p.next();
                        return glib::ControlFlow::Break;
                    }
                    p.refresh();
                }
                glib::ControlFlow::Continue
            });
        }
        if changed {
            self.area.imp().hidden.set(false);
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
// A pending rule change must not displace the exercise already in progress.
// Keep the decoded checkpoint so startup needs only one successful read.
fn startup_rules(
    c: &mut Config,
    mut read: impl FnMut(&Config) -> Result<Option<db::Resume>>,
) -> Result<(Config, Option<db::Resume>)> {
    let unfinished = c.unfinished.take();
    let mut desired = c.clone();
    if let Some(rules) = unfinished {
        c.set_rules(rules);
    }
    let mut saved = read(c)?;
    if saved.is_none() && c.rules() != desired.rules() {
        let profile = (c.profile(), c.mode);
        c.set_rules(desired.rules());
        if profile != (c.profile(), c.mode) {
            saved = read(c)?;
        }
    }
    if MODES[c.mode] == Mode::Free && saved.is_none() {
        c.mode = Mode::Adaptive as usize;
        saved = read(c)?;
    }
    if MODES[desired.mode] == Mode::Free && MODES[c.mode] != Mode::Free {
        desired.mode = Mode::Adaptive as usize;
    }
    Ok((desired, saved))
}

#[test]
fn pending_settings_reuse_checkpoint_and_fallback() {
    let mut c = Config {
        mode: Mode::Free as usize,
        ..Config::default()
    };
    let mut pending = c.rules();
    pending.mode = Mode::Learn as usize;
    c.unfinished = Some(pending);
    let mut calls = 0;
    let (desired, saved) = startup_rules(&mut c, |_| {
        calls += 1;
        Ok(Some(db::Resume {
            id: 7,
            started: 1,
            state: typing::Session::new("тест", true, Default::default()).checkpoint(),
        }))
    })
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(saved.unwrap().id, 7);
    assert_eq!(c.rules(), pending);
    assert_eq!(desired.mode, Mode::Adaptive as usize);
    c.mode = Mode::Free as usize;
    c.unfinished = Some(pending);
    let mut tried = Vec::new();
    let (desired, saved) = startup_rules(&mut c, |cfg| {
        tried.push(MODES[cfg.mode]);
        Ok(None)
    })
    .unwrap();
    assert!(saved.is_none());
    assert_eq!(tried, [Mode::Learn, Mode::Free, Mode::Adaptive]);
    assert_eq!(desired.mode, c.mode);
}

fn run(mut config: Config, start: Instant, bench: bool) -> Result<()> {
    let c = &mut config;
    let path = dir("DATA").join("notype.db");
    let mut conn = db::open(&path, c.full_sync)?;
    let (mut desired, saved) = startup_rules(c, |active| {
        Ok(db::resume(&conn, active.profile(), MODES[active.mode])?)
    })?;
    let requested = c.mode;
    let m = db::load(&conn, c.profile())?;
    let mut sel = lesson::selector(c, &m);
    let mut resume_id = None;
    let mut started = now();
    let mut offset = 0;
    let mut remaining = String::new();
    let mut custom = String::new();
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
        notype_core::typing::Session::restore(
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
        lesson::create(c, m, &mut sel, &reserve, &custom, |profile, name| {
            Ok(db::reserve(&mut conn, profile, name)?)
        })?
    };
    let exhausted = requested != c.mode;
    if exhausted {
        desired.mode = c.mode;
        desired.save()?;
    }
    let win = gtk::Window::builder()
        .title("NoType")
        .default_width(1125)
        .default_height(790)
        .icon_name("io.github.Russian1am.NoType")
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
    area.set_size_request(320, 68);
    area.set_overflow(gtk::Overflow::Hidden);
    area.set(s);
    let provider = theme(c, &area);
    let body = Panel::new(Vertical, 8);
    body.set_margin_start(24);
    body.set_margin_end(24);
    body.set_margin_bottom(16);
    let surface = gtk::Overlay::new();
    surface.set_child(Some(&body));
    win.set_child(Some(&surface));
    let tips = Panel::new(Horizontal, 18);
    tips.set_valign(gtk::Align::Start);
    tips.set_halign(gtk::Align::Center);
    tips.set_margin_top(4);
    tips.set_can_target(false);
    let zen_hint = revealer();
    let fullscreen_hint = revealer();
    zen_hint.set_child(Some(&label("Press F9 to exit Zen mode", "tip")));
    fullscreen_hint.set_child(Some(&label("Press F11 to exit fullscreen", "tip")));
    tips.append(&zen_hint);
    tips.append(&fullscreen_hint);
    surface.add_overlay(&tips);
    win.connect_fullscreened_notify(move |w| fullscreen_hint.set_reveal_child(w.is_fullscreen()));
    body.set_margin_top(24);
    let controls = Panel::new(Vertical, 10);
    controls.set_halign(gtk::Align::Center);
    let top = gtk::ScrolledWindow::builder()
        .child(&controls)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    let weak_controls = body.downgrade();
    top.hadjustment().connect_changed(move |adjustment| {
        if let Some(panel) = weak_controls.upgrade() {
            if adjustment.page_size() < 970. {
                panel.add_css_class("compact");
            } else {
                panel.remove_css_class("compact");
            }
        }
    });
    body.append(&top);
    let meters = Panel::new(Horizontal, 10);
    meters.set_halign(gtk::Align::Center);
    let labels = [label("WPM", "dim"), label("", "dim"), label("", "dim")];
    let numbers = std::array::from_fn(|i| {
        let l = label("—", "number");
        l.set_width_chars([4, 6, 5][i]);
        l.set_xalign(1.);
        meters.append(&l);
        meters.append(&labels[i]);
        l
    });
    let strip = Panel::new(Vertical, 0);
    strip.set_height_request(52);
    meters.set_valign(gtk::Align::Center);
    meters.set_vexpand(true);
    strip.append(&meters);
    let status = gtk::Overlay::new();
    status.set_vexpand(false);
    status.set_child(Some(&strip));
    body.append(&status);
    let summary = button("");
    summary.add_css_class("results");
    summary.set_halign(gtk::Align::Center);
    summary.set_visible(false);
    if let Some(text) = summary.child().and_downcast::<gtk::Label>() {
        text.set_wrap(true);
        text.set_justify(gtk::Justification::Center);
    }
    summary.set_valign(gtk::Align::Center);
    status.add_overlay(&summary);
    status.set_measure_overlay(&summary, true);
    body.append(&area);
    let bar = gtk::ProgressBar::new();
    body.append(&bar);
    let info = Panel::new(Horizontal, 8);
    let hint = label("", "tag");
    hint.set_xalign(0.);
    hint.set_hexpand(true);
    hint.set_ellipsize(gtk::pango::EllipsizeMode::End);
    let count = label("", "dim");
    info.append(&hint);
    info.append(&count);
    body.append(&info);
    let keyboard_slot = Panel::new(Vertical, 0);
    let keyboard_reveal = revealer();
    keyboard_reveal.set_child(Some(&keyboard_slot));
    body.append(&keyboard_reveal);
    let chrome: [gtk::Widget; 5] = [
        top.upcast(),
        strip.upcast(),
        bar.clone().upcast(),
        info.upcast(),
        keyboard_reveal.clone().upcast(),
    ];
    let p = Rc::new(Practice {
        win: win.downgrade(),
        controls,
        keys: RefCell::default(),
        keyboard_slot,
        summary,
        provider,
        rules: Cell::new(c.rules()),
        config: RefCell::new(desired),
        preparing: Cell::new(false),
        generation: Cell::new(0),
        revision: Cell::new(0),
        config_writing: Cell::new(false),
        save_version: Default::default(),
        labels,
        area,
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
        sel: RefCell::new(Some(sel)),
        free: RefCell::new(custom),
        numbers,
        hint,
        keyboard: RefCell::default(),
        showing_metrics: Cell::new(None),
        bar,
        count,
        lit: Cell::new(None),
        zen: Cell::new(false),
        zen_hint,
        keyboard_reveal,
        reset_pending: Cell::new(false),
        chrome: chrome.iter().map(|w| w.downgrade()).collect(),
        bench,
        samples: RefCell::new(Vec::new()),
    });
    let weak = Rc::downgrade(&p);
    p.summary.connect_clicked(move |_| {
        if let Some(p) = weak.upgrade() {
            p.advance()
        }
    });
    p.rebuild();
    p.refresh();
    if exhausted {
        p.hint.set_text(lesson::EXHAUSTED);
    }
    if resumed {
        p.hint
            .set_text(c.t("Продолжайте с курсора", "Resume at the caret"));
    }
    let main = glib::MainLoop::new(None, false);
    let keys = gtk::EventControllerKey::new();
    {
        let p = p.clone();
        let parent = win.downgrade();
        keys.connect_key_pressed(move |_, k, id, mods| {
            use glib::Propagation::*;
            let win = parent.upgrade().unwrap();
            match k {
                gdk::Key::F2 | gdk::Key::F3 | gdk::Key::F4 | gdk::Key::F5 | gdk::Key::F6
                    if !mods.contains(gdk::ModifierType::ALT_MASK) =>
                {
                    if !p.preparing.get() {
                        let index = [
                            gdk::Key::F2,
                            gdk::Key::F3,
                            gdk::Key::F4,
                            gdk::Key::F5,
                            gdk::Key::F6,
                        ]
                        .iter()
                        .position(|v| *v == k)
                        .unwrap();
                        let button = p.keys.borrow()[index].clone();
                        button.emit_clicked();
                    }
                }
                gdk::Key::Return | gdk::Key::KP_Enter if p.summary.is_visible() => p.advance(),
                gdk::Key::F9 => p.toggle_zen(),
                gdk::Key::F11 => {
                    if win.is_fullscreen() {
                        win.unfullscreen()
                    } else {
                        win.fullscreen()
                    }
                }

                gdk::Key::Escape => {
                    p.area.grab_focus();
                }
                gdk::Key::F4 if mods.contains(gdk::ModifierType::ALT_MASK) => win.close(),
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
                gdk::Key::Return | gdk::Key::KP_Enter => p.advance(),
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
    let lock_notice = label(
        "Database busy · Saving will resume automatically. Close other database editors.",
        "warning",
    );
    lock_notice.set_visible(false);
    lock_notice.set_valign(gtk::Align::Start);
    lock_notice.set_wrap(true);
    surface.add_overlay(&lock_notice);
    let watch = {
        let weak = Rc::downgrade(&p);
        glib::timeout_add_seconds_local(1, move || {
            let Some(p) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let busy = p
                .worker
                .borrow()
                .as_ref()
                .is_some_and(db::Worker::waiting_for_lock);
            if lock_notice.is_visible() != busy {
                lock_notice.set_visible(busy);
            }
            glib::ControlFlow::Continue
        })
    };
    {
        let main = main.clone();
        let weak = Rc::downgrade(&p);
        win.connect_close_request(move |win| {
            if weak.upgrade().is_some_and(|p| {
                p.worker
                    .borrow()
                    .as_ref()
                    .is_some_and(db::Worker::waiting_for_lock)
            }) {
                let prompt = gtk::MessageDialog::builder()
                    .transient_for(win)
                    .modal(true)
                    .destroy_with_parent(true)
                    .title("Database busy")
                    .text("NoType is still waiting to save")
                    .secondary_text(
                        "Close other database editors. Quitting now may lose unsaved progress.",
                    )
                    .build();
                prompt.add_button("Keep waiting", gtk::ResponseType::Cancel);
                prompt.add_button("Quit anyway", gtk::ResponseType::Accept);
                prompt.set_default_response(gtk::ResponseType::Cancel);
                let main = main.clone();
                prompt.connect_response(move |prompt, response| {
                    prompt.destroy();
                    if response == gtk::ResponseType::Accept {
                        main.quit();
                    }
                });
                prompt.present();
            } else {
                main.quit();
            }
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
    if resumed && p.complete() {
        p.next();
    }
    main.run();
    watch.remove();
    p.worker.borrow_mut().as_mut().unwrap().begin_shutdown();
    if bench && p.samples.borrow().is_empty() {
        return Err("Benchmark window not rendered".into());
    }
    if !p.preparing.get() {
        p.flush(true);
    }
    let saved = p.worker.take().unwrap().close();
    if p.revision.get() > 0 {
        let mut last = p.save_version.lock().unwrap();
        *last = u64::MAX;
        p.disk_config().save()?;
    }
    win.destroy();
    gtk::style_context_remove_provider_for_display(&gdk::Display::default().unwrap(), &p.provider);
    saved?;
    Ok(())
}
fn main() -> Result<()> {
    start_app().map_err(|error| {
        if db::is_locked(error.as_ref()) {
            "NoType could not access the database. Close other database editors and retry. The latest changes may not have been saved.".into()
        } else {
            error
        }
    })
}

fn start_app() -> Result<()> {
    let start = Instant::now();
    let args: Vec<_> = env::args().collect();
    let bench = args.get(1).is_some_and(|s| s == "--benchmark");
    let _isolation = if bench {
        Some(config::isolate()?)
    } else {
        None
    };
    // Exports and backups do not own an active exercise.
    let _training = args
        .get(1)
        .is_none()
        .then(config::lock_training)
        .transpose()?;
    let c = Config::load()?;
    if let Some(cmd) = args.get(1)
        && !bench
    {
        let db = db::open(&dir("DATA").join("notype.db"), c.full_sync)?;
        match cmd.as_str() {
            "--export" => db::export(&db, &mut std::io::stdout())?,
            "--backup" => db::backup(
                &db,
                Path::new(args.get(2).ok_or("provide backup filename")?),
            )?,
            _ => return Err("usage: notype [--export | --backup FILE]".into()),
        }
        return Ok(());
    }
    glib::set_prgname(Some("io.github.Russian1am.NoType"));
    gtk::init().map_err(|_| "Нет графической сессии. Check DISPLAY or WAYLAND_DISPLAY.")?;
    glib::set_application_name("NoType");
    let theme = gtk::IconTheme::for_display(&gdk::Display::default().unwrap());
    theme.add_search_path("assets/icons");
    run(c, start, bench)
}
