use crate::{config::Config, palette, ui::label};
use gtk::{Box as Panel, Orientation::*, prelude::*};
use std::{cell::RefCell, rc::Rc};

pub fn controls(c: &Config, save: impl Fn(Config) + 'static) -> Panel {
    let bar = Panel::new(Horizontal, 12);
    bar.set_halign(gtk::Align::Center);
    let cursor = gtk::MenuButton::builder()
        .label(c.t("Курсор", "Cursor"))
        .build();
    let pop = gtk::Popover::new();
    let form = Panel::new(Vertical, 10);
    let shapes = gtk::DropDown::from_strings(&["Line", "Underline", "Block", "Outline"]);
    let d = c.display;
    shapes.set_selected(d.shape);
    let color = gtk::ColorButton::with_rgba(&palette::resolved(c)[11]);
    let spin = |min, max, value: u8| {
        let s = gtk::SpinButton::with_range(min, max, 1.);
        s.set_value(value.into());
        s.set_width_chars(2);
        s
    };
    let thickness = spin(1., 8., d.thickness);
    let opacity = spin(5., 100., d.opacity);
    let speed = spin(1., 10., d.speed);
    let blink = gtk::CheckButton::with_label(c.t("Мигание", "Blink"));
    blink.set_active(d.blink);
    let smooth = gtk::CheckButton::with_label(c.t("Плавное движение", "Smooth movement"));
    smooth.set_active(c.smooth);
    for (name, item) in [
        (c.t("Форма", "Shape"), shapes.upcast_ref::<gtk::Widget>()),
        (c.t("Цвет", "Color"), color.upcast_ref()),
        (c.t("Толщина", "Thickness"), thickness.upcast_ref()),
        (c.t("Непрозрачность, %", "Opacity, %"), opacity.upcast_ref()),
        (c.t("Скорость", "Speed"), speed.upcast_ref()),
    ] {
        let row = Panel::new(Horizontal, 16);
        let l = label(name, "dim");
        l.set_hexpand(true);
        l.set_xalign(0.);
        row.append(&l);
        row.append(item);
        form.append(&row);
    }
    form.append(&blink);
    form.append(&smooth);
    pop.set_child(Some(&form));
    cursor.set_popover(Some(&pop));
    bar.append(&cursor);
    let half = gtk::CheckButton::with_label("Blind Mode");
    half.set_active(d.half);
    bar.append(&half);
    let visible = spin(1., 100., d.visible);
    let pixels = spin(3., 12., d.pixels);
    bar.append(&label(c.t("Знаков", "Visible"), "dim"));
    bar.append(&visible);
    bar.append(&label(c.t("Пиксель", "Pixel size"), "dim"));
    bar.append(&pixels);
    let draft = Rc::new(RefCell::new(c.clone()));
    let scroll = gtk::DropDown::from_strings(&["Line", "Code", "Static", "Sentence"]);
    scroll.set_selected(c.display.scroll as u32);
    let list = Panel::new(Vertical, 12);
    let row = Panel::new(Horizontal, 12);
    row.set_homogeneous(true);
    let title = label("Text scrolling", "dim");
    title.set_xalign(0.);
    row.append(&title);
    row.append(&scroll);
    list.append(&row);
    list.append(&bar);
    let update = Rc::new(move |edit: &dyn Fn(&mut Config)| {
        let mut c = draft.borrow_mut();
        edit(&mut c);

        save(c.clone());
    });
    let f = update.clone();
    scroll.connect_selected_notify(move |w| {
        f(&|c| c.display.scroll = crate::config::SCROLLS[w.selected() as usize])
    });
    let f = update.clone();
    shapes.connect_selected_notify(move |w| f(&|c| c.display.shape = w.selected()));
    let f = update.clone();
    color.connect_color_set(move |w| {
        f(&|c| {
            c.colors.insert("caret".into(), palette::hex(w.rgba()));
            if let Some(i) = c.active {
                c.profiles[i].colors = c.colors.clone();
            }
        })
    });
    for (i, s) in [thickness, opacity, speed, visible, pixels]
        .into_iter()
        .enumerate()
    {
        let f = update.clone();
        s.connect_value_changed(move |w| {
            f(&|c| {
                let v = w.value_as_int() as u8;
                match i {
                    0 => c.display.thickness = v,
                    1 => c.display.opacity = v,
                    2 => c.display.speed = v,
                    3 => c.display.visible = v,
                    _ => c.display.pixels = v,
                }
            })
        });
    }
    for (i, s) in [blink, smooth, half].into_iter().enumerate() {
        let f = update.clone();
        s.connect_toggled(move |w| {
            f(&|c| match i {
                0 => c.display.blink = w.is_active(),
                1 => c.smooth = w.is_active(),
                _ => c.display.half = w.is_active(),
            })
        });
    }
    list
}
