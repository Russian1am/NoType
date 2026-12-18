//! A single GTK frame callback animates only this 58px widget. The 20Hz
//! session clock, not the renderer, determines whether the shark catches up.
use super::*;
use gtk::cairo::{Context, LineCap, LinearGradient};
use rhythm::{State, balance::*};
use std::f64::consts::TAU;

#[derive(Default)]
struct Motion {
    last: i64,
    phase: f64,
    position: f64,
    gap: f64,
}

pub fn attach(p: &Rc<Practice>) {
    let motion = Rc::new(RefCell::new(Motion::default()));
    let frame = motion.clone();
    let weak = Rc::downgrade(p);
    // A hidden scene must never keep the practice window's frame clock awake.
    let callback = Rc::new(Cell::new(None));
    let active = callback.clone();
    p.sea.connect_map(move |sea| {
        let weak = weak.clone();
        let frame = frame.clone();
        frame.borrow_mut().last = 0;
        active.set(Some(sea.add_tick_callback(move |sea, clock| {
            let Some(p) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let mut m = frame.borrow_mut();
            let now = clock.frame_time();
            let dt = ((now - m.last) as f64 / 1e6).clamp(0., 0.08);
            m.last = now;
            if let Some(g) = p.game.borrow().as_ref() {
                let animate = sea.settings().is_gtk_enable_animations() && p.config.borrow().smooth;
                let moving = animate && !g.ended() && p.available();
                let blend = if !animate || g.state == State::Idle {
                    1.
                } else {
                    1. - (-dt * 17.).exp()
                };
                if moving {
                    m.phase += dt * (1. + (WARNING - g.gap).max(0.) * 1.6);
                }
                if moving
                    || (m.position - g.progress).abs() > 0.0001
                    || (m.gap - g.gap).abs() > 0.0001
                {
                    m.position += (g.progress - m.position) * blend;
                    m.gap += (g.gap - m.gap) * blend;
                    sea.queue_draw();
                }
            }
            glib::ControlFlow::Continue
        })));
    });
    p.sea.connect_unmap(move |_| {
        if let Some(id) = callback.take() {
            id.remove();
        }
    });
    let weak = Rc::downgrade(p);
    p.sea.set_draw_func(move |_, cr, w, h| {
        let Some(p) = weak.upgrade() else { return };
        let current = p.game.borrow();
        let Some(game) = current.as_ref() else { return };
        let width = p.area.block_width().clamp(1, w) as f64;
        let m = motion.borrow();
        let _ = cr.save();
        cr.translate((w as f64 - width) / 2., 0.);
        cr.scale(1., h as f64 / SCENE_HEIGHT as f64);
        let _ = draw(cr, width, &m, game.state);
        let _ = cr.restore();
    });
}

fn draw(cr: &Context, w: f64, m: &Motion, state: State) -> Result<()> {
    let t = m.phase;
    let danger = match state {
        State::Danger | State::Caught => 0.8 + 0.12 * (t * 3.).sin(),
        State::Warning => 0.3,
        _ => 0.,
    };
    let lead = (w * 0.17).min(160.);
    let start = 94. + lead;
    let x = start + (w - 41. - start) * m.position;
    let shark = x - 44. - lead * m.gap;
    cr.set_line_cap(LineCap::Round);
    let wave = |x: f64| 6. + 2.3 * (x * 0.037 - t * 1.7).sin() + 1.3 * (x * 0.077 + t * 1.1).sin();
    cr.move_to(0., wave(0.));
    for n in 1..=(w / 6.).ceil() as i32 {
        let px = (n as f64 * 6.).min(w);
        cr.line_to(px, wave(px));
    }
    cr.line_to(w, 46.);
    cr.curve_to(w, 54., w - 4., 57., w - 12., 57.);
    cr.line_to(12., 57.);
    cr.curve_to(4., 57., 0., 54., 0., 46.);
    cr.close_path();
    let water = LinearGradient::new(0., 0., 0., 58.);
    water.add_color_stop_rgba(0., 0.23 + danger * 0.42, 0.49 - danger * 0.17, 0.79, 0.62);
    water.add_color_stop_rgba(1., 0.14 + danger * 0.2, 0.12, 0.36, 0.57);
    cr.set_source(&water)?;
    cr.fill_preserve()?;
    cr.clip();
    cr.set_line_width(1.3);
    cr.set_source_rgba(0.67, 0.89, 1., 0.58);
    for n in 0..=(w / 6.).ceil() as i32 {
        let px = n as f64 * 6.;
        cr.line_to(px, wave(px) + 0.4);
    }
    cr.stroke()?;
    for i in 0..(w / 24.) as i32 {
        let i = i as f64;
        let px = (i * 167.3 - 15. * t).rem_euclid(w);
        let y = 55. - (i * 53. + t * (4. + i % 4.)).rem_euclid(44.);
        cr.set_source_rgba(0.65, 0.88, 1., 0.24);
        if i % 3. == 0. {
            cr.move_to(px, y);
            cr.rel_curve_to(9., -3., 17., 3., 31., 0.);
        } else {
            cr.arc(px, y, 0.7 + i % 2., 0., TAU);
        }
        cr.stroke()?;
    }
    // A dotted finish gate with a small pennant.
    cr.set_source_rgba(0.75, 0.95, 1., 0.85);
    for n in 0..7 {
        cr.rectangle(w - 23., 13. + n as f64 * 6., 1.8, 3.8);
    }
    cr.move_to(w - 23., 13.);
    cr.rel_line_to(13., 4.);
    cr.rel_line_to(-13., 5.);
    cr.fill()?;
    for (px, r) in [(shark - 29., 0.8), (x - 16., 1.)] {
        for j in 0..5 {
            let d = (j as f64 * 0.2 + t * 0.73).fract();
            cr.set_source_rgba(0.76, 0.9, 1., 0.6 * (1. - d));
            cr.arc(
                px - d * 30.,
                36. - d * 17. + 4. * (j as f64 * 1.6).sin(),
                r * (1. + d),
                0.,
                TAU,
            );
            cr.stroke()?;
        }
    }
    shark_shape(cr, shark, 32. + (t * 2.7).sin() * 2., t)?;
    octopus(cr, x, 31. + (t * 3.2).sin() * 2.2, t)?;
    Ok(())
}

fn shark_shape(c: &Context, x: f64, y: f64, t: f64) -> Result<()> {
    c.save()?;
    c.translate(x, y);
    let tail = (5. * t).sin() * 4.;
    c.set_source_rgb(0.43, 0.62, 0.83);
    c.move_to(-18., -3.);
    c.curve_to(-23., -6., -27., tail - 13., -34., tail - 14.);
    c.line_to(-30., tail);
    c.line_to(-34., tail + 10.);
    c.curve_to(-26., tail + 10., -23., 5., -16., 3.);
    c.fill()?;
    c.move_to(-23., 0.);
    c.line_to(-10., -9.);
    c.line_to(-12., -19.);
    c.curve_to(-4., -17., -2., -12., 2., -11.);
    c.curve_to(16., -11., 26., -5., 27., 0.);
    c.curve_to(23., 12., -4., 16., -23., 2.);
    c.fill()?;
    c.set_source_rgb(0.76, 0.87, 0.97);
    c.move_to(-18., 4.);
    c.curve_to(-2., 8., 11., 2., 27., 0.);
    c.curve_to(21., 13., -2., 14., -18., 4.);
    c.fill()?;
    c.set_source_rgb(0.32, 0.48, 0.74);
    c.move_to(1., 3.);
    c.line_to(-10., 13.);
    c.line_to(-5., 3.);
    c.fill()?;
    c.set_source_rgb(0.09, 0.11, 0.23);
    c.arc(15., -3., 1.9, 0., TAU);
    c.fill()?;
    c.set_line_width(1.2);
    c.move_to(19., 3.);
    c.rel_curve_to(1., 1., 4., 0., 6., -1.);
    c.stroke()?;
    c.restore()?;
    Ok(())
}

// The logo's original 64-unit head, highlight and smile with moving arm tips.
fn octopus(c: &Context, x: f64, y: f64, t: f64) -> Result<()> {
    c.save()?;
    c.translate(x, y);
    c.rotate(0.11 + 0.04 * (t * 3.).sin());
    c.scale(0.61, 0.61);
    c.translate(-32., -32.);
    c.set_source_rgb(0.60, 0.396, 0.937);
    let a = (t * 4.).sin() * 4.;
    c.move_to(10., 31.);
    c.curve_to(10., 15., 18., 5., 32., 5.);
    c.curve_to(46., 5., 54., 15., 54., 31.);
    c.curve_to(54., 42., 62., 40. + a, 62., 47. + a);
    c.curve_to(62., 53. + a, 52., 55., 46., 45.);
    c.curve_to(48., 52., 49., 57. - a, 43., 58. - a);
    c.curve_to(37., 59. - a, 34., 52., 32., 46.);
    c.curve_to(30., 52., 27., 59. + a, 21., 58. + a);
    c.curve_to(15., 57. + a, 16., 52., 18., 45.);
    c.curve_to(12., 55., 2., 53. - a, 2., 47. - a);
    c.curve_to(2., 40. - a, 10., 42., 10., 31.);
    c.fill()?;
    c.set_source_rgb(0.80, 0.70, 1.);
    c.set_line_width(4.);
    c.move_to(18., 20.);
    c.curve_to(21., 14., 26., 12., 31., 12.);
    c.stroke()?;
    c.set_source_rgb(0.14, 0.075, 0.224);
    for cx in [28., 46.] {
        c.save()?;
        c.translate(cx, 30.);
        c.scale(3., 4.);
        c.arc(0., 0., 1., 0., TAU);
        c.fill()?;
        c.restore()?;
    }
    c.move_to(34., 34.);
    c.rel_curve_to(2., 3.4, 6., 3.4, 8., 0.);
    c.set_line_width(3.);
    c.stroke()?;
    c.restore()?;
    Ok(())
}
