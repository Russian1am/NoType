use super::*;
const RANKS: [(f64, &str, &str); 7] = [
    (0., "🐌", "Snail"),
    (20., "🐢", "Turtle"),
    (40., "🐇", "Rabbit"),
    (60., "🦊", "Fox"),
    (80., "🐺", "Wolf"),
    (100., "🐅", "Tiger"),
    (120., "🐆", "Cheetah"),
];
fn rank(wpm: f64) -> usize {
    RANKS.partition_point(|r| r.0 <= wpm).saturating_sub(1)
}
pub fn metric(value: &str, name: &str) -> Panel {
    let b = Panel::new(Vertical, 4);
    b.add_css_class("metric");
    b.append(&label(value, "number"));
    b.append(&label(name, "dim"));
    b
}
pub fn heat_key(k: &gtk::Label, ch: char, data: &db::Report, pace: bool) {
    let id = u32::from(code(ch));
    let name = if ch == ' ' {
        "Space".to_owned()
    } else {
        ch.to_uppercase().to_string()
    };
    let s = if pace { &data.times } else { &data.keys }
        .get(&id)
        .copied()
        .unwrap_or_default();
    let enough = s.n >= 5 && (!pace || data.baseline > 0.);
    let (tooltip, index) = if pace {
        if enough {
            let delta = 100. * (s.ms() / data.baseline - 1.);
            (
                format!(
                    "{name}   ·   {:.1} ms   ·   {delta:+.1}%   ·   {} samples",
                    s.ms(),
                    s.n
                ),
                [5., 20., 40.].partition_point(|&x| x < delta),
            )
        } else {
            (
                format!("{name}   ·   {} samples   ·   More data needed", s.n),
                0,
            )
        }
    } else if s.n == 0 {
        (format!("{name}   ·   No attempts"), 0)
    } else {
        let error = s.rate() * 100.;
        (
            format!(
                "{name}   ·   {} attempts   ·   {} errors\n{error:.1}% errors   ·   {:.1}% accuracy",
                s.n,
                s.errors,
                100. - error
            ),
            [2., 5., 10.].partition_point(|&x| x < error),
        )
    };
    k.set_tooltip_text(Some(&tooltip));
    k.add_css_class(if enough {
        ["low", "medium", "raised", "high"][index]
    } else {
        "neutral"
    });
}
fn section(body: &Panel, name: &str) {
    let l = label(name, "section");
    l.set_xalign(0.);
    body.append(&l);
}
fn populate(body: &Panel, ru: bool, data: db::Report) {
    let card = Panel::new(Vertical, 10);
    card.add_css_class("rank");
    section(&card, "Typing Rank");
    if let Some(wpm) = data.performance[1] {
        let i = rank(wpm);
        let (threshold, icon, name) = RANKS[i];
        card.append(&label(
            &format!("{icon}   {name}    ·    {wpm:.1} WPM"),
            "headline",
        ));
        let bar = gtk::ProgressBar::new();
        if let Some(&(next, _, title)) = RANKS.get(i + 1) {
            bar.set_fraction((wpm - threshold) / (next - threshold));
            card.append(&label(
                &format!(
                    "Next   ·   {title} at {next} WPM    ·    {:.0}%",
                    bar.fraction() * 100.
                ),
                "dim",
            ));
        } else {
            bar.set_fraction(1.);
            card.append(&label("Top rank", "tag"));
        }
        card.append(&bar);
    } else {
        card.append(&label("Complete an exam to earn your first rank.", "dim"));
    }
    body.append(&card);
    section(body, "Performance Overview");
    body.append(&label(
        &format!(
            "{} completed exams   ·   {}",
            data.exams,
            if ru { "Russian" } else { "English" }
        ),
        "dim",
    ));
    let grid = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .max_children_per_line(5)
        .min_children_per_line(1)
        .build();
    for (i, title) in [
        "Best WPM",
        "Average WPM",
        "Worst WPM",
        "Average Errors",
        "Average Accuracy",
    ]
    .iter()
    .enumerate()
    {
        let value = data.performance[i].map_or("—".to_owned(), |n| {
            format!("{n:.1}{}", if i == 4 { "%" } else { "" })
        });
        grid.insert(&metric(&value, title), -1);
    }
    body.append(&grid);
    if let Some(c) = &data.coach {
        section(body, "Rhythm");
        let text = label(
            &format!(
                "Calibration {:.1} WPM   ·   Stable {:.1} WPM   ·   Target {:.1} WPM\n{} confirmed increases   ·   {} rollbacks",
                c.baseline.wpm, c.stable, c.target, c.passed, c.failed
            ),
            "dim",
        );
        text.set_wrap(true);
        body.append(&text);
    }
    section(body, "Worst Key Transitions");
    for (title, rows) in ["Bigrams", "Sequences · 3–4 characters"]
        .into_iter()
        .zip(&data.worst)
    {
        let group = Panel::new(Vertical, 6);
        group.add_css_class("card");
        group.append(&label(title, "tag"));
        if rows.is_empty() {
            group.append(&label("No repeated difficulties yet", "dim"));
        }
        for &(id, s) in rows {
            let text = format!(
                "{}     {:.0} ms     {:+.0}% pace delay     {:.1}% errors     ×{}",
                decode(id),
                s.ms(),
                100. * (s.ms() / data.baseline - 1.),
                100. * s.rate(),
                s.n
            );
            let row = label(&text, "run");
            row.set_wrap(true);
            group.append(&row);
        }
        body.append(&group);
    }
    for (pace, name) in [
        (false, "Error Heatmap"),
        (true, "Negative Acceleration Heatmap"),
    ] {
        section(body, name);
        let note = if pace && data.baseline > 0. {
            format!(
                "Personal baseline   ·   {:.1} ms per transition",
                data.baseline
            )
        } else {
            "Neutral keys need more samples".into()
        };
        body.append(&label(&note, "dim"));
        let keyboard = Keyboard::new(ru, Some((&data, pace)));
        let scroll = gtk::ScrolledWindow::builder()
            .child(&keyboard.view)
            .propagate_natural_height(true)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .build();
        body.append(&scroll);
    }
}
pub fn show(body: &Panel, ru: bool, saved: std::sync::mpsc::Receiver<()>) {
    let weak = body.downgrade();
    let status = label("Loading…", "dim");
    body.append(&status);
    glib::spawn_future_local(async move {
        let result = gtk::gio::spawn_blocking(move || {
            saved.recv_timeout(Duration::from_secs(5)).ok()?;
            let mut db = db::open(&dir("DATA").join("octotype.db"), false).ok()?;
            let snapshot = db.transaction().ok()?;
            db::report(&snapshot, ru as u8).ok()
        })
        .await;
        if let Some(body) = weak.upgrade() {
            if let Ok(Some(data)) = result {
                body.remove(&status);
                populate(&body, ru, data);
            } else {
                status.set_text("Unable to read statistics");
            }
        }
    });
}
#[test]
fn thresholds() {
    for (i, (limit, _, _)) in RANKS.iter().enumerate() {
        assert_eq!(rank(*limit), i);
        assert_eq!(rank(limit + 19.99), i);
    }
    assert_eq!(rank(250.), 6);
}
