use gtk::{
    gdk::RGBA,
    glib,
    graphene::{Point, Rect},
    pango,
    prelude::*,
    subclass::prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};
use vektortype_core::typing::Session;
struct Geometry {
    width: i32,
    layout: pango::Layout,
    boxes: Vec<Rect>,
    // Maximum bottom up to each row and its exclusive character end.
    rows: Vec<(f32, usize)>,
    layers: [Option<gtk::gsk::RenderNode>; 3],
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
        let boxes: Vec<_> = text
            .char_indices()
            .map(|(at, _)| {
                let b = layout.index_to_pos(at as i32);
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
            rows,
            layers: Default::default(),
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

mod imp {
    use super::*;
    #[derive(Default)]
    pub struct Area {
        pub session: RefCell<Option<Session>>,
        pub(super) cache: RefCell<Option<Geometry>>,
        pub font: RefCell<String>,
        pub colors: RefCell<Vec<RGBA>>,
        pub first: Cell<Option<Instant>>,
        pub animated: Cell<bool>,
        pub caret: Cell<f32>,
        pub dest: Cell<f32>,
        pub tick: Cell<bool>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Area {
        const NAME: &'static str = "VektorTypingArea";
        type Type = super::TypingArea;
        type ParentType = gtk::Widget;
    }
    impl ObjectImpl for Area {}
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
            g.paint(snap, &palette, 0);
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
                            a.caret.get() + delta * 0.5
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
                snap.append_color(
                    &palette[3],
                    &Rect::new(self.caret.get() - 2., cur.y(), 2.5, cur.height()),
                );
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
