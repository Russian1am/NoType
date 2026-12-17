//! Offline Full text material. The rows of each .pos file follow PARTS in order.
use serde::{Deserialize, Serialize};
pub const PARTS: [&str; 10] = [
    "Nouns",
    "Verbs",
    "Adjectives",
    "Adverbs",
    "Pronouns",
    "Prepositions",
    "Conjunctions",
    "Numerals",
    "Interjections",
    "Particles",
];
const ALL: u16 = (1 << PARTS.len()) - 1;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct FullText {
    pub parts: u16,
    pub punctuation: bool,
    pub capitals: bool,
    pub digits: bool,
}
impl Default for FullText {
    fn default() -> Self {
        Self {
            parts: ALL,
            punctuation: true,
            capitals: true,
            digits: true,
        }
    }
}
impl FullText {
    pub fn normalize(&mut self) {
        self.parts &= ALL;
        if self.parts == 0 {
            self.parts = ALL;
        }
    }
    pub fn toggle(&mut self, i: usize) {
        if i < PARTS.len() && self.parts != 1 << i {
            self.parts ^= 1 << i;
        }
    }
    pub fn generate(mut self, ru: bool, seed: &mut u64) -> String {
        self.normalize();
        let (plain, numeric, tagged) = if ru {
            (
                include_str!("../../../assets/corpus/full/ru.sentences"),
                include_str!("../../../assets/corpus/full/ru.numbers"),
                include_str!("../../../assets/corpus/full/ru.pos"),
            )
        } else {
            (
                include_str!("../../../assets/corpus/full/en.sentences"),
                include_str!("../../../assets/corpus/full/en.numbers"),
                include_str!("../../../assets/corpus/full/en.pos"),
            )
        };
        let mut pick = |n: usize| {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (*seed >> 32) as usize % n
        };
        if self.parts == ALL {
            // Select complete sentences, never remove a number from a sentence.
            let mut lines: Vec<_> = plain.lines().collect();
            let mut text = Vec::new();
            for i in 0..3 {
                if i == 1 && self.digits {
                    text.push(numeric.lines().nth(pick(numeric.lines().count())).unwrap());
                } else {
                    text.push(lines.swap_remove(pick(lines.len())));
                }
            }
            let mut text = text.join(" ");
            if !self.punctuation {
                text.retain(|c| !c.is_ascii_punctuation());
            }
            if !self.capitals {
                text = text.to_lowercase();
            }
            return text;
        }
        let groups: Vec<Vec<_>> = tagged
            .lines()
            .enumerate()
            .filter(|(i, _)| self.parts & (1 << i) != 0)
            .map(|(_, line)| line.split_whitespace().collect())
            .collect();
        let numbers: Vec<_> = numeric
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .collect();
        let mut text = String::new();
        let mut order: Vec<_> = (0..groups.len()).collect();
        for i in 0..24 {
            if i > 0 {
                text.push(' ');
            }
            if self.digits && i % 12 == 5 {
                text.push_str(numbers[pick(numbers.len())]);
            } else {
                if order.is_empty() {
                    order.extend(0..groups.len());
                }
                let group = &groups[order.swap_remove(pick(order.len()))];
                let word = group[pick(group.len())];
                if self.capitals && i % 8 == 0 {
                    let mut chars = word.chars();
                    text.extend(chars.next().unwrap().to_uppercase());
                    text.push_str(chars.as_str());
                } else {
                    text.push_str(word);
                }
            }
            if self.punctuation {
                match i % 8 {
                    3 => text.push(','),
                    7 => text.push('.'),
                    _ => {}
                }
            }
        }
        text
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switches_and_tagged_vocabulary() {
        for ru in [false, true] {
            let tags = if ru {
                include_str!("../../../assets/corpus/full/ru.pos")
            } else {
                include_str!("../../../assets/corpus/full/en.pos")
            };
            assert_eq!(tags.lines().count(), PARTS.len());
            for i in 0..=PARTS.len() {
                for flags in 0..8 {
                    let f = FullText {
                        parts: if i == PARTS.len() { ALL } else { 1 << i },
                        digits: flags & 1 != 0,
                        capitals: flags & 2 != 0,
                        punctuation: flags & 4 != 0,
                    };
                    let text = f.generate(ru, &mut 42);
                    assert_eq!(text.chars().any(|c| c.is_ascii_digit()), f.digits);
                    assert_eq!(text.chars().any(char::is_uppercase), f.capitals);
                    assert_eq!(
                        text.chars().any(|c| c.is_ascii_punctuation()),
                        f.punctuation
                    );
                    if let Some(line) = tags.lines().nth(i) {
                        for word in text
                            .to_lowercase()
                            .split(|c: char| !c.is_alphabetic())
                            .filter(|x| !x.is_empty())
                        {
                            assert!(line.split_whitespace().any(|v| v == word));
                        }
                    }
                }
            }
        }
        let mut f = FullText {
            parts: 1,
            ..Default::default()
        };
        f.toggle(0);
        assert_eq!(f.parts, 1);
        f.parts = 0;
        f.normalize();
        assert_eq!(f.parts, ALL);
    }
}
