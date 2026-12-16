use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
use vektortype_core::adaptive::Weights;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub ru: bool,
    pub english: bool,
    pub theme: usize,
    pub font: String,
    pub good: String,
    pub bad: String,
    pub keyboard: bool,
    pub metrics: bool,
    pub smooth: bool,
    pub full_sync: bool,
    pub raw_days: u32,
    pub weights: Weights,
    pub seed: u64,
    pub mode: usize,
    pub words: usize,
    pub seconds: u32,
    pub vocabulary: usize,
    pub punctuation: bool,
    pub remember_free: bool,
    pub colors: std::collections::BTreeMap<String, String>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            ru: true,
            english: false,
            theme: 0,
            font: "Monospace 25".into(),
            good: String::new(),
            bad: String::new(),
            keyboard: false,
            metrics: true,
            smooth: false,
            full_sync: false,
            raw_days: 30,
            weights: Weights::default(),
            seed: 8731,
            mode: 0,
            words: 25,
            seconds: 0,
            vocabulary: 12000,
            punctuation: false,
            remember_free: false,
            colors: Default::default(),
        }
    }
}
pub fn dir(kind: &str) -> PathBuf {
    if let Some(tmp) = TEMP.get() {
        return tmp.join(kind);
    }
    let home = PathBuf::from(env::var_os("HOME").expect("HOME"));
    env::var_os(format!("XDG_{kind}_HOME"))
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| {
            home.join(match kind {
                "DATA" => ".local/share",
                "CONFIG" => ".config",
                "STATE" => ".local/state",
                _ => ".cache",
            })
        })
        .join("vektortype")
}
impl Config {
    pub fn load() -> crate::Result<Self> {
        for kind in ["DATA", "CONFIG", "STATE", "CACHE"] {
            fs::create_dir_all(dir(kind))?
        }
        let path = dir("CONFIG").join("config.toml");
        if !path.exists() {
            let c = Self::default();
            c.save()?;
            return Ok(c);
        }
        let mut c: Self = toml::from_str(&fs::read_to_string(path)?)?;
        c.mode = c.mode.min(12);
        c.words = c.words.clamp(1, 300);
        c.seconds = c.seconds.min(300);
        c.vocabulary = c.vocabulary.clamp(200, 12000);
        c.theme = c.theme.min(2);
        Ok(c)
    }
    pub fn save(&self) -> crate::Result<()> {
        let d = dir("CONFIG");
        let tmp = d.join(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, toml::to_string_pretty(self)?)?;
        fs::rename(tmp, d.join("config.toml"))?;
        Ok(())
    }
    pub fn t<'a>(&self, ru: &'a str, en: &'a str) -> &'a str {
        if self.english { en } else { ru }
    }
    pub fn timed(&self) -> bool {
        self.seconds > 0 && self.mode == 0
    }
    pub fn same_lesson(&self, b: &Self) -> bool {
        (
            self.mode,
            self.ru,
            self.words,
            self.seconds,
            self.vocabulary,
            self.punctuation,
        ) == (
            b.mode,
            b.ru,
            b.words,
            b.seconds,
            b.vocabulary,
            b.punctuation,
        )
    }
    pub fn profile(&self) -> u8 {
        self.ru as u8 + 2 * (self.mode == 10) as u8
    }
}

static TEMP: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
pub struct Sandbox;
impl Drop for Sandbox {
    fn drop(&mut self) {
        if let Some(path) = TEMP.get() {
            let _ = fs::remove_dir_all(path);
        }
    }
}
pub fn isolate() -> crate::Result<Sandbox> {
    let path = env::temp_dir().join(format!(
        "vektortype-{}-{}",
        std::process::id(),
        crate::now()
    ));
    fs::create_dir(&path)?;
    TEMP.set(path).expect("only one benchmark");
    Ok(Sandbox)
}
