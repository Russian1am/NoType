use super::*;
use std::collections::HashMap;

#[derive(Default, Copy, Clone, Debug)]
pub struct Sample {
    pub n: u64,
    pub errors: u64,
    pub us: u64,
}
impl Sample {
    pub fn ms(self) -> f64 {
        self.us as f64 / self.n.max(1) as f64 / 1000.
    }
    pub fn rate(self) -> f64 {
        self.errors as f64 / self.n.max(1) as f64
    }
}
pub(super) fn save(tx: &Connection, b: &Batch) -> Result<()> {
    if !matches!(
        b.mode,
        Mode::Practice | Mode::Weak | Mode::Exam | Mode::Rhythm | Mode::Race
    ) {
        return Ok(());
    }
    let mut totals = HashMap::<u32, Sample>::new();
    for e in &b.events {
        let t = e.sample;
        if t.gram == 0 || t.intervals[0] == 0 {
            continue;
        }
        for len in 1..=4 {
            if t.gram >> (8 * (len - 1)) == 0 {
                break;
            }
            let id = t.gram & (u32::MAX >> (8 * (4 - len)));
            let s = totals.entry(id).or_default();
            s.n += 1;
            s.errors += u64::from(t.errors & ((1 << len) - 1) != 0);
            let intervals = &t.intervals[..(len - 1).max(1)];
            s.us += u64::from(intervals.iter().sum::<u32>()) / intervals.len() as u64;
        }
    }
    let mut write=tx.prepare_cached("INSERT INTO transitions VALUES(?,?,?,?,?)
        ON CONFLICT(profile,gram) DO UPDATE SET n=n+excluded.n, errors=errors+excluded.errors, us=us+excluded.us")?;
    for (gram, s) in totals {
        write.execute(params![b.profile, gram, s.n, s.errors, s.us])?;
    }
    // Bound longer sequences and amortize pruning. Single keys and pairs
    // already have a fixed alphabet. Keep the most frequent long sequences.
    if b.finish || b.m.attempts / 256 != b.m.attempts.saturating_sub(b.events.len() as u32) / 256 {
        let count: usize = tx.query_row(
            "SELECT count(*) FROM transitions WHERE profile=? AND gram>65535",
            [b.profile],
            |r| r.get(0),
        )?;
        if count > 9000 {
            tx.execute("DELETE FROM transitions WHERE profile=? AND gram IN
            (SELECT gram FROM transitions WHERE profile=? AND gram>65535 ORDER BY n DESC,gram LIMIT -1 OFFSET 8192)",params![b.profile,b.profile])?;
        }
    }
    Ok(())
}
#[derive(Default)]
pub struct Report {
    pub coach: Option<octotype_core::rhythm::Coach>,
    pub exams: u64,
    pub performance: [Option<f64>; 5],
    pub keys: HashMap<u32, Sample>,
    pub times: HashMap<u32, Sample>,
    pub worst: [Vec<(u32, Sample)>; 2],
    pub baseline: f64,
}
pub fn report(db: &Connection, p: u8) -> Result<Report> {
    let mut out = Report {
        coach: coach(db, p)?,
        ..Report::default()
    };
    (out.exams, out.performance) = db.query_row(
        "SELECT count(*),max(net),avg(net),min(net),
        avg(CASE WHEN json_valid(mistakes) THEN json_array_length(mistakes) END),avg(accuracy)*100
        FROM sessions LEFT JOIN run_details ON session=id
        WHERE profile=? AND mode=? AND done=1 AND us>0",
        params![p, Mode::Exam as usize],
        |r| {
            Ok((
                r.get(0)?,
                [r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?],
            ))
        },
    )?;
    let mut q =
        db.prepare("SELECT gram,n,errors FROM skill_states WHERE profile=? AND gram<256")?;
    let mut rows = q.query([p])?;
    while let Some(r) = rows.next()? {
        out.keys.insert(
            r.get(0)?,
            Sample {
                n: r.get(1)?,
                errors: r.get(2)?,
                us: 0,
            },
        );
    }
    let mut q = db.prepare(
        "SELECT gram,n,errors,us FROM transitions WHERE profile=? AND (gram<256 OR n>=5)",
    )?;
    let mut rows = q.query([p])?;
    let mut base = Sample::default();
    while let Some(r) = rows.next()? {
        let gram: u32 = r.get(0)?;
        let s = Sample {
            n: r.get(1)?,
            errors: r.get(2)?,
            us: r.get(3)?,
        };
        if gram < 256 {
            out.times.insert(gram, s);
            base.n += s.n;
            base.us += s.us;
        } else {
            out.worst[usize::from(gram > 65535)].push((gram, s));
        }
    }
    if base.n >= 20 {
        out.baseline = base.ms();
    }
    for list in &mut out.worst {
        if out.baseline == 0. {
            list.clear();
            continue;
        }
        let score = |&(id, s): &(u32, Sample)| {
            let len = (id.ilog2() / 8 + 1) as f64;
            let risk = 1. - (1. - s.rate()).powf(1. / len);
            ((s.ms() / out.baseline - 1.).max(0.) + 3. * risk) * s.n as f64 / (s.n + 8) as f64
        };
        list.retain(|item| score(item) > 0.);
        list.sort_by(|a, b| score(b).total_cmp(&score(a)));
        list.truncate(6);
    }
    Ok(out)
}
