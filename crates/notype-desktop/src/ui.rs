use crate::config::Config;
use gtk::{Box as Panel, Orientation::*, gdk, prelude::*};
use notype_core::{code, decode, learner::Model};
pub fn label(text: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.add_css_class(class);
    l
}
pub fn set_changed(label: &gtk::Label, text: &str) {
    if label.text().as_str() != text {
        label.set_text(text);
    }
}
pub fn button(text: &str) -> gtk::Button {
    gtk::Button::with_label(text)
}
pub struct Keyboard {
    pub view: Panel,
    pub ru: bool,
    keys: std::collections::HashMap<u8, gtk::Label>,
}
impl Keyboard {
    pub fn new(ru: bool, heat: Option<&Model>) -> Self {
        let view = Panel::new(Vertical, 6);
        view.set_halign(gtk::Align::Center);
        let mut keys = std::collections::HashMap::with_capacity(34);
        let rows = if ru {
            ["ёйцукенгшщзхъ", "фывапролджэ", "ячсмитьбю"]
        } else {
            ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
        };
        for row in rows {
            let r = Panel::new(Horizontal, 6);
            r.set_halign(gtk::Align::Center);
            for (i, ch) in row.chars().enumerate() {
                let k = label(&ch.to_uppercase().to_string(), "key");
                if let Some(m) = heat {
                    let s = m
                        .skills()
                        .get(&(code(ch) as u32))
                        .copied()
                        .unwrap_or_default();
                    k.add_css_class(if s.n < 5 {
                        "dim"
                    } else if s.risk() > 0.05 {
                        "hot"
                    } else {
                        "cold"
                    });
                    k.set_tooltip_text(Some(&format!(
                        "{} / {} · {:.0} ms · {:.0}%",
                        s.errors,
                        s.n,
                        s.mean,
                        100. * s.confidence()
                    )));
                } else {
                    k.add_css_class(
                        [
                            "f0", "f1", "f2", "f3", "f3", "f3", "f3", "f2", "f1", "f0", "f0", "f0",
                        ][i.saturating_sub(usize::from(row.starts_with('ё')))],
                    )
                }
                r.append(&k);
                keys.insert(code(ch), k);
            }
            view.append(&r)
        }
        if heat.is_none() {
            let space = label("␣", "key");
            space.set_size_request(254, 30);
            space.set_halign(gtk::Align::Center);
            view.append(&space);
            keys.insert(code(' '), space);
        }
        Self { view, ru, keys }
    }
    pub fn light(&self, old: Option<char>, next: Option<char>) {
        let (old, next) = (old.map(code), next.map(code));
        if old == next {
            return;
        }
        if let Some(k) = old.and_then(|id| self.keys.get(&id)) {
            k.remove_css_class("active")
        }
        if let Some(k) = next.and_then(|id| self.keys.get(&id)) {
            k.add_css_class("active")
        }
    }
}
pub fn weak(m: &Model) -> String {
    (1..=3)
        .filter_map(|k| m.weakest(k, 5).map(decode))
        .collect::<Vec<_>>()
        .join("   ·   ")
}
pub fn modal(parent: &gtk::Window, title: &str) -> (gtk::Window, Panel) {
    let win = gtk::Window::builder()
        .title(title)
        .transient_for(parent)
        .modal(true)
        .destroy_with_parent(true)
        .default_width(700)
        .build();
    let v = Panel::new(Vertical, 16);
    for f in [
        Panel::set_margin_top,
        Panel::set_margin_bottom,
        Panel::set_margin_start,
        Panel::set_margin_end,
    ] {
        f(&v, 24)
    }
    let escape = gtk::EventControllerKey::new();
    let weak = win.downgrade();
    escape.connect_key_pressed(move |_, k, _, _| {
        if k == gdk::Key::Escape
            && let Some(dialog) = weak.upgrade()
        {
            dialog.close();
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    win.add_controller(escape);
    win.set_child(Some(&v));
    fade(&v);
    (win, v)
}
pub fn stats(parent: &gtk::Window, c: &Config, m: &Model, data: notype_storage::Stats) {
    let (win, v) = modal(parent, c.t("Статистика", "Statistics"));
    v.append(&label(
        &format!(
            "{}   {:.1} WPM     /     {}   {:.1} WPM",
            c.t("Практика", "Practice"),
            data.practice,
            c.t("Перенос", "Transfer"),
            data.transfer
        ),
        "tag",
    ));
    let row = Panel::new(Horizontal, 24);
    row.set_homogeneous(true);
    for ((blocks, min, chars), name) in data.periods.iter().zip([
        c.t("Сегодня", "Today"),
        c.t("7 дней", "7 days"),
        c.t("30 дней", "30 days"),
    ]) {
        row.append(&label(
            &format!(
                "{name}\n{blocks} {} · {min:.1} {}\n{chars} {}",
                c.t("бл.", "blocks"),
                c.t("мин", "min"),
                c.t("знаков", "chars")
            ),
            "dim",
        ))
    }
    v.append(&row);
    let spark = |values: Vec<f64>| {
        let max = values.iter().copied().fold(1., f64::max);
        values
            .iter()
            .map(|v| ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(7. * v / max) as usize])
            .collect::<String>()
    };
    if let Some(a) = data.history.first() {
        let graph = |i: usize| spark(data.history.iter().rev().map(|x| x[i]).collect());
        v.append(&label(
            &format!(
                "WPM  {:.1}  {}\nCPM  {:.0}  {}\nIKI   0–560+ ms   {}",
                a[0],
                graph(0),
                a[1],
                graph(1),
                spark(data.bins.iter().map(|x| *x as f64).collect())
            ),
            "tag",
        ));
        v.append(&label(&format!("{} {:.1}%   /   {} {:.1}%   /   {} {:.1}%\nGross {:.1}   ·   KSPC {:.2}   ·   Hold {:.0} ms   ·   Rollover {:.0}   ·   {} {:.0}%",c.t("Сразу","First"),a[2]*100.,c.t("Итог","Final"),a[3]*100.,c.t("Ритм","Rhythm"),a[4]*100.,a[5],a[6],a[7]/1000.,a[8],c.t("Усталость","Fatigue"),a[9]*100.),"dim"));
    } else {
        v.append(&label(
            c.t("Завершите первый блок", "Finish your first block"),
            "dim",
        ))
    }
    v.append(&Keyboard::new(c.ru, Some(m)).view);
    v.append(&label(
        &format!("{}   {}", c.t("Для повторения", "Review"), weak(m)),
        "tag",
    ));
    win.present()
}
pub fn modes(c: &Config) -> [&'static str; 14] {
    if c.english {
        [
            "Adaptive words",
            "Microdrill",
            "Accuracy",
            "Speed",
            "Smoothness",
            "Spaced review",
            "Text transfer",
            "Programming",
            "Numbers & symbols",
            "Learn the keys",
            "Retraining",
            "Benchmark",
            "Free practice",
            "Full text",
        ]
    } else {
        [
            "Адаптивные слова",
            "Микродрилл",
            "Точность",
            "Скорость",
            "Ритм",
            "Повторение",
            "Связный текст",
            "Код",
            "Числа и знаки",
            "Изучение клавиш",
            "Переучивание",
            "Контрольный тест",
            "Свой текст",
            "Full text",
        ]
    }
}
pub fn settings(
    parent: &gtk::Window,
    p: &std::rc::Rc<crate::Practice>,
    colors: gtk::glib::WeakRef<gtk::Button>,
) {
    let c = &p.config.borrow().clone();
    let free = p.free.borrow().clone();
    let (win, body) = modal(parent, "Settings");
    win.set_default_width(750);
    let v = Panel::new(Vertical, 12);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&v)
        .min_content_height(300)
        .max_content_height(650)
        .propagate_natural_height(true)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build();
    body.append(&scroll);
    let theme = button(c.t("Цвета и темы  ·  F4", "Colors and themes  ·  F4"));
    let weak = win.downgrade();
    theme.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
        if let Some(b) = colors.upgrade() {
            b.emit_clicked()
        }
    });
    v.append(&theme);
    let mode = gtk::DropDown::from_strings(&modes(c));
    mode.set_selected(c.mode as u32);
    let lang = gtk::DropDown::from_strings(&["Russian · JCUKEN", "English · QWERTY"]);
    lang.set_selected((!c.ru) as u32);

    let input = gtk::Entry::new();
    input.set_text(&free);
    input.set_max_length(4096);
    input.set_placeholder_text(Some(
        c.t("Текст для свободной практики", "Free practice text"),
    ));
    let font = gtk::Entry::new();
    font.set_text(&c.font);
    for (name, w) in [
        (c.t("Режим", "Mode"), mode.upcast_ref::<gtk::Widget>()),
        (c.t("Язык печати", "Typing language"), lang.upcast_ref()),
        (c.t("Шрифт", "Font"), font.upcast_ref()),
        (c.t("Свой текст", "Custom text"), input.upcast_ref()),
    ] {
        let row = Panel::new(Horizontal, 12);
        row.set_homogeneous(true);
        let l = label(name, "dim");
        l.set_xalign(0.);
        row.append(&l);
        row.append(w);
        v.append(&row);
    }
    let check = |title, on| {
        let w = gtk::CheckButton::with_label(title);
        w.set_active(on);
        v.append(&w);
        w
    };
    let kb = check(c.t("Подсветка клавиш", "Keyboard hints"), c.keyboard);
    let metrics = check(c.t("Текущие показатели", "Live metrics"), c.metrics);

    let private = check(
        c.t(
            "Сохранять свой текст для продолжения и истории",
            "Save custom text locally for resume and history",
        ),
        c.remember_free,
    );
    v.append(&gtk::Separator::new(Horizontal));
    let weak = std::rc::Rc::downgrade(p);
    v.append(&crate::options::controls(c, move |cfg| {
        if let Some(p) = weak.upgrade() {
            let mut active = p.config.borrow().clone();
            active.display = cfg.display;
            active.smooth = cfg.smooth;
            active.colors = cfg.colors;
            active.profiles = cfg.profiles;
            crate::palette::apply(&active, &p.area, &p.provider);
            let blind_changed = active.display.half != p.config.borrow().display.half;
            p.config.replace(active);
            if blind_changed {
                p.rebuild();
            }
            p.persist();
        }
    }));
    let note = label(
        "Scrolling, cursor and Blind Mode changes are saved immediately.",
        "dim",
    );
    v.append(&note);
    let danger = Panel::new(Horizontal, 16);
    danger.add_css_class("danger-zone");
    let title = label("Danger zone", "warning");
    title.set_hexpand(true);
    title.set_xalign(0.);
    danger.append(&title);
    let reset = button("Reset statistics");
    reset.add_css_class("danger");
    danger.append(&reset);
    v.append(&danger);
    let weak = std::rc::Rc::downgrade(p);
    let dialog = win.downgrade();
    reset.connect_clicked(move |_| {
        if let (Some(w), Some(p)) = (dialog.upgrade(), weak.upgrade()) {
            crate::reset::dialog(&w, &p);
        }
    });
    let save = button("Apply");
    save.add_css_class("primary");
    body.append(&save);
    let practice = std::rc::Rc::downgrade(p);
    let weak = win.downgrade();
    save.connect_clicked(move |_| {
        let Some(p) = practice.upgrade() else { return };
        let mut n = p.config.borrow().clone();
        n.mode = mode.selected() as usize;
        n.ru = lang.selected() == 0;

        if n.mode == 7 {
            n.ru = false;
            lang.set_selected(1)
        }
        if n.mode == 12 && input.text().trim().is_empty() {
            input.grab_focus();
            return;
        }
        n.keyboard = kb.is_active();
        n.metrics = metrics.is_active();

        n.remember_free = private.is_active();
        n.font = font.text().to_string();
        if let Some(w) = weak.upgrade() {
            w.destroy();
        }
        p.update(n, Some(input.text().to_string()))
    });
    win.present()
}

/// GTK's frame clock owns transitions. Input and timing never wait on animation.
pub fn fade(widget: &impl IsA<gtk::Widget>) {
    if !widget.settings().is_gtk_enable_animations() {
        return;
    }
    widget.set_opacity(0.3);
    let start = std::time::Instant::now();
    widget.add_tick_callback(move |w, _| {
        let t = (start.elapsed().as_secs_f64() / 0.15).min(1.);
        w.set_opacity(1. - 0.7 * (1. - t).powi(2));
        if t >= 1. {
            gtk::glib::ControlFlow::Break
        } else {
            gtk::glib::ControlFlow::Continue
        }
    });
}

pub fn revealer() -> gtk::Revealer {
    gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::Crossfade)
        .transition_duration(160)
        .build()
}
