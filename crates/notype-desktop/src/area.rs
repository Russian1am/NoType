use crate::config::DisplayOptions;
use gtk::{
    gdk::RGBA,
    glib,
    graphene::{Point, Rect},
    pango,
    prelude::*,
    subclass::prelude::*,
};
use notype_core::typing::Session;
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};
struct Geometry {
    width: i32,
    layout: pango::Layout,
    boxes: Vec<Rect>,
    offsets: Vec<i32>,
    // Maximum bottom up to each row and its exclusive character end.
    rows: Vec<(f32, usize)>,
    layers: [Option<gtk::gsk::RenderNode>; 5],
}
impl Geometry {
    fn new(obj: &TypingArea, session: &Session, width: i32, font: &str) -> Self {
        let text: String = session.target.iter().collect();
        let layout = obj.create_pango_layout(Some(&text));
        layout.set_font_description(Some(&pango::FontDescription::from_string(font)));
        layout.set_wrap(pango::WrapMode::WordChar);
        layout.set_width(width * pango::SCALE);
        layout.set_spacing(34 * pango::SCALE);
        let px = |v: i32| v as f32 / pango::SCALE as f32;
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(i, _)| i as i32)
            .chain([text.len() as i32])
            .collect();
        let boxes: Vec<_> = offsets[..session.target.len()]
            .iter()
            .map(|&at| {
                let b = layout.index_to_pos(at);
                Rect::new(px(b.x()), px(b.y()), px(b.width()).max(2.), px(b.height()))
            })
            .collect();

        let mut rows = Vec::new();
        let mut bottom = 0_f32;
        let mut end = 0;
        for row in boxes.chunk_by(|a, b| a.y() == b.y()) {
            for b in row {
                bottom = bottom.max(b.y() + b.height());
            }
            end += row.len();
            rows.push((bottom, end));
        }
        Self {
            width,
            layout,
            boxes,
            offsets,
            rows,
            layers: Default::default(),
        }
    }

    fn half_blind(
        &mut self,
        snap: &gtk::Snapshot,
        palette: &[RGBA],
        end: usize,
        pixel: u8,
        y: f32,
        height: f32,
    ) {
        // Keep the original Pango shaping. Only expose ranges before the scalar boundary.
        let cutoff = self.offsets[end];
        let first = self.first_visible(y);
        let mut start = first;
        while start < self.boxes.len() {
            let b = self.boxes[start];
            if b.y() + y >= height {
                break;
            }
            let mut stop = start + 1;
            while stop < self.boxes.len() && self.boxes[stop].y() == b.y() {
                stop += 1;
            }
            let (line_no, _) = self.layout.index_to_line_x(self.offsets[start], false);
            if let Some(line) = self.layout.line_readonly(line_no) {
                let left = self.offsets[start];
                let right = self.offsets[stop];
                for (from, to, hidden) in [
                    (left, cutoff.min(right), false),
                    (left.max(cutoff), right, true),
                ] {
                    if from >= to {
                        continue;
                    }
                    for range in line.x_ranges(from, to).as_chunks::<2>().0 {
                        let x = range[0] as f32 / pango::SCALE as f32;
                        let w = (range[1] - range[0]) as f32 / pango::SCALE as f32;
                        if w <= 0. {
                            continue;
                        }
                        let rect = Rect::new(x, b.y(), w, b.height());
                        if hidden {
                            mosaic(snap, rect, palette[0], pixel);
                        } else {
                            snap.push_clip(&rect);
                            self.paint(snap, palette, 0);
                            snap.pop();
                        }
                    }
                }
            }
            start = stop;
        }
    }
    fn first_visible(&self, offset: f32) -> usize {
        let hidden = self
            .rows
            .partition_point(|(bottom, _)| *bottom + offset <= 0.);
        if hidden == 0 {
            0
        } else {
            self.rows[hidden - 1].1
        }
    }

    // One immutable node per used text colour. Clips share its glyph runs.
    fn paint(&mut self, snap: &gtk::Snapshot, palette: &[RGBA], index: usize) {
        let layer = &mut self.layers[index];
        if layer.is_none() {
            let buffer = gtk::Snapshot::new();
            buffer.append_layout(&self.layout, &palette[index]);
            *layer = buffer.to_node();
        }
        if let Some(node) = layer {
            snap.append_node(node);
        }
    }
}

// A stable pixel mask independent of glyph outlines prevents reading small or narrow letters.
fn mosaic(snap: &gtk::Snapshot, rect: Rect, color: RGBA, pixel: u8) {
    let cr = snap.append_cairo(&rect);
    let step = f64::from(pixel);
    let mut x = (f64::from(rect.x()) / step).floor() * step;
    let top = f64::from(rect.y() + rect.height() * 0.22);
    let end = f64::from(rect.x() + rect.width());
    while x < end {
        let mut y = top;
        while y < top + f64::from(rect.height()) * 0.52 {
            let hash = (x as u32).wrapping_mul(2654435761) ^ (y as u32).wrapping_mul(2246822519);
            let alpha = 0.15 + f64::from(hash >> 28) * 0.035;
            cr.set_source_rgba(
                color.red().into(),
                color.green().into(),
                color.blue().into(),
                alpha,
            );
            cr.rectangle(x, y, step, step);
            let _ = cr.fill();
            y += step;
        }
        x += step;
    }
}

fn draw_cursor(snap: &gtk::Snapshot, mut color: RGBA, b: Rect, x: f32, style: DisplayOptions) {
    let (y, w, h) = (b.y(), b.width(), b.height());
    let t = f32::from(style.thickness).min(w).min(h);
    color.set_alpha(f32::from(style.opacity) / 100.);
    let fill =
        |left, top, width, height| snap.append_color(&color, &Rect::new(left, top, width, height));
    match style.shape {
        1 => fill(x, y + h - t, w, t),
        2 => fill(x, y, w, h),
        3 => {
            fill(x, y, w, t);
            fill(x, y + h - t, w, t);
            fill(x, y, t, h);
            fill(x + w - t, y, t, h);
        }
        _ => fill(x - t / 2., y, t, h),
    }
}
mod imp {
    use super::*;
    #[derive(Default)]
    pub struct Area {
        pub session: RefCell<Option<Session>>,
        pub(super) cache: RefCell<Option<Geometry>>,
        pub font: RefCell<String>,
        pub colors: RefCell<Vec<RGBA>>,
        pub first: Cell<Option<Instant>>,
        pub options: Cell<DisplayOptions>,
        pub hidden: Cell<bool>,
        pub blink: RefCell<Option<glib::SourceId>>,
        pub animated: Cell<bool>,
        pub caret: Cell<f32>,
        pub dest: Cell<f32>,
        pub tick: Cell<bool>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Area {
        const NAME: &'static str = "NoTypeTypingArea";
        type Type = super::TypingArea;
        type ParentType = gtk::Widget;
    }
    impl ObjectImpl for Area {
        fn dispose(&self) {
            if let Some(source) = self.blink.take() {
                source.remove();
            }
        }
    }
    impl WidgetImpl for Area {
        fn snapshot(&self, snap: &gtk::Snapshot) {
            let obj = self.obj();
            let binding = self.session.borrow();
            let Some(s) = binding.as_ref() else { return };
            let width = obj.width() - 8;
            if width <= 0 {
                return;
            }
            let mut cache = self.cache.borrow_mut();
            if cache.as_ref().is_none_or(|g| g.width != width) {
                *cache = Some(Geometry::new(&obj, s, width, &self.font.borrow()));
            }
            let g = cache.as_mut().unwrap();
            if g.boxes.is_empty() {
                return;
            }
            let palette = self.colors.borrow();
            let cur = g.boxes[s.m.pos.min(g.boxes.len() - 1)];
            let h = obj.height() as f32;
            let total = g.layout.pixel_size().1 as f32;
            let y = if h >= total {
                (h - total) / 2.
            } else {
                -(cur.y() - (h - cur.height()) / 2.).clamp(0., total - h)
            };
            snap.save();
            snap.translate(&Point::new(4., y));
            let options = self.options.get();
            let cutoff = s.m.pos + options.visible as usize;
            if options.half && cutoff < s.target.len() {
                g.half_blind(snap, &palette, cutoff, options.pixels, y, h);
            } else {
                g.paint(snap, &palette, 0);
            }
            let mut i = g.first_visible(y);
            while i < s.m.pos {
                let b = g.boxes[i];
                let ok = s.typed[i] == s.target[i];
                let mut j = i + 1;
                while j < s.m.pos && g.boxes[j].y() == b.y() && (s.typed[j] == s.target[j]) == ok {
                    j += 1
                }
                let end = g.boxes[j - 1];
                let w = end.x() + end.width() - b.x();
                if b.y() + y + b.height() > 0. && b.y() + y < h {
                    snap.push_clip(&Rect::new(b.x(), b.y(), w, b.height()));
                    g.paint(snap, &palette, if ok { 1 } else { 2 });
                    if !ok {
                        snap.append_color(
                            &palette[2],
                            &Rect::new(b.x(), b.y() + b.height() - 2., w, 2.),
                        )
                    }
                    snap.pop()
                }
                i = j;
            }
            if !s.complete() {
                self.dest.set(cur.x());
                if !self.animated.get() || s.m.pos == 0 || self.caret.get() > cur.x() {
                    self.caret.set(cur.x())
                }
                if self.caret.get() != cur.x() && !self.tick.replace(true) {
                    obj.add_tick_callback(|area, _| {
                        let a = area.imp();
                        let delta = a.dest.get() - a.caret.get();
                        let done = delta.abs() < 0.6;
                        a.caret.set(if done {
                            a.dest.get()
                        } else {
                            a.caret.get() + delta * (0.1 + f32::from(a.options.get().speed) * 0.08)
                        });
                        area.queue_draw();
                        a.tick.set(!done);
                        if done {
                            glib::ControlFlow::Break
                        } else {
                            glib::ControlFlow::Continue
                        }
                    });
                }
                if !self.hidden.get() {
                    draw_cursor(snap, palette[3], cur, self.caret.get(), options);
                    if options.shape == 2 {
                        snap.push_clip(&Rect::new(
                            self.caret.get(),
                            cur.y(),
                            cur.width(),
                            cur.height(),
                        ));
                        g.paint(snap, &palette, 4);
                        snap.pop();
                    }
                }
            }
            snap.restore();
            if self.first.get().is_none() {
                self.first.set(Some(Instant::now()))
            }
        }
    }
}
glib::wrapper! {pub struct TypingArea(ObjectSubclass<imp::Area>) @extends gtk::Widget,@implements gtk::Accessible,gtk::Buildable,gtk::ConstraintTarget;}
impl TypingArea {
    pub fn configure(&self, options: DisplayOptions, smooth: bool) {
        let imp = self.imp();
        imp.options.set(options);
        imp.animated.set(smooth);
        imp.hidden.set(false);
        if options.blink && imp.blink.borrow().is_none() {
            let weak = self.downgrade();
            imp.blink.replace(Some(glib::timeout_add_local(
                std::time::Duration::from_millis(530),
                move || {
                    let Some(area) = weak.upgrade() else {
                        return glib::ControlFlow::Break;
                    };
                    if area.has_focus() {
                        let state = area.imp();
                        state.hidden.set(!state.hidden.get());
                        area.queue_draw();
                    }
                    glib::ControlFlow::Continue
                },
            )));
        } else if !options.blink
            && let Some(source) = imp.blink.take()
        {
            source.remove();
        }
        self.queue_draw();
    }
    pub fn set_style(&self, colors: &[RGBA], font: &str, animated: bool) {
        let imp = self.imp();
        let mut cache = imp.cache.borrow_mut();
        if *imp.font.borrow() != font {
            imp.font.replace(font.to_owned());
            *cache = None;
        }
        if *imp.colors.borrow() != colors {
            imp.colors.replace(colors.to_vec());
            if let Some(g) = cache.as_mut() {
                g.layers = Default::default();
            }
        }
        imp.animated.set(animated);
        self.queue_draw();
    }
    pub fn extend(&self, additional: &str) {
        let mut state = self.imp().session.borrow_mut();
        let s = state.as_mut().unwrap();
        s.target.push(' ');
        s.target.extend(additional.chars());
        self.imp().cache.replace(None);
        self.update_property(&[gtk::accessible::Property::Label(
            &s.target.iter().collect::<String>(),
        )]);
        self.queue_draw();
    }
    pub fn set(&self, s: Session) {
        let text: String = s.target.iter().collect();
        self.update_property(&[gtk::accessible::Property::Label(&text)]);
        self.imp().session.replace(Some(s));
        self.imp().cache.replace(None);
        self.queue_draw()
    }
}

#[test]
#[ignore = "requires GTK with a display, run separately under Xvfb"]
fn render_profiles_and_carets() {
    use crate::{config::Config, palette};
    gtk::init().unwrap();
    let area: TypingArea = glib::Object::new();
    let win = gtk::Window::builder()
        .child(&area)
        .default_width(540)
        .default_height(420)
        .build();
    let mut c = Config::default();
    let css = palette::theme(&c, &area);
    let errors = std::rc::Rc::new(Cell::new(0));
    let count = errors.clone();
    css.connect_parsing_error(move |_, _, _| count.set(count.get() + 1));
    let text = "ёжик ёлка 🙂 типографика abc ".repeat(6);
    area.set(Session::new(&text, true, Default::default()));
    win.present();
    let context = glib::MainContext::default();
    while context.pending() {
        context.iteration(false);
    }
    assert!(area.width() > 0);
    let mut rows = None;
    for theme in 0..9 {
        c.theme = theme;
        for shape in 0..4 {
            c.display.shape = shape;
            for visible in [1, 5, 100] {
                c.display.half = true;
                c.display.visible = visible;
                palette::apply(&c, &area, &css);
                let snap = gtk::Snapshot::new();
                area.imp().snapshot(&snap);
                assert!(snap.to_node().is_some());
                let cache = area.imp().cache.borrow();
                let g = cache.as_ref().unwrap();
                assert_eq!(g.offsets.len(), text.chars().count() + 1);
                assert_eq!(
                    g.offsets[visible as usize] as usize,
                    text.chars()
                        .take(visible as usize)
                        .map(char::len_utf8)
                        .sum::<usize>()
                );
                assert_eq!(rows.get_or_insert_with(|| g.rows.clone()), &g.rows);
            }
        }
    }
    assert_eq!(errors.get(), 0);
    win.destroy();
}
