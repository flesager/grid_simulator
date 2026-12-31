// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a survival game is played: the lands, with what is best in each, and the picture of the
//! boss at its end. A land opens once it is finished in the adventure, the first one always.

use game::lang::{place, rule, text, text_with};
use game::settings::Settings;
use macroquad::prelude::*;
use sim::adventure::LEVELS_A_CHAPTER;
use sim::survival::lands;

use crate::bestiary::{DIM, PICTURES};
use crate::controls::MenuCommands;
use crate::menu::{draw_centered, draw_help};
use crate::page::{self, PICTURE, Picture};

/// How large the rule is written, in a window of 1280 by 800.
const RULE_SIZE: f32 = 20.0;

/// Where one goes from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LandsExit {
    Play(u32),
    Back,
}

/// The screen of the lands.
#[derive(Default)]
pub struct Lands {
    /// The line picked.
    selected: usize,
    picture: Picture,
}

/// A score, with a space every three digits.
pub fn spaced(score: u32) -> String {
    let digits = score.to_string();
    let first = digits.len() % 3;
    let groups = (0..digits.len()).filter(|k| *k > 0 && k % 3 == first).chain([digits.len()]);
    let mut from = 0;
    let groups = groups.map(|to| &digits[std::mem::replace(&mut from, to)..to]);
    groups.collect::<Vec<_>>().join(" ")
}

impl Lands {
    /// Draws the lands and reads `input`: the one chosen, if any.
    pub fn frame(&mut self, input: &MenuCommands, settings: &Settings) -> Option<LandsExit> {
        let (lands, k): (Vec<u32>, _) = (lands().collect(), page::proportion());
        let (w, h) = (screen_width(), screen_height());
        draw_centered(text("survival.title"), 0.1 * h, 48.0 * k, WHITE);
        draw_centered(text("survival.subtitle"), 0.1 * h + 30.0 * k, 20.0 * k, GRAY);
        if input.down {
            self.selected = (self.selected + 1) % lands.len();
        }
        if input.up {
            self.selected = (self.selected + lands.len() - 1) % lands.len();
        }

        // The lands on the left, what is said of the one picked on the right.
        let (wide, tall) = (PICTURE * k).into();
        let (left, top) = (0.5 * w - 610.0 * k, 0.5 * h - 0.5 * tall + 20.0 * k);
        let mut clicked = None;
        for (n, &land) in lands.iter().enumerate() {
            let is_open = settings.has_opened(land);
            let y = top + n as f32 * 48.0 * k;
            let area = Rect::new(left, y, 530.0 * k, 44.0 * k);
            if input.pointer.is_some_and(|p| area.contains(p)) {
                self.selected = n;
            }
            if input.click.is_some_and(|p| area.contains(p)) {
                (self.selected, clicked) = (n, Some(n));
            }
            if n == self.selected {
                draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, WHITE);
            }
            let color = match (is_open, n == self.selected) {
                (false, _) => DARKGRAY,
                (true, true) => WHITE,
                (true, false) => LIGHTGRAY,
            };
            let at = vec2(left + 12.0 * k, y + 20.0 * k);
            draw_text(place(land * LEVELS_A_CHAPTER).0, at.x, at.y, 24.0 * k, color);
            let best = match settings.record(land) {
                Some((score, wave)) => text_with("survival.best", &[("score", &spaced(score)), ("wave", &wave)]),
                None if is_open => text("survival.never").to_owned(),
                None => String::new(),
            };
            draw_text(&best, at.x, at.y + 18.0 * k, 17.0 * k, GRAY);
        }

        let land = lands[self.selected];
        let (is_open, last) = (settings.has_opened(land), land * LEVELS_A_CHAPTER);
        let x = left + 560.0 * k;
        self.picture.draw(&PICTURES, last as usize - 1, vec2(x, top), if is_open { WHITE } else { DIM });
        let mut y = top + tall + 26.0 * k;
        let mut say = |said: &str, size: f32, color: Color| {
            for line in page::lines(said, size * k, wide) {
                draw_text(&line, x, y, size * k, color);
                y += 1.18 * size * k;
            }
        };
        if is_open {
            say(&rule(land), RULE_SIZE, WHITE);
            let beaten = (last - LEVELS_A_CHAPTER + 1..=last).filter(|&level| level < settings.reached_level).count();
            say(&text_with("survival.bosses", &[("met", &beaten), ("all", &LEVELS_A_CHAPTER)]), 18.0, GRAY);
        } else {
            say(&text_with("survival.shut", &[("level", &last)]), 22.0, GRAY);
        }
        draw_help(input, "survival.footer", "pad.survival_footer");
        if input.back {
            return Some(LandsExit::Back);
        }
        let chosen = clicked.or(input.confirm.then_some(self.selected));
        chosen.map(|n| lands[n]).filter(|&land| settings.has_opened(land)).map(LandsExit::Play)
    }

    /// Picks this land.
    pub fn pick(&mut self, land: u32) {
        self.selected = lands().position(|l| l == land).unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::lang::{LETTER, Language, wrapped};

    #[test]
    fn the_rule_of_each_land_holds_under_its_picture() {
        for (language, land) in Language::ALL.into_iter().flat_map(|l| lands().map(move |land| (l, land))) {
            let said = language.find(&format!("rule.{land}")).expect("a rule");
            // The longest name a color has, whatever the palette.
            let named =
                |all: [&str; 2]| all.map(|c| language.find(c).expect("a color")).into_iter().max_by_key(|n| n.len());
            let (red, green) = (named(["color.red", "color.orange"]), named(["color.green", "color.gray"]));
            let said = &said.replace("{red}", red.unwrap()).replace("{green}", green.unwrap());
            let holds = |line: &str| line.chars().count() as f32 * LETTER * RULE_SIZE <= PICTURE.x;
            assert!(wrapped(said, holds).len() <= 2, "{language:?}, land {land}: {said}");
        }
    }

    #[test]
    fn scores_are_easy_to_read() {
        assert_eq!(
            [0, 90, 120, 1200, 12340, 123456, 1234567].map(spaced),
            ["0", "90", "120", "1 200", "12 340", "123 456", "1 234 567"]
        );
    }
}
