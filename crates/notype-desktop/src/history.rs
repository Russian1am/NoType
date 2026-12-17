use crate::{
    config::{Config, dir},
    ui::{label, modal, modes},
};
use gtk::{glib, prelude::*};
use notype_storage::{self as db, Run};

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

fn detail(parent: &gtk::Window, c: &Config, r: &Run) {
    let (win, body) = modal(parent, &r.date);
    let mode = modes(c).get(r.mode).copied().unwrap_or("—");
    let lang = if r.ru { "RU" } else { "EN" };
    body.append(&label(
        &format!("{mode}   ·   {lang}   ·   {:.2} s", r.seconds),
        "tag",
    ));
    body.append(&label(
        &format!(
            "{:.1} WPM     {:.1} CPM     {:.1}%     {} {}",
            r.wpm,
            r.cpm,
            r.accuracy * 100.,
            r.correct,
            c.t("верно", "correct")
        ),
        "number",
    ));
    if let Some(d) = &r.details {
        let p = &d.parameters;
        let mut params = format!("{} {}", d.mistakes.len(), c.t("ошибок", "errors"));
        if r.mode == 0 {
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
            let parts = notype_core::full::PARTS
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
                .chunks(d.speed.len().div_ceil(45))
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
    win.present();
}

pub fn show(parent: &gtk::Window, c: &Config) {
    let (win, body) = modal(parent, c.t("Забеги", "Runs"));
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .min_content_height(370)
        .vexpand(true)
        .build();
    body.append(&scroll);
    let more = crate::ui::button(c.t("Ещё", "More"));
    body.append(&more);
    let before = std::rc::Rc::new(std::cell::Cell::new(i64::MAX));
    let parent = win.downgrade();
    let cfg = std::rc::Rc::new(c.clone());
    more.connect_clicked(move |btn| {
        btn.set_sensitive(false);
        let id = before.get();
        let (before, parent, c, list, btn) = (
            before.clone(),
            parent.clone(),
            cfg.clone(),
            list.clone(),
            btn.clone(),
        );
        glib::spawn_future_local(async move {
            let result = gtk::gio::spawn_blocking(move || {
                db::open(&dir("DATA").join("notype.db"), false)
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
                let button = crate::ui::button(&format!(
                    "{}   ·   {mode}   ·   {:.1} WPM   ·   {:.1}%   ›",
                    r.date,
                    r.wpm,
                    r.accuracy * 100.
                ));
                button.add_css_class("tool");
                let (parent, c) = (parent.clone(), c.clone());
                button.connect_clicked(move |btn| {
                    let (parent, c, btn, id) = (parent.clone(), c.clone(), btn.clone(), r.id);
                    btn.set_sensitive(false);
                    glib::spawn_future_local(async move {
                        let result = gtk::gio::spawn_blocking(move || {
                            db::open(&dir("DATA").join("notype.db"), false)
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
                list.append(&button);
            }
        });
    });
    more.emit_clicked();
    win.present();
}
