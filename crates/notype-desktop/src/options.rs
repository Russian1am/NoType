use super::*;
fn row(parent: &Panel, name: &str, w: &impl IsA<gtk::Widget>) {
    let row = Panel::new(Horizontal, 10);
    let title = label(name, "dim");
    title.set_xalign(0.);
    title.set_hexpand(true);
    row.append(&title);
    row.append(w);
    parent.append(&row);
}
fn number(parent: &Panel, name: &str, min: i32, max: i32, value: i32) -> gtk::SpinButton {
    let s = gtk::SpinButton::with_range(min.into(), max.into(), 1.);
    s.set_value(value.into());
    s.set_numeric(true);
    row(parent, name, &s);
    s
}
fn check(parent: &Panel, name: &str, value: bool) -> gtk::CheckButton {
    let w = gtk::CheckButton::with_label(name);
    w.set_active(value);
    parent.append(&w);
    w
}
fn section(parent: &Panel, name: &str) -> Panel {
    let b = Panel::new(Vertical, 10);
    b.add_css_class("card");
    let l = label(name, "section");
    l.set_xalign(0.);
    b.append(&l);
    parent.append(&b);
    b
}
pub fn settings(p: &Rc<Practice>, body: &Panel) {
    let c = p.config.borrow().clone();
    let general = section(body, "General");
    let language = gtk::DropDown::from_strings(&["Russian · JCUKEN", "English · QWERTY"]);
    language.set_selected((!c.ru) as u32);
    row(&general, "Typing language", &language);
    let live = check(&general, "Live statistics", c.metrics);
    let typing = section(body, "Typing");
    let punctuation = check(&typing, "Punctuation", c.punctuation);
    let capitals = check(&typing, "Capital letters", c.capitals);
    let blind = check(&typing, "Blind Mode", c.display.half);
    let mode = section(body, &format!("Mode settings   ·   {}", modes(&c)[c.mode]));
    let vocab = number(&mode, "Dictionary size", 200, 25000, c.vocabulary as i32);
    let words = number(&mode, "Words", 1, 300, c.words as i32);
    let seconds = number(&mode, "Seconds", 1, 300, c.seconds.max(1) as i32);
    let timed = check(&mode, "Time limit", c.timed());
    let exam = c.mode == Mode::Exam as usize;
    timed.set_visible(exam);
    let show = move |w: &gtk::CheckButton, words: &gtk::SpinButton, seconds: &gtk::SpinButton| {
        seconds.parent().unwrap().set_visible(exam && w.is_active());
        words
            .parent()
            .unwrap()
            .set_visible(c.mode == Mode::Weak as usize || exam && !w.is_active());
    };
    show(&timed, &words, &seconds);
    let (n, t) = (words.clone(), seconds.clone());
    timed.connect_toggled(move |w| show(w, &n, &t));
    let notice = label("Changing generation settings starts a new exercise.", "dim");
    notice.set_wrap(true);
    mode.append(&notice);
    let apply = button("Apply settings");
    apply.add_css_class("primary");
    body.append(&apply);
    let appearance = button("Appearance & Themes    ›    F4");
    let weak = Rc::downgrade(p);
    appearance.connect_clicked(move |_| {
        if let Some(p) = weak.upgrade() {
            p.panel(Drawer::Themes)
        }
    });
    body.append(&appearance);
    let text = section(body, "Text display");
    let d = c.display;
    let font = gtk::Entry::new();
    font.set_text(&c.font);
    row(&text, "Font", &font);
    let scroll = gtk::DropDown::from_strings(&["Line", "Code", "Static", "Sentence"]);
    scroll.set_selected(d.scroll as u32);
    row(&text, "Text scrolling", &scroll);
    let shapes = gtk::DropDown::from_strings(&["Line", "Underline", "Block", "Outline"]);
    shapes.set_selected(d.shape);
    row(&text, "Cursor", &shapes);
    let thickness = number(&text, "Thickness", 1, 8, d.thickness.into());
    let opacity = number(&text, "Opacity, %", 5, 100, d.opacity.into());
    let speed = number(&text, "Cursor speed", 1, 10, d.speed.into());
    let blink = check(&text, "Blink", d.blink);
    let smooth = check(&text, "Smooth movement", c.smooth);
    let visible = number(&text, "Visible characters", 1, 100, d.visible.into());
    let pixels = number(&text, "Blind pixel size", 3, 12, d.pixels.into());
    let keyboard = section(body, "Keyboard");
    let kb = check(&keyboard, "Keyboard hints", c.keyboard);
    let bottom = button("Apply settings");
    bottom.add_css_class("primary");
    body.append(&bottom);
    let weak = apply.downgrade();
    bottom.connect_clicked(move |_| {
        if let Some(b) = weak.upgrade() {
            b.emit_clicked()
        }
    });
    let data = section(body, "Data & Statistics");
    crate::reset::controls(&data, p);
    let weak = Rc::downgrade(p);
    apply.connect_clicked(move |_| {
        let Some(p) = weak.upgrade() else { return };
        let mut cfg = p.config.borrow().clone();
        cfg.ru = language.selected() == 0;
        cfg.metrics = live.is_active();
        cfg.punctuation = punctuation.is_active();
        cfg.capitals = capitals.is_active();
        cfg.words = words.value_as_int() as usize;
        if exam {
            cfg.seconds = if timed.is_active() {
                seconds.value_as_int() as u32
            } else {
                0
            };
        }
        cfg.vocabulary = vocab.value_as_int() as usize;
        cfg.keyboard = kb.is_active();
        cfg.smooth = smooth.is_active();
        if !font.text().trim().is_empty() {
            cfg.font = font.text().into();
        }
        cfg.display = config::DisplayOptions {
            scroll: config::SCROLLS[scroll.selected() as usize],
            shape: shapes.selected(),
            thickness: thickness.value_as_int() as u8,
            opacity: opacity.value_as_int() as u8,
            speed: speed.value_as_int() as u8,
            blink: blink.is_active(),
            half: blind.is_active(),
            visible: visible.value_as_int() as u8,
            pixels: pixels.value_as_int() as u8,
        };
        p.close_panel();
        p.update(cfg);
    });
}
