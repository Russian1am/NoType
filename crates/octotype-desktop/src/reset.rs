use crate::{
    Practice,
    ui::{button, label},
};
use gtk::prelude::*;
use std::rc::Rc;
const PHRASE: &str = "Я подтверждаю сброс статистики";
fn exact(s: &str) -> bool {
    s == PHRASE
}
pub fn controls(parent: &gtk::Box, p: &Rc<Practice>) {
    let open = button("Reset statistics…");
    open.add_css_class("danger");
    parent.append(&open);
    let body = gtk::Box::new(gtk::Orientation::Vertical, 8);
    body.set_visible(false);
    parent.append(&body);
    let weak = body.downgrade();
    open.connect_clicked(move |_| {
        if let Some(body) = weak.upgrade() {
            body.set_visible(true)
        }
    });
    let warning = label(
        "Delete all runs, progress, key statistics and review history for every language? This cannot be undone.",
        "warning",
    );
    warning.set_wrap(true);
    body.append(&warning);
    body.append(&label(
        "Settings, dictionaries and calibration will be kept.",
        "dim",
    ));
    let confirm = button("Yes, continue");
    body.append(&confirm);
    let prompt = label(PHRASE, "tag");
    prompt.set_selectable(true);
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("Type the phrase exactly"));
    let erase = button("Reset statistics");
    erase.add_css_class("danger");
    erase.set_sensitive(false);
    for w in [
        prompt.upcast_ref::<gtk::Widget>(),
        entry.upcast_ref(),
        erase.upcast_ref(),
    ] {
        w.set_visible(false);
        body.append(w);
    }
    let input = entry.clone();
    let action = erase.clone();
    confirm.connect_clicked(move |b| {
        b.set_visible(false);
        prompt.set_visible(true);
        input.set_visible(true);
        action.set_visible(true);
        input.grab_focus();
    });
    let b = erase.downgrade();
    entry.connect_changed(move |e| {
        if let Some(b) = b.upgrade() {
            b.set_sensitive(exact(&e.text()));
        }
    });
    let cancel = button("Cancel");
    let weak = Rc::downgrade(p);
    cancel.connect_clicked(move |_| {
        if let Some(p) = weak.upgrade() {
            p.close_panel()
        }
    });
    body.append(&cancel);
    let weak = Rc::downgrade(p);
    erase.connect_clicked(move |_| {
        if exact(&entry.text())
            && WidgetExt::is_visible(&entry)
            && let Some(p) = weak.upgrade()
        {
            p.close_panel();
            p.prepare(true);
        }
    });
}
#[test]
fn confirmation_requires_exact_text() {
    assert!(exact(PHRASE));
    for wrong in [
        "".into(),
        PHRASE.to_lowercase(),
        format!(" {PHRASE}"),
        format!("{PHRASE} "),
        PHRASE.replace(' ', "  "),
        PHRASE.replace("а", "a"),
    ] {
        assert!(!exact(&wrong));
    }
}
