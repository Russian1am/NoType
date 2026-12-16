use crate::{
    area::TypingArea,
    config::Config,
    ui::{button, label, modal},
};
use gtk::{
    Box as Panel,
    Orientation::Horizontal,
    gdk::{self, RGBA},
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

// Stable TOML key, localized caption and defaults for graphite/light/OLED.
const ROLES: &[(&str, &str, &str, [&str; 3])] = &[
    (
        "background",
        "Фон",
        "Background",
        ["#303031", "#faf9f7", "#000000"],
    ),
    (
        "foreground",
        "Интерфейс",
        "Interface",
        ["#d7d6db", "#282830", "#eeeeee"],
    ),
    (
        "muted",
        "Подписи",
        "Labels",
        ["#b0aeb6", "#676671", "#a6a6af"],
    ),
    (
        "panel",
        "Панель",
        "Panel",
        ["#383839", "#f1f0ed", "#151517"],
    ),
    (
        "border",
        "Границы",
        "Borders",
        ["#555458", "#d9d7d2", "#303037"],
    ),
    (
        "accent",
        "Акцент",
        "Accent",
        ["#ffce17", "#a86500", "#69dfc4"],
    ),
    (
        "selection",
        "Выбор",
        "Selected",
        ["#50482e", "#fff1d2", "#17302b"],
    ),
    (
        "on_accent",
        "На акценте",
        "On accent",
        ["#29282d", "#ffffff", "#091c19"],
    ),
    (
        "target",
        "Задание",
        "Target",
        ["#807e86", "#8a8993", "#85858f"],
    ),
    (
        "correct",
        "Верно",
        "Correct",
        ["#e2e1e6", "#252431", "#fafafa"],
    ),
    (
        "error",
        "Ошибка",
        "Error",
        ["#ff707c", "#b32646", "#ff637b"],
    ),
    (
        "caret",
        "Курсор",
        "Caret",
        ["#ffce17", "#a86500", "#69dfc4"],
    ),
    (
        "metrics",
        "Метрики",
        "Metrics",
        ["#ffce17", "#996000", "#69dfc4"],
    ),
    (
        "progress",
        "Прогресс",
        "Progress",
        ["#ffce17", "#996000", "#69dfc4"],
    ),
    ("key", "Клавиши", "Keys", ["#39393d", "#edecf0", "#151517"]),
    (
        "active_key",
        "Подсветка",
        "Active key",
        ["#ffce17", "#a86500", "#69dfc4"],
    ),
    (
        "pinky",
        "Мизинец",
        "Little finger",
        ["#d79ae9", "#73458b", "#d294ec"],
    ),
    (
        "ring",
        "Безымянный",
        "Ring finger",
        ["#92a8eb", "#4360a5", "#91aff3"],
    ),
    (
        "middle",
        "Средний",
        "Middle finger",
        ["#73c3b4", "#23766b", "#73c3b4"],
    ),
    (
        "index",
        "Указательный",
        "Index finger",
        ["#eba677", "#a65924", "#eba677"],
    ),
    (
        "heat_low",
        "Освоено",
        "Learned",
        ["#72c6aa", "#007758", "#72c6aa"],
    ),
    (
        "heat_high",
        "Повторить",
        "Review",
        ["#ff707c", "#b32646", "#ff637b"],
    ),
    (
        "logo_a",
        "Логотип I",
        "Logo I",
        ["#ef8261", "#e7674b", "#ef8261"],
    ),
    (
        "logo_b",
        "Логотип II",
        "Logo II",
        ["#65aaa5", "#207f7a", "#65aaa5"],
    ),
    (
        "logo_c",
        "Логотип III",
        "Logo III",
        ["#e8b65c", "#c18925", "#e8b65c"],
    ),
    (
        "inset",
        "Переключатели",
        "Switches",
        ["#28282b", "#e6e5e3", "#0b0b0d"],
    ),
];

fn parse(s: &str) -> Option<RGBA> {
    RGBA::parse(s).ok().filter(|v| v.alpha() == 1.)
}
fn hex(c: RGBA) -> String {
    let byte = |x: f32| (x * 255.).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(c.red()),
        byte(c.green()),
        byte(c.blue())
    )
}
fn resolved(c: &Config) -> Vec<RGBA> {
    ROLES
        .iter()
        .map(|(key, _, _, defaults)| {
            let legacy = match *key {
                "correct" => &c.good,
                "error" => &c.bad,
                _ => "",
            };
            c.colors
                .get(*key)
                .and_then(|v| parse(v))
                .or_else(|| parse(legacy))
                .unwrap_or_else(|| parse(defaults[c.theme]).unwrap())
        })
        .collect()
}
fn stylesheet(colors: &[RGBA]) -> String {
    let theme = include_str!("theme.css");
    let values: std::collections::BTreeMap<_, _> = ROLES
        .iter()
        .zip(colors)
        .map(|((key, _, _, _), color)| (*key, hex(*color)))
        .collect();
    let mut css = String::with_capacity(theme.len());
    // The bundled template alternates literal CSS and @role@ placeholders.
    for (i, part) in theme.split('@').enumerate() {
        css.push_str(if i % 2 == 0 { part } else { &values[part] });
    }
    css
}
pub fn apply(c: &Config, area: &TypingArea, provider: &gtk::CssProvider) {
    let colors = resolved(c);
    let css = stylesheet(&colors);
    area.set_style(&colors[8..12], &c.font, c.smooth);
    provider.load_from_data(&css);
}
pub fn theme(c: &Config, area: &TypingArea) -> gtk::CssProvider {
    let provider = gtk::CssProvider::new();
    apply(c, area, &provider);
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    provider
}
pub fn editor(
    parent: &gtk::Window,
    area: &TypingArea,
    provider: &gtk::CssProvider,
    c: &Config,
    save: impl Fn(Config) + 'static,
) {
    let (win, v) = modal(parent, c.t("Цвета", "Colors"));
    let draft = Rc::new(RefCell::new(c.clone()));
    let grid = gtk::Grid::builder()
        .column_spacing(22)
        .row_spacing(6)
        .build();
    let reset = button(c.t("Сбросить цвета", "Reset colors"));
    let presets =
        gtk::DropDown::from_strings(&[c.t("Графит", "Graphite"), c.t("Светлая", "Light"), "OLED"]);
    presets.set_selected(c.theme as u32);
    let tools = Panel::new(Horizontal, 12);
    presets.set_hexpand(true);
    tools.append(&presets);
    tools.append(&reset);
    v.append(&tools);
    let accept = button(c.t("Сохранить", "Save"));
    accept.add_css_class("primary");
    let mut fields = Vec::new();
    let invalid = Rc::new(Cell::new(0i32));
    let changing = Rc::new(Cell::new(false));
    for (i, (&(key, ru, en, _), color)) in ROLES.iter().zip(resolved(c)).enumerate() {
        let row = Panel::new(Horizontal, 8);
        let caption = label(c.t(ru, en), "dim");
        caption.set_xalign(0.);
        caption.set_hexpand(true);
        let chip = gtk::ColorButton::with_rgba(&color);
        chip.set_use_alpha(false);
        chip.set_title(c.t(ru, en));
        let input = gtk::Entry::new();
        input.set_width_chars(8);
        input.set_max_length(7);
        input.set_text(&hex(color));
        input.add_css_class("hex");
        input.set_tooltip_text(Some(c.t(ru, en)));
        let weak = input.downgrade();
        chip.connect_color_set(move |w| {
            if let Some(field) = weak.upgrade() {
                field.set_text(&hex(w.rgba()))
            }
        });
        let (draft, area, provider, btn, bad, changing) = (
            draft.clone(),
            area.clone(),
            provider.clone(),
            accept.clone(),
            invalid.clone(),
            changing.clone(),
        );
        row.append(&caption);
        row.append(&chip);
        row.append(&input);
        grid.attach(&row, (i % 2) as i32, (i / 2) as i32, 1, 1);
        input.connect_changed(move |w| {
            let text = w.text();
            let color = parse(&text).filter(|_| text.len() == 7 && text.starts_with('#'));
            if w.has_css_class("invalid") != color.is_none() {
                bad.set(bad.get() + if color.is_none() { 1 } else { -1 });
                if color.is_none() {
                    w.add_css_class("invalid")
                } else {
                    w.remove_css_class("invalid")
                }
                btn.set_sensitive(bad.get() == 0);
            }
            if let Some(value) = color {
                chip.set_rgba(&value);
                if !changing.get() {
                    let mut cfg = draft.borrow_mut();
                    cfg.colors.insert(key.into(), hex(value));
                    apply(&cfg, &area, &provider);
                }
            }
        });
        fields.push(input);
    }
    let scroll = gtk::ScrolledWindow::builder()
        .child(&grid)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_height(365)
        .propagate_natural_height(true)
        .max_content_height(505)
        .build();
    v.append(&scroll);
    let actions = Panel::new(Horizontal, 10);
    actions.set_halign(gtk::Align::End);
    let cancel = button(c.t("Отмена", "Cancel"));
    actions.append(&cancel);
    actions.append(&accept);
    v.append(&actions);
    let d = draft.clone();
    let a = area.clone();
    let css = provider.clone();
    let restore = Rc::new(move |index: usize| {
        let mut cfg = d.borrow_mut();
        cfg.colors.clear();
        cfg.good.clear();
        cfg.bad.clear();
        cfg.theme = index;
        changing.set(true);
        for (f, color) in fields.iter().zip(resolved(&cfg)) {
            f.set_text(&hex(color))
        }
        changing.set(false);
        apply(&cfg, &a, &css)
    });
    let r = restore.clone();
    presets.connect_selected_notify(move |w| r(w.selected() as usize));
    reset.connect_clicked(move |_| restore(presets.selected() as usize));
    let (original, area, provider) = (c.clone(), area.clone(), provider.clone());
    win.connect_close_request(move |_| {
        apply(&original, &area, &provider);
        gtk::glib::Propagation::Proceed
    });
    let weak = win.downgrade();
    cancel.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close()
        }
    });
    let weak = win.downgrade();
    let error = label("", "invalid");
    error.set_wrap(true);
    v.append(&error);
    accept.connect_clicked(move |_| {
        let cfg = draft.borrow().clone();
        if let Err(e) = cfg.save() {
            error.set_text(&e.to_string());
            return;
        }
        save(cfg);
        if let Some(w) = weak.upgrade() {
            w.destroy()
        }
    });
    win.present();
}

#[test]
fn palettes_and_legacy_settings() {
    let mut c: Config = toml::from_str("good = '#abcdef'\nbad = '#010203'").unwrap();
    for i in 0..3 {
        c.theme = i;
        let a = resolved(&c);
        assert_eq!(hex(a[9]), "#abcdef");
        assert_eq!(hex(a[10]), "#010203");
        assert_eq!(a.len(), 26);
        let mut expected = include_str!("theme.css").to_owned();
        for ((key, _, _, _), color) in ROLES.iter().zip(&a) {
            expected = expected.replace(&format!("@{key}@"), &hex(*color));
        }
        assert_eq!(stylesheet(&a), expected);
        for (key, _, _, _) in ROLES {
            assert!(
                include_str!("theme.css").contains(&format!("@{key}@"))
                    || matches!(*key, "target" | "correct" | "error" | "caret")
            );
        }
    }
    c.colors.insert("background".into(), "not a color".into());
    c.colors.insert("correct".into(), "#012345".into());
    let cfg: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
    assert_eq!(hex(resolved(&cfg)[0]), "#000000");
    assert_eq!(hex(resolved(&cfg)[9]), "#012345");
}
