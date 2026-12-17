use crate::{
    Result,
    config::{Config, dir},
    now,
};
use notype_core::{adaptive::Selector, corpus::Corpus, learner::Model, typing::Session, *};
pub fn corpus(ru: bool) -> Corpus {
    let file = if ru { "ru.vtc" } else { "en.vtc" };
    let local = std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name("corpus"));
    std::iter::once(dir("DATA").join("corpus"))
        .chain(local)
        .chain([std::path::PathBuf::from("assets/corpus/compiled")])
        .find_map(|p| Corpus::open(&p.join(file), ru).filter(|c| c.word(0).is_some()))
        .unwrap_or_else(|| Corpus::builtin(ru))
}
pub fn selector(c: &Config, m: &Model) -> Selector {
    let mut sel = Selector::new(
        corpus(c.ru),
        c.seed ^ m.skills().values().map(|s| s.n as u64).sum::<u64>(),
    );
    sel.mode = MODES[c.mode];
    sel.weights = c.weights;
    sel.limit = c.vocabulary;
    if sel.mode == Mode::Learn {
        let keys = positions(c.ru);
        let order = if c.ru {
            "столенкирвампудьязыхбгчйшжюцщэфъё"
        } else {
            "estonaihrlducmfwypvbgkjqxz"
        };
        let count = order
            .chars()
            .take_while(|&x| {
                m.skills()
                    .get(&(code(x) as u32))
                    .is_some_and(|s| s.n >= 10 && s.risk() < 0.03 && s.var.sqrt() < s.mean * 0.5)
            })
            .count();
        sel.allowed = order
            .chars()
            .take(count + 8)
            .fold(0, |mask, x| mask | 1 << keys[code(x) as usize]);
    }
    sel
}
fn passage(ru: bool, test: bool, id: usize) -> Result<String> {
    let (subject, action, place) = match (ru, test) {
        (true, true) => (
            [
                "Рыбак",
                "Мастер",
                "Художник",
                "Музыкант",
                "Капитан",
                "Студент",
            ],
            [
                "нашёл письмо",
                "оставил записку",
                "забыл блокнот",
                "прочитал рассказ",
                "заметил птицу",
                "увидел друга",
            ],
            [
                "на причале.",
                "у озера.",
                "на вокзале.",
                "рядом с домом.",
                "в парке.",
                "возле моста.",
            ],
        ),
        (true, false) => (
            ["Анна", "Ольга", "Нина", "Вера", "Лена", "Катя"],
            [
                "закрыла окно",
                "зажгла свечу",
                "поставила чайник",
                "включила свет",
                "открыла книгу",
                "позвала гостей",
            ],
            [
                "перед закатом.",
                "рано утром.",
                "в тишине.",
                "после ужина.",
                "перед рассветом.",
                "в конце дня.",
            ],
        ),
        (false, true) => (
            [
                "The sailor",
                "A musician",
                "The baker",
                "A student",
                "The painter",
                "A writer",
            ],
            [
                "found a letter",
                "left a note",
                "read the news",
                "met a friend",
                "saw a bird",
                "lost a pencil",
            ],
            [
                "at the station.",
                "by the lake.",
                "in the garden.",
                "near the bridge.",
                "on the pier.",
                "in the park.",
            ],
        ),
        (false, false) => (
            ["Alice", "Ivy", "Nora", "Mary", "James", "Nick"],
            [
                "closed the window",
                "lit a candle",
                "made some tea",
                "opened a book",
                "called a friend",
                "turned on the light",
            ],
            [
                "before sunset.",
                "early in the morning.",
                "in silence.",
                "after dinner.",
                "before dawn.",
                "at the end of the day.",
            ],
        ),
    };
    if id >= 216 {
        return Err("216 / 216 · Нет новых текстов / No unused passages".into());
    }
    let n = id * 43 % 216;
    Ok(format!(
        "{} {} {}",
        subject[n % 6],
        action[n / 6 % 6],
        place[n / 36]
    ))
}
fn join_words<'a>(c: &Config, words: impl Iterator<Item = &'a str>, capacity: usize) -> String {
    let punctuation = c.punctuation && MODES[c.mode] == Mode::Adaptive;
    let mut text = String::with_capacity(capacity);
    for (i, word) in words.enumerate() {
        if i > 0 {
            text.push(' ');
        }
        text.push_str(word);
        if punctuation {
            match i % 7 {
                2 => text.push(','),
                6 => text.push('.'),
                _ => (),
            }
        }
    }
    text
}

pub fn punctuate(c: &Config, words: String) -> String {
    if c.punctuation && MODES[c.mode] == Mode::Adaptive {
        join_words(c, words.split_whitespace(), words.len())
    } else {
        words
    }
}
pub const EXHAUSTED: &str = "216 / 216 · No unused passages, switched to words";
pub fn create(
    c: &mut Config,
    m: Model,
    sel: &mut Selector,
    reserve: &str,
    free: &str,
    mut reserve_passage: impl FnMut(u8, &'static str) -> Result<usize>,
) -> Result<Session> {
    let mode = MODES[c.mode];
    let text = match mode {
        Mode::Full => c.full.generate(c.ru, &mut sel.seed),
        Mode::Free => join_words(c, free.split_whitespace(), free.len()),
        Mode::Code | Mode::Numbers => {
            let snippets = if mode == Mode::Code {
                [
                    "fn main() { let n = 42; println!(\"{}\", n); }",
                    "def square(x): return x ** 2",
                    "SELECT id, name FROM books WHERE year >= 2020;",
                    "const sum = (a, b) => a + b;",
                    "if let Some(x) = v.get(0) { return *x; }",
                ]
            } else {
                [
                    "12:45 + 37% = 0.42 (15/03) 890-61, 73!",
                    "18.06.2025, 08:00 + 15 = 08:15",
                    "34% + 57% = 91% (09:32)",
                    "128 / 4 = 32, 256 / 8 = 32",
                    "45-72-90, 8 (902) 123-45-67",
                ]
            };
            sel.seed = sel.seed.wrapping_add(1);
            snippets[sel.seed as usize % snippets.len()].to_owned()
        }
        Mode::Benchmark | Mode::Transfer => {
            let id = reserve_passage(
                c.profile(),
                if mode == Mode::Benchmark {
                    "test"
                } else {
                    "transfer"
                },
            )?;
            if id >= 216 {
                // Never reuse a test passage, even when automatically advancing.
                c.mode = 0;
                *sel = selector(c, &m);
                return create(c, m, sel, "", free, reserve_passage);
            }
            passage(c.ru, mode == Mode::Benchmark, id)?
        }
        _ => {
            let count: usize = if mode == Mode::Drill {
                7
            } else if c.timed() {
                50
            } else {
                c.words
            };
            let saved = reserve.split_whitespace().take(count);
            let rest = sel.block(&m, now(), count - saved.clone().count());
            if reserve.is_empty() {
                punctuate(c, rest)
            } else {
                join_words(
                    c,
                    saved.chain(rest.split_whitespace()),
                    reserve.len() + rest.len() + 1,
                )
            }
        }
    };
    if text.is_empty() {
        return Err("Нет доступного текста / No available text".into());
    }
    let mut s = Session::new(&text, c.ru, m);
    s.train = !matches!(mode, Mode::Benchmark | Mode::Free);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unseen_banks() {
        for ru in [false, true] {
            let mut texts = std::collections::HashSet::new();
            for test in [false, true] {
                for id in 0..216 {
                    assert!(texts.insert(passage(ru, test, id).unwrap()))
                }
            }
            assert!(passage(ru, true, 216).is_err())
        }
    }
    #[test]
    fn generate_each_mode() {
        let _guard = crate::config::isolate().unwrap();
        for ru in [false, true] {
            for (mode, variant) in MODES.iter().enumerate() {
                let mut c = Config {
                    ru: ru && mode != 7,
                    mode,
                    ..Default::default()
                };
                std::fs::create_dir_all(dir("DATA")).unwrap();
                let m = Model::default();
                let mut sel = selector(&c, &m);
                let s = create(&mut c, m, &mut sel, "", "Hello, мир!", |_, name| {
                    assert_eq!(
                        name,
                        if variant == &Mode::Benchmark {
                            "test"
                        } else {
                            "transfer"
                        }
                    );
                    Ok(0)
                })
                .unwrap();
                assert!(!s.target.is_empty());
                assert_eq!(s.train, !matches!(variant, Mode::Free | Mode::Benchmark));
                if mode == 9 {
                    assert!(
                        s.target
                            .iter()
                            .all(|&x| x == ' '
                                || if ru { "столенки" } else { "estonaih" }.contains(x))
                    )
                }
            }
        }
    }
}

#[test]
fn reserve_limit_punctuation_and_unicode_spaces() {
    let mut c = Config {
        punctuation: true,
        words: 7,
        ..Config::default()
    };
    let m = Model::default();
    let mut sel = selector(&c, &m);
    let seed = sel.seed;
    let s = create(
        &mut c,
        m,
        &mut sel,
        " ёж  и кит сон раз два три лишнее ",
        "",
        |_, _| unreachable!(),
    )
    .unwrap();
    assert_eq!(
        s.target.iter().collect::<String>(),
        "ёж и кит, сон раз два три."
    );
    assert_eq!(seed, sel.seed);
    c.mode = Mode::Free as usize;
    let s = create(
        &mut c,
        s.model,
        &mut sel,
        "",
        " A\u{2003}е\u{301}  🦀 ",
        |_, _| unreachable!(),
    )
    .unwrap();
    assert_eq!(s.target.iter().collect::<String>(), "A е\u{301} 🦀");
}
