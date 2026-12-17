use crate::{
    config::Config,
    ui::{button, label, modal, modes},
};
use gtk::{Box as Panel, Orientation::*, prelude::*};
use std::rc::Rc;
pub type Change = Rc<dyn Fn(Config)>;
fn tool(text: &str, active: bool) -> gtk::Button {
    let b = button(text);
    b.add_css_class("tool");
    if active {
        b.add_css_class("selected")
    }
    b.set_valign(gtk::Align::Center);
    b
}
fn action(
    b: &gtk::Button,
    c: &Rc<Config>,
    change: &Change,
    update: impl Fn(&mut Config) + 'static,
) {
    let c = c.clone();
    let change = change.clone();
    b.connect_clicked(move |_| {
        let mut n = (*c).clone();
        update(&mut n);
        change(n)
    });
}
pub fn icon(name: &str, title: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(name);
    b.add_css_class("tool");
    b.add_css_class("symbol");
    b.set_tooltip_text(Some(title));
    b.update_property(&[gtk::accessible::Property::Label(title)]);
    b.set_valign(gtk::Align::Center);
    if name == "view-statistics-symbolic" {
        let graph = gtk::DrawingArea::new();
        graph.set_size_request(20, 20);
        graph.set_draw_func(|w, cr, _, _| {
            let col = w.style_context().color();
            cr.set_source_rgb(col.red() as f64, col.green() as f64, col.blue() as f64);
            for (x, y) in [(3., 11.), (9., 3.), (15., 7.)] {
                cr.rectangle(x, y, 2.4, 18. - y)
            }
            let _ = cr.fill();
        });
        b.set_child(Some(&graph));
    }
    if let Some(img) = b.child().and_downcast::<gtk::Image>() {
        img.set_pixel_size(20)
    }
    b
}
fn divider(p: &Panel) {
    let line = gtk::Separator::new(Vertical);
    line.set_margin_top(3);
    line.set_margin_bottom(3);
    p.append(&line)
}
pub fn header(
    c: &Rc<Config>,
    runs: &gtk::Button,
    stat: &gtk::Button,
    pref: &gtk::Button,
    colors: &gtk::Button,
    change: &Change,
) -> (Panel, gtk::Button) {
    let head = Panel::new(Horizontal, 12);
    head.set_halign(gtk::Align::Center);
    head.set_margin_top(0);
    let logo = gtk::Image::from_icon_name("io.github.Russian1am.NoType");
    logo.set_pixel_size(42);
    head.append(&logo);
    head.append(&label("NoType", "brand"));
    let test = tool(c.t("⚡  Контрольный тест", "⚡  Benchmark"), c.mode == 11);
    action(&test, c, change, |n| n.mode = 11);
    head.append(&test);
    head.append(runs);
    head.append(stat);
    head.append(pref);
    head.append(colors);
    let zen = icon("view-fullscreen-symbolic", c.t("Дзен · F9", "Zen · F9"));
    zen.set_widget_name("zen");
    head.append(&zen);
    (head, zen)
}
pub fn deck(
    c: &Rc<Config>,
    parent: &gtk::Window,
    change: &Change,
    more: &gtk::Button,
    skip: &gtk::Button,
) -> Panel {
    let deck = Panel::new(Vertical, 10);
    deck.add_css_class("deck");
    let first = Panel::new(Horizontal, 6);
    let second = Panel::new(Horizontal, 6);
    let segments = Panel::new(Horizontal, 1);
    segments.add_css_class("segments");
    for (txt, seconds) in [(c.t("время", "time"), 30), (c.t("слова", "words"), 0)] {
        let b = tool(txt, c.mode == 0 && c.timed() == (seconds != 0));
        action(&b, c, change, move |n| {
            n.mode = 0;
            n.seconds = seconds
        });
        segments.append(&b);
    }
    first.append(&segments);
    divider(&first);
    let lang = tool(if c.ru { "Russian" } else { "English" }, c.mode == 0);
    lang.set_tooltip_text(Some(c.t("Сменить язык печати", "Switch typing language")));
    action(&lang, c, change, |n| {
        n.ru = !n.ru;
        if n.mode == 7 {
            n.mode = 0
        }
    });
    first.append(&lang);
    for (title, i) in [
        ("Full text", 13),
        (c.t("Тексты", "Quotes"), 6),
        (c.t("Слабые клавиши", "Weak keys"), 1),
        (c.t("Ритм", "Rhythm"), 4),
    ] {
        let b = tool(title, c.mode == i);
        action(&b, c, change, move |n| n.mode = i);
        first.append(&b)
    }
    more.set_label(if [0, 1, 4, 6, 13].contains(&c.mode) {
        c.t("Ещё  ⌄", "More  ⌄")
    } else {
        more.add_css_class("selected");
        modes(c)[c.mode]
    });
    more.add_css_class("tool");
    first.append(more);

    divider(&first);
    let punct = tool(
        "!?",
        if c.mode == 13 {
            c.full.punctuation
        } else {
            c.mode == 0 && c.punctuation
        },
    );
    punct.set_tooltip_text(Some(c.t("Знаки препинания", "Punctuation")));
    action(&punct, c, change, |n| {
        if n.mode == 13 {
            n.full.punctuation = !n.full.punctuation;
        } else {
            n.mode = 0;
            n.punctuation = !n.punctuation;
        }
    });
    first.append(&punct);
    let blind = icon(
        "view-conceal-symbolic",
        "Blind Mode · limit visible characters",
    );
    if c.display.half {
        blind.add_css_class("selected");
    }
    action(&blind, c, change, |n| n.display.half = !n.display.half);
    first.append(&blind);
    let kb = icon("input-keyboard-symbolic", c.t("Клавиатура", "Keyboard"));
    if c.keyboard {
        kb.add_css_class("selected")
    }
    action(&kb, c, change, |n| n.keyboard = !n.keyboard);
    first.append(&kb);
    first.append(skip);
    let times = c.timed();
    let choices: &[usize] = if times {
        &[15, 30, 60, 90, 120]
    } else {
        &[10, 15, 25, 50, 100, 200]
    };
    let current = if times { c.seconds as usize } else { c.words };
    for &value in choices {
        let b = tool(&value.to_string(), current == value && c.mode == 0);
        action(&b, c, change, move |n| {
            n.mode = 0;
            if times {
                n.seconds = value as u32
            } else {
                n.words = value;
                n.seconds = 0
            }
        });
        second.append(&b);
    }
    let custom = tool(
        c.t("Своё", "Custom"),
        !choices.contains(&current) && c.mode == 0,
    );
    if !choices.contains(&current) {
        custom.set_label(&format!("{current}  ✎"))
    }
    let cfg = c.clone();
    let cb = change.clone();
    let weak = parent.downgrade();
    custom.connect_clicked(move |_| {
        let (w, v) = modal(
            &weak.upgrade().unwrap(),
            if times {
                cfg.t("Секунды", "Seconds")
            } else {
                cfg.t("Число слов", "Word count")
            },
        );
        w.set_default_width(300);
        let field = gtk::SpinButton::with_range(1., 300., 1.);
        field.set_value(current as f64);
        v.append(&field);
        let b = button(cfg.t("Начать", "Start"));
        b.add_css_class("primary");
        v.append(&b);
        let cfg = cfg.clone();
        let cb = cb.clone();
        let dialog = w.downgrade();
        b.connect_clicked(move |_| {
            if let Some(w) = dialog.upgrade() {
                w.destroy();
            }
            let mut n = (*cfg).clone();
            n.mode = 0;
            let value = field.value_as_int();
            if times {
                n.seconds = value as u32
            } else {
                n.words = value as usize;
                n.seconds = 0
            }
            cb(n)
        });
        w.present()
    });
    second.append(&custom);
    divider(&second);
    for (txt, limit) in [
        ("200", 200),
        ("1k", 1000),
        ("5k", 5000),
        ("10k", 10000),
        ("12k", 12000),
        ("25k", 25000),
    ] {
        let b = tool(txt, c.vocabulary == limit);
        b.set_tooltip_text(Some(c.t("Размер словаря", "Word pool size")));
        action(&b, c, change, move |n| {
            n.mode = 0;
            n.vocabulary = limit
        });
        second.append(&b)
    }
    first.set_halign(gtk::Align::Center);
    second.set_halign(gtk::Align::Center);
    deck.append(&first);
    if c.mode != 13 {
        deck.append(&gtk::Separator::new(Horizontal));
        deck.append(&second);
    }
    deck
}

pub fn full(c: &Rc<Config>, change: &Change) -> Panel {
    let panel = Panel::new(Vertical, 5);
    panel.add_css_class("deck");
    panel.add_css_class("parts");
    let upper = Panel::new(Horizontal, 6);
    let lower = Panel::new(Horizontal, 6);
    for row in [&upper, &lower] {
        row.set_halign(gtk::Align::Center);
        panel.append(row);
    }
    for (i, &name) in notype_core::full::PARTS.iter().enumerate() {
        let b = tool(name, c.full.parts & (1 << i) != 0);
        if c.full.parts == 1 << i {
            b.set_sensitive(false);
            b.set_tooltip_text(Some("Keep at least one part of speech"));
        }
        action(&b, c, change, move |n| n.full.toggle(i));
        if i < 7 {
            upper.append(&b);
        } else {
            lower.append(&b);
        }
    }
    divider(&lower);
    for (i, (name, on)) in [
        ("Punctuation", c.full.punctuation),
        ("Capitals", c.full.capitals),
        ("Digits", c.full.digits),
    ]
    .into_iter()
    .enumerate()
    {
        let b = tool(name, on);
        action(&b, c, change, move |n| match i {
            0 => n.full.punctuation = !n.full.punctuation,
            1 => n.full.capitals = !n.full.capitals,
            _ => n.full.digits = !n.full.digits,
        });
        lower.append(&b);
    }
    panel
}
