// SPDX-License-Identifier: GPL-3.0-or-later
//! The languages of the game: every text a player reads is in `lang/*.txt`, one line each
//! (`key = text`), the same keys in every file. What changes in a text is in braces.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How wide a letter of the game's font is, for its height: what tests measure texts with.
pub const LETTER: f32 = 0.4375;

/// The languages, in the order the settings offer them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    French,
    Italian,
    German,
    Spanish,
    /// Of Brazil.
    Portuguese,
}

impl Language {
    pub const ALL: [Self; 6] =
        [Self::English, Self::French, Self::Italian, Self::German, Self::Spanish, Self::Portuguese];

    /// How the settings file and the system name it.
    pub fn code(self) -> &'static str {
        ["en", "fr", "it", "de", "es", "pt"][self as usize]
    }

    /// The one of a code, as `fr`, `fr_CA.UTF-8` or `pt-BR`.
    pub fn from_code(code: &str) -> Option<Self> {
        let first = code.split(['_', '-', '.', '@']).next()?.to_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == first)
    }

    /// The one of this computer. Windows says it itself: it sets none of the variables.
    pub fn of_this_computer() -> Self {
        #[cfg(windows)]
        if let Some(code) = sys_locale::get_locale() {
            return Self::from_code(&code).unwrap_or_default();
        }
        Self::of_the_variables(|name| std::env::var(name).ok())
    }

    /// The one these variables say, English if the game does not speak it. In the order the
    /// system itself looks at them; the first one that is set decides.
    fn of_the_variables(variable: impl Fn(&str) -> Option<String>) -> Self {
        let set = |name| variable(name).filter(|v| !v.is_empty());
        let said = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(set);
        said.and_then(|code| Self::from_code(&code)).unwrap_or_default()
    }

    /// The next one, or the one before, all the way round.
    pub fn next(self, forward: bool) -> Self {
        let count = Self::ALL.len();
        Self::ALL[(self as usize + if forward { 1 } else { count - 1 }) % count]
    }

    /// Its own name, in itself.
    pub fn name(self) -> &'static str {
        self.find("language").unwrap_or("English")
    }

    fn file(self) -> &'static str {
        match self {
            Self::English => include_str!("../lang/en.txt"),
            Self::French => include_str!("../lang/fr.txt"),
            Self::Italian => include_str!("../lang/it.txt"),
            Self::German => include_str!("../lang/de.txt"),
            Self::Spanish => include_str!("../lang/es.txt"),
            Self::Portuguese => include_str!("../lang/pt.txt"),
        }
    }

    fn texts(self) -> &'static HashMap<&'static str, &'static str> {
        static TEXTS: [OnceLock<HashMap<&str, &str>>; 6] = [const { OnceLock::new() }; 6];
        TEXTS[self as usize].get_or_init(|| lines(self.file()).collect())
    }

    /// What a key says in this language, if it says something.
    pub fn find(self, key: &str) -> Option<&'static str> {
        self.texts().get(key).copied()
    }
}

/// The lines of a file of texts: each key, and what it says. A line that starts with `;` is
/// for whoever translates.
fn lines(file: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    file.lines().filter(|l| !l.starts_with(';')).filter_map(|l| l.split_once(" = "))
}

/// The one in use, by its place in `Language::ALL`: English until it is chosen.
static IN_USE: AtomicUsize = AtomicUsize::new(0);

pub fn in_use() -> Language {
    Language::ALL[IN_USE.load(Ordering::Relaxed)]
}

pub fn speak(language: Language) {
    IN_USE.store(language as usize, Ordering::Relaxed);
}

/// A text in the language in use. One that is missing shows its key: the tests see to it that
/// none is.
pub fn text(key: &'static str) -> &'static str {
    in_use().find(key).or_else(|| Language::English.find(key)).unwrap_or(key)
}

/// A text whose braces are filled.
pub fn text_with(key: &'static str, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    let fill = |said: String, (name, value): &(&str, &dyn std::fmt::Display)| {
        said.replace(&format!("{{{name}}}"), &value.to_string())
    };
    let said = values.iter().fold(text(key).to_owned(), fill);
    debug_assert!(!said.contains('{'), "{key} asks for more: {said}");
    said
}

/// The name of the boss of a level, and who it is, in a few words.
pub fn boss(level: u32) -> (&'static str, &'static str) {
    (of_a_level(level, "name"), of_a_level(level, "epithet"))
}

/// Where a level is: the land of its chapter, and the place in it.
pub fn place(level: u32) -> (&'static str, &'static str) {
    let key = format!("chapter.{}", sim::adventure::chapter_of(level));
    let land = in_use().find(&key).or_else(|| Language::English.find(&key)).unwrap_or("?");
    (land, of_a_level(level, "place"))
}

/// A text where colors, in braces, have other names for who does not see them all.
pub fn in_colors(said: &str) -> String {
    let [_, green, red] = crate::colors::level_names();
    let violet = crate::colors::color_name(sim::tuning::VIOLET).unwrap_or_default();
    let said = said.replace("{green}", green).replace("{red}", red).replace("{violet}", violet);
    debug_assert!(!said.contains('{'), "no such color: {said}");
    said
}

/// The rule of a land, from 1, in the survival mode: empty if there is no such land.
pub fn rule(land: u32) -> String {
    let key = format!("rule.{land}");
    in_colors(in_use().find(&key).or_else(|| Language::English.find(&key)).unwrap_or_default())
}

/// What the bestiary says of the boss of a level: where it comes from, how to fight it.
pub fn boss_page(level: u32) -> (&'static str, String) {
    (of_a_level(level, "tale"), in_colors(of_a_level(level, "fight")))
}

fn of_a_level(level: u32, what: &str) -> &'static str {
    let key = format!("boss.{level}.{what}");
    in_use().find(&key).or_else(|| Language::English.find(&key)).unwrap_or("?")
}

/// A text cut into lines that hold where they must, between words.
pub fn wrapped(text: &str, holds: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let last = lines.last_mut().expect("one at least");
        let longer = if last.is_empty() { word.to_owned() } else { format!("{last} {word}") };
        if last.is_empty() || holds(&longer) {
            *last = longer;
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::adventure::{LEVELS, boss_of};

    /// The names in braces of a text, in order.
    fn braces(text: &str) -> Vec<&str> {
        let mut names: Vec<&str> = text.split('{').skip(1).filter_map(|t| t.split('}').next()).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn every_language_says_all_of_it() {
        let english: Vec<_> = lines(Language::English.file()).collect();
        for language in Language::ALL {
            let said: Vec<_> = lines(language.file()).collect();
            let written = language.file().lines().filter(|l| !l.starts_with(';')).count();
            assert_eq!(said.len(), written, "{language:?}: a line that is none");
            let differs = said.iter().zip(&english).find(|(a, b)| a.0 != b.0).map(|(a, b)| (a.0, b.0));
            assert_eq!(differs, None, "{language:?}: not the same key at the same place");
            assert_eq!(said.len(), english.len(), "{language:?}");
            for ((key, text), (_, first)) in said.iter().zip(&english) {
                assert_eq!(braces(text), braces(first), "{language:?}, {key}");
                assert!(!text.trim().is_empty(), "{language:?}, {key}");
                // The font of the game stops there: no long dash, no curly quote, no joined oe.
                assert!(text.chars().all(|c| (' '..='\u{ff}').contains(&c)), "{language:?}, {key}: {text}");
            }
        }
    }

    /// What the sources of a folder say, its own folders too, but for the tests.
    fn sources(folder: &std::path::Path) -> String {
        let read = |entry: std::fs::DirEntry| match entry.path() {
            path if path.is_dir() => sources(&path),
            path => {
                std::fs::read_to_string(path).expect("a source").split("#[cfg(test)]").next().unwrap_or("").to_owned()
            }
        };
        std::fs::read_dir(folder).expect("the sources").map(|e| read(e.expect("a file"))).collect()
    }

    /// Those named in the code are there, and none is left that nothing names.
    #[test]
    fn the_texts_are_those_the_code_names() {
        let code = sources(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")));
        let english = || lines(Language::English.file()).map(|l| l.0);
        for key in english().filter(|k| !["boss.", "chapter.", "rule."].iter().any(|f| k.starts_with(f))) {
            assert!(code.contains(&format!("\"{key}\"")), "nothing says {key}");
        }
        // Every string that looks like a key: the family of one, a point, a word.
        let mut named = 0;
        for string in code.split('"') {
            let Some((family, word)) = string.split_once('.') else { continue };
            let is_a_word = !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            let is_a_family = english().any(|k| k.split_once('.').is_some_and(|(f, _)| f == family));
            if is_a_word && is_a_family && string != "settings.txt" {
                assert!(Language::English.find(string).is_some(), "no text for {string}");
                named += 1;
            }
        }
        assert!(named > 90, "{named} keys found in the code");
    }

    #[test]
    fn the_bosses_have_the_names_of_the_simulation_in_english() {
        for level in 1..=LEVELS {
            let boss = boss_of(level).expect("a boss each");
            assert_eq!(super::boss(level), (boss.name(), boss.epithet()), "level {level}");
        }
    }

    #[test]
    fn every_level_is_somewhere() {
        assert_eq!(place(1), ("The village without light", "the belfry"));
        assert_eq!(place(10).0, place(1).0);
        assert_eq!(place(11), ("The forge under the mountain", "the overhead crane"));
        // The other languages have the same keys: see above.
        let lands: std::collections::HashSet<_> = (1..=LEVELS).map(|level| place(level).0).collect();
        assert!(!lands.contains("?") && (1..=LEVELS).all(|level| place(level).1 != "?"));
        let written = lines(Language::English.file()).filter(|l| l.0.starts_with("chapter.")).count();
        assert_eq!(written, lands.len(), "as many lands as chapters");
    }

    #[test]
    fn every_field_has_its_rule() {
        let told = lines(Language::English.file()).filter_map(|l| l.0.strip_prefix("rule.")?.parse::<u32>().ok());
        assert!(told.eq(sim::survival::lands()));
    }

    #[test]
    fn the_language_of_the_system_is_the_first_one_said() {
        let system = |all: &[(&str, &str)]| {
            Language::of_the_variables(|name| all.iter().find(|v| v.0 == name).map(|v| v.1.to_owned()))
        };
        assert_eq!(system(&[("LANG", "fr_FR.UTF-8")]), Language::French);
        assert_eq!(system(&[("LANG", "fr_FR.UTF-8"), ("LC_ALL", "de_AT")]), Language::German);
        assert_eq!(system(&[("LC_ALL", ""), ("LANG", "pt-BR")]), Language::Portuguese);
        assert_eq!(system(&[("LANG", "C.UTF-8")]), Language::English);
        assert_eq!(system(&[]), Language::English);
        assert!(Language::ALL.into_iter().all(|l| Language::from_code(l.code()) == Some(l)));
        assert!(Language::ALL.into_iter().all(|l| l.next(true).next(false) == l));
    }

    /// The page of a boss is as high as its picture: what is said of it must hold there.
    #[test]
    fn every_page_of_the_bestiary_holds_beside_its_picture() {
        let mut over = Vec::new();
        for language in Language::ALL {
            for level in 1..=LEVELS {
                let find = |what: &str| language.find(&format!("boss.{level}.{what}")).expect("a page");
                let high = |text: &str, size: f32| {
                    let lines = wrapped(text, |l| l.chars().count() as f32 * LETTER * size <= 550.0).len();
                    (1.18 * lines as f32 + 0.5) * size
                };
                let said = [(find("name"), 36.0), (find("epithet"), 24.0), (find("tale"), 25.0), (find("fight"), 25.0)];
                let all: f32 = said.map(|(text, size)| high(text, size)).iter().sum();
                // The level and its place, the title of the fight and the gaps.
                let level_said = language.find("game.level").expect("it").replace("{n}", &level.to_string());
                let level_said = format!("{level_said} - {}", find("place"));
                let all = all + high(&level_said, 20.0) + high("x", 25.0) + 2.0 * high("", 10.0) + 26.0 - 20.0;
                if all >= 500.0 {
                    over.push(format!("{language:?}, level {level}: {all} high"));
                }
            }
        }
        assert!(over.is_empty(), "{over:#?}");
    }

    #[test]
    fn a_text_is_cut_between_words() {
        let short = |l: &str| l.len() <= 10;
        assert_eq!(
            wrapped("one two three fourteenletters five", short),
            ["one two", "three", "fourteenletters", "five"]
        );
    }

    #[test]
    fn braces_are_filled() {
        assert_eq!(text_with("menu.resume", &[("level", &7)]), "Resume adventure: level 7");
    }
}
