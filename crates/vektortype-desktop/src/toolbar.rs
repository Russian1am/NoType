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
    line.set_margin_start(8);
    line.set_margin_end(8);
    line.set_margin_top(3);
    line.set_margin_bottom(3);
    p.append(&line)
}
fn spacer(p: &Panel) {
    let space = Panel::new(Horizontal, 0);
    space.set_hexpand(true);
    p.append(&space)
}
pub fn header(
    c: &Rc<Config>,
    stat: &gtk::Button,
    pref: &gtk::Button,
    colors: &gtk::Button,
    change: &Change,
) -> (Panel, gtk::Button) {
    let head = Panel::new(Horizontal, 12);
    head.set_margin_top(34);
    head.set_margin_start(44);
    head.set_margin_end(44);
    let mark = gtk::Overlay::new();
    mark.set_size_request(44, 44);
    for (x, y, class) in [
        (21., 13., "mark3"),
        (31., 29., "mark2"),
        (12., 29., "mark1"),
    ] {
        let layer = gtk::DrawingArea::new();
        layer.add_css_class(class);
        layer.set_draw_func(move |w, cr, _, _| {
            let rgba = w.style_context().color();
            cr.set_source_rgb(rgba.red() as f64, rgba.green() as f64, rgba.blue() as f64);
            cr.set_line_width(3.3);
            cr.set_line_join(gtk::cairo::LineJoin::Round);
            for j in 0..6 {
                let a = j as f64 * std::f64::consts::TAU / 6.;
                cr.line_to(x + 11.7 * a.sin(), y + 11.7 * a.cos())
            }
            cr.close_path();
            let _ = cr.stroke();
        });
        mark.add_overlay(&layer)
    }
    head.append(&mark);
    head.append(&label("vektortype", "brand"));
    spacer(&head);
    let test = tool(c.t("⚡  Контрольный тест", "⚡  Benchmark"), c.mode == 11);
    action(&test, c, change, |n| n.mode = 11);
    head.append(&test);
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
    deck.set_margin_start(20);
    deck.set_margin_end(20);
    let first = Panel::new(Horizontal, 3);
    let second = Panel::new(Horizontal, 4);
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
    let lang = tool(if c.ru { "Русский" } else { "English" }, c.mode == 0);
    lang.set_tooltip_text(Some(c.t("Сменить язык печати", "Switch typing language")));
    action(&lang, c, change, |n| {
        n.ru = !n.ru;
        if n.mode == 7 {
            n.mode = 0
        }
    });
    first.append(&lang);
    for (title, i) in [
        (c.t("Тексты", "Quotes"), 6),
        (c.t("Слабые клавиши", "Weak keys"), 1),
        (c.t("Ритм", "Rhythm"), 4),
    ] {
        let b = tool(title, c.mode == i);
        action(&b, c, change, move |n| n.mode = i);
        first.append(&b)
    }
    more.set_label(if [0, 1, 4, 6].contains(&c.mode) {
        c.t("Ещё  ⌄", "More  ⌄")
    } else {
        more.add_css_class("selected");
        modes(c)[c.mode]
    });
    more.add_css_class("tool");
    first.append(more);
    spacer(&first);
    divider(&first);
    let punct = tool("!?", c.mode == 0 && c.punctuation);
    punct.set_tooltip_text(Some(c.t("Знаки препинания", "Punctuation")));
    action(&punct, c, change, |n| {
        n.mode = 0;
        n.punctuation = !n.punctuation
    });
    first.append(&punct);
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
        b.connect_clicked(move |_| {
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
    ] {
        let b = tool(txt, c.vocabulary == limit);
        b.set_tooltip_text(Some(c.t("Размер словаря", "Word pool size")));
        action(&b, c, change, move |n| {
            n.mode = 0;
            n.vocabulary = limit
        });
        second.append(&b)
    }
    deck.append(&first);
    deck.append(&gtk::Separator::new(Horizontal));
    deck.append(&second);
    deck
}
