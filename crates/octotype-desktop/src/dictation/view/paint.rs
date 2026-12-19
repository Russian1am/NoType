use super::*;
use gtk::cairo::{Context, FontSlant, FontWeight, LineCap};

fn color(cr: &Context, c: gdk::RGBA, alpha: f64) {
    cr.set_source_rgba(c.red().into(), c.green().into(), c.blue().into(), alpha);
}
impl Audio {
    pub(super) fn paint(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.view.wave.set_draw_func(move |w, cr, width, height| {
            let Some(a) = weak.upgrade() else { return };
            let c = a.channel().borrow();
            let busy = c.preparing || c.generating || c.phase == Phase::Loading;
            let col = w.style_context().color();
            let phase = a.us() as f64 / 180000.;
            let n = (width / 7).min(95);
            cr.set_line_cap(LineCap::Round);
            cr.set_line_width(3.2);
            let amp = a.view.amplitude.get();
            let wave = a.view.history.borrow();
            for i in 0..n {
                let t = (i - n / 2) as f64;
                let x = width as f64 / 2. + 7. * t;
                let y = height as f64 / 2.;
                let envelope = (1. - (t * 2. / n as f64).powi(2)).max(0.);
                // During playback the bars are the recent measured RMS envelope.
                let level = if c.playing || amp > 0.01 {
                    wave.get(t.abs() as usize).copied().unwrap_or(0.)
                } else if busy {
                    0.25 + 0.5 * (phase + t * 0.25).sin().powi(2)
                } else {
                    0.045
                };
                let h = 0.8 + level * envelope * (y - 3.);
                color(cr, col, 0.18 + 0.8 * envelope);
                cr.move_to(x, y - h);
                cr.line_to(x, y + h);
                let _ = cr.stroke();
            }
        });
        self.view.wave.add_css_class("tag");
        let weak = Rc::downgrade(self);
        self.view.editor.set_draw_func(move |w, cr, width, height| {
            let Some(a) = weak.upgrade() else { return };
            let colors = a.view.colors.borrow();
            let c = a.channel().borrow();
            let (width, height) = (width as f64, height as f64);
            let Some(r) = &c.round else {
                cr.select_font_face("Sans", FontSlant::Normal, FontWeight::Normal);
                cr.set_font_size(22.);
                color(cr, colors[2], 1.);
                let text = match c.phase {
                    Phase::Missing => "Choose a voice to get started",
                    Phase::Loading | Phase::Checking => "Preparing local speech",
                    Phase::Failed => "Voice unavailable",
                    Phase::Ready => "Listen and type",
                    _ => "Audio practice",
                };
                let tw = cr.text_extents(text).map_or(0., |t| t.width());
                cr.move_to((width - tw) / 2., height / 2. + 5.);
                let _ = cr.show_text(text);
                return;
            };
            if r.done() {
                return;
            }
            let style = a.opts.get().style;
            let code = style == 0;
            let single = style == 1;
            cr.select_font_face("monospace", FontSlant::Normal, FontWeight::Normal);
            cr.set_font_size(if single { 32. } else { 24. });
            let step = cr.text_extents("m").map_or(15., |e| e.x_advance());
            let left = if code { 68. } else { 16. };
            let cols = (((width - left - 20.) / step) as usize).max(1);
            let mut rows = vec![Vec::<(char, bool)>::new()];
            let s = &r.session;
            for (i, p) in r.phrases[..=r.at].iter().enumerate() {
                if i > 0 {
                    if code {
                        rows.push(vec![])
                    } else {
                        rows.last_mut().unwrap().push((' ', true))
                    }
                }
                for j in p.chars.start..p.chars.end.min(s.m.pos) {
                    if !single && rows.last().unwrap().len() >= cols {
                        rows.push(vec![])
                    }
                    rows.last_mut()
                        .unwrap()
                        .push((s.typed[j], s.typed[j] == s.target[j]));
                }
            }
            if !single && rows.last().unwrap().len() >= cols {
                rows.push(vec![])
            }
            let line = 43.;
            let caret = rows.last().unwrap().len() as f64 * step;
            let target = if single {
                (caret - width * 0.62).max(0.)
            } else {
                0.
            };
            a.view.target.set(target);
            let offset = if single {
                a.view
                    .scroll
                    .get()
                    .clamp((caret - width + 45.).max(0.), caret)
            } else {
                0.
            };
            let visible = ((height / line) as usize).max(1);
            let first = rows.len().saturating_sub(visible);
            for (row, chars) in rows.iter().enumerate().skip(first) {
                let y = if single {
                    height / 2. + 9.
                } else {
                    (row - first) as f64 * line + 30.
                };
                let active = row == rows.len() - 1;
                if code {
                    if active {
                        color(cr, colors[5], 0.07);
                        cr.rectangle(0., y - 29., width, line - 2.);
                        let _ = cr.fill();
                    }
                    color(cr, colors[2], 0.7);
                    cr.move_to(6., y);
                    let _ = cr.show_text(&format!("{:>2}", row + 1));
                }
                for (col, &(ch, good)) in chars.iter().enumerate() {
                    let x = left + step * col as f64 - offset;
                    if x < -step || x > width {
                        continue;
                    }
                    color(cr, colors[if good { 9 } else { 10 }], 1.);
                    cr.move_to(x, y);
                    let mut buf = [0; 4];
                    let _ = cr.show_text(if ch == ' ' && !good {
                        "_"
                    } else {
                        ch.encode_utf8(&mut buf)
                    });
                }
                if active {
                    color(cr, colors[11], if w.has_focus() { 1. } else { 0.65 });
                    cr.rectangle(left + caret - offset, y - 24., 2.5, 31.);
                    let _ = cr.fill();
                }
            }
        });
    }
    pub(in crate::dictation) fn animate(&self) {
        let c = self.channel().borrow();
        let v = &self.view;
        let old = v.amplitude.get();
        if c.playing || old > 0.01 || c.preparing || c.generating || c.phase == Phase::Loading {
            let level = if c.playing { c.level } else { 0. };
            let smoothed = old + (level - old) * 0.45;
            v.amplitude.set(smoothed);
            let mut wave = v.history.borrow_mut();
            wave.push_front(smoothed);
            wave.truncate(48);
            v.wave.queue_draw();
        }
        let delta = v.target.get() - v.scroll.get();
        if delta.abs() > 0.1 {
            v.scroll.set(v.scroll.get() + delta * 0.32);
            v.editor.queue_draw()
        }
    }
}
