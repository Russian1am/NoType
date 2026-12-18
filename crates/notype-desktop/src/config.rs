use notype_core::{Mode, adaptive::Weights, full::FullText};
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u32)]
pub enum Scroll {
    Line,
    Code,
    #[default]
    Static,
    Sentence,
}
pub const SCROLLS: [Scroll; 4] = [Scroll::Line, Scroll::Code, Scroll::Static, Scroll::Sentence];
use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
pub type Colors = std::collections::BTreeMap<String, String>;
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub theme: usize,
    pub colors: Colors,
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct DisplayOptions {
    pub scroll: Scroll,
    pub shape: u32,
    pub thickness: u8,
    pub opacity: u8,
    pub blink: bool,
    pub speed: u8,
    pub half: bool,
    pub visible: u8,
    pub pixels: u8,
}
impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            scroll: Scroll::Static,
            shape: 0,
            thickness: 2,
            opacity: 100,
            blink: false,
            speed: 5,
            half: false,
            visible: 5,
            pixels: 6,
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub struct Rules {
    pub mode: usize,
    pub ru: bool,
    pub words: usize,
    pub seconds: u32,
    pub vocabulary: usize,
    pub punctuation: bool,
    #[serde(default)]
    pub capitals: bool,
    #[serde(default)]
    pub full: FullText,
}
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
    #[serde(default)]
    pub capitals: bool,
    #[serde(default)]
    pub full: FullText,
    pub remember_free: bool,
    pub colors: Colors,
    pub profiles: Vec<Profile>,
    pub active: Option<usize>,
    pub display: DisplayOptions,
    pub unfinished: Option<Rules>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            ru: true,
            english: true,
            theme: 5,
            font: "Monospace 25".into(),
            good: String::new(),
            bad: String::new(),
            keyboard: false,
            metrics: true,
            smooth: true,
            full_sync: false,
            raw_days: 30,
            weights: Weights::default(),
            seed: 8731,
            mode: Mode::Practice as usize,
            words: 25,
            seconds: 0,
            vocabulary: 12000,
            punctuation: false,
            capitals: false,
            full: FullText::default(),
            remember_free: false,
            colors: Default::default(),
            display: Default::default(),
            profiles: Vec::new(),
            active: None,
            unfinished: None,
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
        .join("notype")
}
/// One GUI owns the resume slot, even across language/profile changes.
/// Keep the descriptor open. Never unlink the inode while another process
/// might be acquiring the lock. The kernel releases it on crash or exit.
pub fn lock_training() -> crate::Result<fs::File> {
    let data = dir("DATA");
    fs::create_dir_all(&data)?;
    let file = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data.join("training.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(fs::TryLockError::WouldBlock) => {
            Err("NoType is already running with this database. Use the existing window.".into())
        }
        Err(fs::TryLockError::Error(e)) => Err(e.into()),
    }
}

impl Config {
    pub fn load() -> crate::Result<Self> {
        for kind in ["DATA", "CONFIG", "STATE", "CACHE"] {
            fs::create_dir_all(dir(kind))?
        }
        let path = dir("CONFIG").join("config.toml");
        if TEMP.get().is_none() {
            migrate(&path)?;
        }
        if !path.exists() {
            let c = Self::default();
            c.save()?;
            return Ok(c);
        }
        let mut c: Self = toml::from_str(&fs::read_to_string(path)?)?;
        c.english = true;
        c.mode = c.mode.min(Mode::Weak as usize);
        c.words = c.words.clamp(1, 300);
        c.seconds = c.seconds.min(300);
        c.vocabulary = c.vocabulary.clamp(200, 25000);
        c.full.normalize();
        c.theme = c.theme.min(8);
        c.active = c.active.filter(|&i| i < c.profiles.len());
        for profile in &mut c.profiles {
            profile.theme = profile.theme.min(8);
        }
        let d = &mut c.display;
        d.visible = d.visible.clamp(1, 100);
        d.pixels = d.pixels.clamp(3, 12);
        d.thickness = d.thickness.clamp(1, 8);
        d.opacity = d.opacity.clamp(5, 100);
        d.speed = d.speed.clamp(1, 10);
        d.shape = d.shape.min(3);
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
        self.seconds > 0 && matches!(notype_core::MODES[self.mode], Mode::Adaptive | Mode::Exam)
    }
    pub fn rules(&self) -> Rules {
        Rules {
            mode: self.mode,
            ru: self.ru,
            words: self.words,
            seconds: self.seconds,
            vocabulary: self.vocabulary,
            punctuation: self.punctuation,
            capitals: self.capitals,
            full: self.full,
        }
    }
    pub fn set_rules(&mut self, r: Rules) {
        self.mode = r.mode.min(Mode::Weak as usize);
        self.ru = r.ru;
        self.words = r.words.clamp(1, 300);
        self.seconds = r.seconds.min(300);
        self.vocabulary = r.vocabulary.clamp(200, 25000);
        self.punctuation = r.punctuation;
        self.capitals = r.capitals;
        self.full = r.full;
        self.full.normalize();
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
    let path = env::temp_dir().join(format!("notype-{}-{}", std::process::id(), crate::now()));
    fs::create_dir(&path)?;
    TEMP.set(path).expect("only one benchmark");
    Ok(Sandbox)
}

// Publish a complete copy on the same filesystem without replacing a newer installation.
fn migrate(path: &std::path::Path) -> crate::Result<()> {
    let old = |kind| dir(kind).with_file_name("vektortype");
    let data = dir("DATA");
    let database = data.join("notype.db");
    let source = old("DATA").join("vektortype.db");
    if !database.exists() && source.is_file() {
        let tmp = data.join(format!("import-{}.db", std::process::id()));
        notype_storage::copy_legacy(&source, &tmp)?;
        let result = fs::hard_link(&tmp, &database);
        fs::remove_file(tmp)?;
        result?;
    }
    let source = old("CONFIG").join("config.toml");
    if !path.exists() && source.is_file() {
        let tmp = path.with_extension(format!("{}.import", std::process::id()));
        fs::copy(source, &tmp)?;
        let result = fs::hard_link(&tmp, path);
        fs::remove_file(tmp)?;
        result?;
    }
    Ok(())
}

#[test]
fn legacy_config_keeps_rules_and_defaults_for_display_and_full_text() {
    let c: Config = toml::from_str(
        r#"
ru = false
vocabulary = 12000
[display]
half = true
visible = 7
[unfinished]
mode = 12
ru = true
words = 50
seconds = 0
vocabulary = 1000
punctuation = true
"#,
    )
    .unwrap();
    assert!(c.display.half);
    assert_eq!(c.display.visible, 7);
    assert_eq!(c.display.scroll, Scroll::Static);
    assert_eq!(c.unfinished.unwrap().full, FullText::default());
    let mut next = c.clone();
    next.full.toggle(2);
    next.display.scroll = Scroll::Sentence;
    let loaded: Config = toml::from_str(&toml::to_string(&next).unwrap()).unwrap();
    assert_eq!(loaded.rules(), next.rules());
    assert_eq!(loaded.display, next.display);
}
