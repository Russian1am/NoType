use octotype_core::typing::Session;
use rusqlite::{Connection, Result, params};

#[derive(Default, serde::Serialize, serde::Deserialize, Debug)]
#[serde(default)]
pub struct Parameters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race: Option<octotype_core::race::Result>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rhythm: Option<octotype_core::rhythm::Outcome>,
    pub words: usize,
    pub seconds: u32,
    pub vocabulary: usize,
    pub punctuation: bool,
    pub visible: Option<usize>,
    pub pixels: u8,
    pub full: Option<octotype_core::full::FullText>,
}

pub struct Details {
    pub target: Option<String>,
    pub mistakes: Vec<usize>,
    pub parameters: Parameters,
    pub speed: Vec<f64>,
}
impl Details {
    pub fn capture(s: &Session, include_text: bool) -> Self {
        Self {
            target: include_text.then(|| s.target.iter().collect()),
            mistakes: s
                .typed
                .iter()
                .zip(&s.target)
                .enumerate()
                .filter_map(|(i, (a, b))| (a != b).then_some(i))
                .collect(),
            parameters: Parameters::default(),
            speed: s.speed.clone(),
        }
    }
    pub(super) fn insert(&self, tx: &Connection, id: i64) -> Result<()> {
        fn json(value: &impl serde::Serialize) -> Result<String> {
            serde_json::to_string(value)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
        }
        tx.execute(
            "INSERT INTO run_details VALUES(?,?,?,?,?)",
            params![
                id,
                self.target,
                json(&self.mistakes)?,
                json(&self.parameters)?,
                json(&self.speed)?
            ],
        )?;
        Ok(())
    }
}
pub struct Run {
    pub id: i64,
    pub date: String,
    pub mode: usize,
    pub ru: bool,
    pub wpm: f64,
    pub cpm: f64,
    pub accuracy: f64,
    pub seconds: f64,
    pub correct: u32,
    pub details: Option<Details>,
}
/// Fetch only card fields. SQLite counts mistakes without loading the text.
pub struct Summary {
    pub ru: bool,
    pub seconds: f64,
    pub errors: Option<u32>,
    pub id: i64,
    pub date: String,
    pub mode: usize,
    pub wpm: f64,
    pub accuracy: f64,
}

pub fn summaries(db: &Connection, before: i64) -> Result<Vec<Summary>> {
    let mut query = db.prepare(
        "SELECT id, datetime(started,'unixepoch','localtime'), mode, net, accuracy, us, (SELECT CASE WHEN json_valid(parameters) AND json_extract(parameters,'$.race.errors') IS NOT NULL THEN json_extract(parameters,'$.race.errors') WHEN json_valid(parameters) AND json_extract(parameters,'$.rhythm.errors') IS NOT NULL THEN json_extract(parameters,'$.rhythm.errors') WHEN json_valid(mistakes) THEN json_array_length(mistakes) END FROM run_details WHERE session=id),profile%2
         FROM sessions WHERE done=1 AND id<? ORDER BY id DESC LIMIT 30",
    )?;
    query
        .query_map([before], |r| {
            Ok(Summary {
                id: r.get(0)?,
                date: r.get(1)?,
                mode: r.get(2)?,
                wpm: r.get(3)?,
                accuracy: r.get(4)?,
                seconds: r.get::<_, u64>(5)? as f64 / 1e6,
                errors: r.get(6)?,
                ru: r.get(7)?,
            })
        })?
        .collect()
}

const WITH_DETAILS: &str = "SELECT id,datetime(started,'unixepoch','localtime'),mode,profile,
    net,cpm,accuracy,us,chars,target,mistakes,parameters,speed
    FROM sessions LEFT JOIN run_details ON session=id WHERE done=1";

fn read_run(r: &rusqlite::Row<'_>) -> Result<Run> {
    let details = if let Some(errors) = r.get::<_, Option<String>>(10)? {
        Some(Details {
            target: r.get(9)?,
            mistakes: serde_json::from_str(&errors).unwrap_or_default(),
            parameters: serde_json::from_str(&r.get::<_, String>(11)?).unwrap_or_default(),
            speed: serde_json::from_str(&r.get::<_, String>(12)?).unwrap_or_default(),
        })
    } else {
        None
    };
    Ok(Run {
        id: r.get(0)?,
        date: r.get(1)?,
        mode: r.get(2)?,
        ru: r.get::<_, u8>(3)? % 2 == 1,
        wpm: r.get(4)?,
        cpm: r.get(5)?,
        accuracy: r.get(6)?,
        seconds: r.get::<_, u64>(7)? as f64 / 1e6,
        correct: r.get(8)?,
        details,
    })
}

pub fn run(db: &Connection, id: i64) -> Result<Run> {
    db.query_row(&format!("{WITH_DETAILS} AND id=?"), [id], read_run)
}

pub fn runs(db: &Connection, before: i64) -> Result<Vec<Run>> {
    let mut query = db.prepare(&format!(
        "{WITH_DETAILS} AND id<? ORDER BY id DESC LIMIT 30"
    ))?;
    query.query_map([before], read_run)?.collect()
}
