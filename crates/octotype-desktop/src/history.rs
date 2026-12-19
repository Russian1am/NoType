use crate::{
    config::{Config, dir},
    ui::{label, modes},
};
use gtk::{Box as Panel, Orientation::*, glib, prelude::*};
use octotype_storage::{self as db, Run};

// Mistakes are stored in scalar order. Pango needs byte offsets. Share
// one pair of attributes across each contiguous stretch of mistakes.
fn error_ranges<'a>(
    text: &'a str,
    positions: &'a [usize],
) -> impl Iterator<Item = std::ops::Range<u32>> + 'a {
    let mut offsets = text.char_indices().enumerate();
    positions
        .chunk_by(|a, b| a.checked_add(1) == Some(*b))
        .filter_map(move |group| {
            let first = group[0];
            let (_, (start, ch)) = offsets.find(|(i, _)| *i == first)?;
            let end = if group.len() == 1 {
                start + ch.len_utf8()
            } else {
                let (_, (byte, last)) = offsets.nth(group.len() - 2)?;
                byte + last.len_utf8()
            };
            Some(start as u32..end as u32)
        })
}

#[test]
fn unicode_error_ranges() {
    let text = "Aёж🚀io";
    assert_eq!(
        error_ranges(text, &[1, 2, 3, 5]).collect::<Vec<_>>(),
        [1..9, 10..11]
    );
    assert_eq!(
        error_ranges(text, &[0, 2, 3, 4, 5]).collect::<Vec<_>>(),
        [0..1, 3..11]
    );
    assert_eq!(error_ranges(text, &[]).count(), 0);
    assert_eq!(error_ranges(text, &[usize::MAX]).count(), 0);
}

fn detail(body: &Panel, c: &Config, r: &Run) {
    body.append(&label(
        &format!("{:.0} CPM   ·   {} correct", r.cpm, r.correct),
        "tag",
    ));
    if let Some(d) = &r.details {
        let p = &d.parameters;
        let mut params = format!(
            "{} {}",
            p.race
                .map(|r| r.errors as usize)
                .or_else(|| p.rhythm.as_ref().map(|o| o.errors as usize))
                .unwrap_or(d.mistakes.len()),
            c.t("ошибок", "errors")
        );
        if let Some(race) = p.race {
            body.append(&label(crate::game::title(race.winner), "tag"));
            body.append(&label(
                &format!(
                    "Octopus   ·   {} WPM   ·   {} / {}",
                    race.wpm, race.opponent, race.total
                ),
                "dim",
            ));
        }
        if let Some(o) = &p.rhythm {
            body.append(&label(
                &format!(
                    "{}  ·  {} words  ·  {:.0}%",
                    if o.victory { "Victory" } else { "Caught" },
                    o.words,
                    100. * o.progress
                ),
                "tag",
            ));
            let progress = label(
                &format!(
                    "Target {:.1} → {:.1} WPM ({:+.1})\nStable {:.1} WPM  ·  {} passed  ·  {} rolled back",
                    o.start, o.end, o.delta, o.stable, o.passed, o.failed
                ),
                "dim",
            );
            progress.set_wrap(true);
            body.append(&progress);
        }
        if matches!(r.mode, 0 | 15..=18) {
            if p.seconds == 0 {
                params.push_str(&format!("   ·   {} {}", c.t("Слова", "Words"), p.words));
            }
            params.push_str(&format!(
                "   ·   {} {}   ·   !? {}",
                c.t("Словарь", "Vocabulary"),
                p.vocabulary,
                if p.punctuation { "✓" } else { "–" }
            ));
        }
        params.push_str(&format!(
            "   ·   Blind Mode {}",
            p.visible
                .map_or("–".to_owned(), |v| format!("{v} / {}px", p.pixels))
        ));
        if let Some(f) = p.full {
            let parts = octotype_core::full::PARTS
                .iter()
                .enumerate()
                .filter_map(|(i, name)| (f.parts & (1 << i) != 0).then_some(*name))
                .collect::<Vec<_>>()
                .join(", ");
            params.push_str(&format!(
                "\n{parts} · Punctuation {} · Capitals {} · Digits {}",
                f.punctuation, f.capitals, f.digits
            ));
        }
        let info = label(&params, "dim");
        info.set_wrap(true);
        body.append(&info);
        if p.seconds > 0 {
            body.append(&label(
                &format!("{} {} s", c.t("Лимит", "Limit"), p.seconds),
                "dim",
            ));
        }
        if !d.speed.is_empty() {
            let peak = d.speed.iter().copied().fold(1., f64::max);
            let graph: String = d
                .speed
                .chunks(d.speed.len().div_ceil(22))
                .map(|chunk| {
                    let mean = chunk.iter().sum::<f64>() / chunk.len() as f64;
                    ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█']
                        [((mean / peak * 7.).round() as usize).min(7)]
                })
                .collect();
            body.append(&label(&format!("WPM    {graph}"), "tag"));
        }
        if let Some(text) = &d.target {
            let view = label(text, "run");
            let attrs = gtk::pango::AttrList::new();
            let error = crate::palette::resolved(c)[10];
            for range in error_ranges(text, &d.mistakes) {
                let mut attr = gtk::pango::AttrColor::new_foreground(
                    (error.red() * 65535.) as u16,
                    (error.green() * 65535.) as u16,
                    (error.blue() * 65535.) as u16,
                );
                attr.set_start_index(range.start);
                attr.set_end_index(range.end);
                attrs.insert(attr);
                let mut line = gtk::pango::AttrInt::new_underline(gtk::pango::Underline::Single);
                line.set_start_index(range.start);
                line.set_end_index(range.end);
                attrs.insert(line);
            }
            view.set_attributes(Some(&attrs));
            view.set_wrap(true);
            view.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            view.set_selectable(true);
            body.append(
                &gtk::ScrolledWindow::builder()
                    .child(&view)
                    .min_content_height(180)
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .build(),
            );
        } else {
            body.append(&label(
                c.t("Сохранение текста отключено", "Text storage disabled"),
                "dim",
            ));
        }
    } else {
        body.append(&label(
            c.t(
                "В старой записи нет текста и позиций ошибок",
                "Legacy record without text or error positions",
            ),
            "dim",
        ));
    }
}

pub fn show(body: &Panel, c: &Config) {
    let list = Panel::new(Vertical, 12);
    body.append(&list);
    let more = crate::ui::button(c.t("Ещё", "More"));
    body.append(&more);
    let before = std::rc::Rc::new(std::cell::Cell::new(i64::MAX));

    let cfg = std::rc::Rc::new(c.clone());
    more.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let id = before.get();
        let (before, c, list, btn) = (before.clone(), cfg.clone(), list.clone(), btn.clone());
        glib::spawn_future_local(async move {
            let result = gtk::gio::spawn_blocking(move || {
                db::open(&dir("DATA").join("octotype.db"), false)
                    .and_then(|db| db::summaries(&db, id))
            })
            .await;
            let rows = match result {
                Ok(Ok(rows)) => rows,
                _ => {
                    btn.set_label(c.t("Ошибка чтения · повторить", "Read failed · retry"));
                    btn.set_sensitive(true);
                    return;
                }
            };
            if rows.is_empty() && id == i64::MAX {
                list.append(&label(
                    c.t("Пока нет завершённых забегов", "No completed runs yet"),
                    "dim",
                ));
            }
            btn.set_visible(rows.len() == 30);
            btn.set_sensitive(true);
            for r in rows {
                before.set(r.id);
                let mode = modes(&c).get(r.mode).copied().unwrap_or("—");
                let card = Panel::new(Vertical, 10);
                card.add_css_class("card");
                let button = crate::ui::button(&format!("Run #{:03}   ·   {mode}    ›", r.id));
                button.add_css_class("tool");
                card.append(&button);
                let pair = Panel::new(Horizontal, 10);
                pair.set_homogeneous(true);
                for (v, name) in [
                    (format!("{:.1}", r.wpm), "WPM"),
                    (format!("{:.1}%", r.accuracy * 100.), "Accuracy"),
                ] {
                    pair.append(&crate::statistics::metric(&v, name));
                }
                card.append(&pair);
                let errors = r.errors.map_or("—".into(), |n| n.to_string());
                card.append(&label(
                    &format!(
                        "{errors} errors   ·   {:.1} s   ·   {}",
                        r.seconds,
                        if r.ru { "RU" } else { "EN" }
                    ),
                    "dim",
                ));
                card.append(&label(&r.date, "dim"));
                let details = Panel::new(Vertical, 8);
                card.append(&details);
                list.append(&card);
                let parent = details.downgrade();
                let c = c.clone();
                button.connect_clicked(move |btn| {
                    if let Some(w) = parent.upgrade()
                        && w.first_child().is_some()
                    {
                        w.set_visible(!w.is_visible());
                        return;
                    }
                    let (parent, c, btn, id) = (parent.clone(), c.clone(), btn.clone(), r.id);
                    btn.set_sensitive(false);
                    glib::spawn_future_local(async move {
                        let result = gtk::gio::spawn_blocking(move || {
                            db::open(&dir("DATA").join("octotype.db"), false)
                                .and_then(|db| db::run(&db, id))
                        })
                        .await;
                        btn.set_sensitive(true);
                        if let Some(w) = parent.upgrade().filter(|w| w.is_visible()) {
                            match result {
                                Ok(Ok(run)) => detail(&w, &c, &run),
                                _ => btn.set_label(
                                    c.t("Ошибка чтения · повторить", "Read failed · retry"),
                                ),
                            }
                        }
                    });
                });
            }
        });
    });
    more.emit_clicked();
}
