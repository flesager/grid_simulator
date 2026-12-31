// SPDX-License-Identifier: GPL-3.0-or-later
//! The two tales: who Echo is and where it goes, told in a few pages before the first level of a new adventure;
//! and what became of it all, once the last level is over. The second answers the first, page for page.

use game::lang::text;
use macroquad::prelude::*;

use crate::controls::MenuCommands;
use crate::menu::{draw_centered, draw_help};
use crate::page::{self, PICTURE, Picture};

/// A tale: what each page says, and its picture (see `art/intro/make.py` and `art/ending/make.py`).
struct Tale {
    pages: &'static [&'static str],
    pictures: &'static [&'static [u8]],
    /// How long a picture takes to come out of the dark, in seconds.
    dawn: f64,
}

static BEGINNING: Tale = Tale {
    pages: &["intro.1", "intro.2", "intro.3", "intro.4", "intro.5"],
    pictures: &[
        include_bytes!("../../../art/intro/1.png"),
        include_bytes!("../../../art/intro/2.png"),
        include_bytes!("../../../art/intro/3.png"),
        include_bytes!("../../../art/intro/4.png"),
        include_bytes!("../../../art/intro/5.png"),
    ],
    dawn: 0.8,
};
static ENDING: Tale = Tale {
    pages: &["ending.1", "ending.2", "ending.3", "ending.4", "ending.5", "ending.6"],
    pictures: &[
        include_bytes!("../../../art/ending/1.png"),
        include_bytes!("../../../art/ending/2.png"),
        include_bytes!("../../../art/ending/3.png"),
        include_bytes!("../../../art/ending/4.png"),
        include_bytes!("../../../art/ending/5.png"),
        include_bytes!("../../../art/ending/6.png"),
    ],
    dawn: 2.2,
};
/// The last page of the ending waits so long before it says anything, in seconds: it is about silence.
const HOLDS_ITS_TONGUE: f64 = 3.0;
/// How long the ending hears nothing at first, in seconds.
const LANDS: f64 = 1.5;
/// How long it hears nothing once its last words were asked for: the second one of a double click.
const SINKS_IN: f64 = 0.8;

/// How long a new page hears no click, in seconds: the second one of a double click.
const DEAF: f64 = 0.3;
/// The height of the letters, and how wide a line may be, in a window of 1280 by 800.
const LETTERS: f32 = 26.0;
const ROOM: f32 = 1000.0;

/// How one leaves a tale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntroExit {
    /// It is told, or skipped.
    Told,
    /// Before its first page: nothing begins.
    Back,
}

/// The screen of both tales.
pub struct Intro {
    tale: &'static Tale,
    page: usize,
    /// When this page was opened.
    since: f64,
    /// When the last words were asked for.
    spoke: f64,
    picture: Picture,
}

impl Default for Intro {
    fn default() -> Self {
        Self { tale: &BEGINNING, page: 0, since: 0.0, spoke: f64::MIN, picture: Picture::default() }
    }
}

impl Intro {
    /// Opens the first tale at its first page.
    pub fn open(&mut self) {
        self.tell(&BEGINNING);
    }

    /// Opens the last one.
    pub fn open_the_ending(&mut self) {
        self.tell(&ENDING);
    }

    fn tell(&mut self, tale: &'static Tale) {
        (self.tale, self.picture) = (tale, Picture::default());
        self.turn_to(0);
    }

    fn turn_to(&mut self, page: usize) {
        (self.page, self.since) = (page, get_time());
    }

    /// The page shown, from 0.
    pub fn page(&self) -> usize {
        self.page
    }

    /// Draws a page and reads `input`: how one leaves, if one does.
    pub fn frame(&mut self, input: &MenuCommands) -> Option<IntroExit> {
        self.draw(input);
        let (ends, shown) = (std::ptr::eq(self.tale, &ENDING), get_time() - self.since);
        // Whoever flew until now still holds their keys.
        if ends && self.page == 0 && shown < LANDS {
            return None;
        }
        if get_time() - self.spoke < SINKS_IN {
            return None;
        }
        let clicked = input.click.is_some() && shown > DEAF;
        if input.back {
            return Some(IntroExit::Told);
        }
        // The last words first: whoever turns pages at an even pace would leave without them.
        if self.holds_its_tongue() {
            if input.right || input.down || input.confirm || clicked {
                (self.since, self.spoke) = (get_time() - HOLDS_ITS_TONGUE, get_time());
            }
            return None;
        }
        if input.right || input.down || input.confirm || clicked {
            if self.page + 1 == self.tale.pages.len() {
                return Some(IntroExit::Told);
            }
            self.turn_to(self.page + 1);
        } else if input.left || input.up {
            if self.page == 0 {
                // There is no way back from the end.
                return (!ends).then_some(IntroExit::Back);
            }
            self.turn_to(self.page - 1);
        }
        None
    }

    /// Whether it is the last page of the ending, still without a word.
    fn holds_its_tongue(&self) -> bool {
        let is_last = std::ptr::eq(self.tale, &ENDING) && self.page + 1 == self.tale.pages.len();
        is_last && get_time() - self.since < HOLDS_ITS_TONGUE
    }

    fn draw(&mut self, input: &MenuCommands) {
        let k = page::proportion();
        let top = 0.5 * screen_height() - 370.0 * k;
        let (tale, shown) = (self.tale, get_time() - self.since);
        let lit = (shown / tale.dawn).min(1.0) as f32;
        let left = 0.5 * (screen_width() - PICTURE.x * k);
        self.picture.draw(tale.pictures, self.page, vec2(left, top), Color::new(lit, lit, lit, 1.0));
        let size = LETTERS * k;
        if !self.holds_its_tongue() {
            for (n, line) in page::lines(text(tale.pages[self.page]), size, ROOM * k).iter().enumerate() {
                draw_centered(line, top + (PICTURE.y + 48.0) * k + 1.25 * size * n as f32, size, LIGHTGRAY);
            }
        }
        page::draw_marks(tale.pages.len(), self.page, top + 690.0 * k, |page| page <= self.page);
        draw_help(input, "intro.footer", "pad.intro_footer");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::lang::{LETTER, Language, wrapped};

    /// Between the picture and the marks under it.
    #[test]
    fn every_page_holds_under_its_picture() {
        const LINES: usize = 4;
        for language in Language::ALL {
            for page in BEGINNING.pages.iter().chain(ENDING.pages) {
                let said = language.find(page).expect("a page");
                let lines = wrapped(said, |l| l.chars().count() as f32 * LETTER * LETTERS <= ROOM).len();
                assert!(lines <= LINES, "{language:?}, {page}: {lines} lines");
            }
        }
    }
}
