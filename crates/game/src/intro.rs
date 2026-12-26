// SPDX-License-Identifier: GPL-3.0-or-later
//! The introduction: who Echo is and where it goes, told in a few pages before the first level
//! of a new adventure.

use game::lang::text;
use macroquad::prelude::*;

use crate::controls::MenuCommands;
use crate::menu::{draw_centered, draw_footer};
use crate::page::{self, PICTURE, Picture};

/// What each page says.
const PAGES: [&str; 5] = ["intro.1", "intro.2", "intro.3", "intro.4", "intro.5"];

/// The picture of each page (see `art/intro/make.py`).
const PICTURES: [&[u8]; PAGES.len()] = [
    include_bytes!("../../../art/intro/1.png"),
    include_bytes!("../../../art/intro/2.png"),
    include_bytes!("../../../art/intro/3.png"),
    include_bytes!("../../../art/intro/4.png"),
    include_bytes!("../../../art/intro/5.png"),
];

/// How long a picture takes to come out of the dark, in seconds.
const DAWN: f64 = 0.8;
/// How long a new page hears no click, in seconds: the second one of a double click.
const DEAF: f64 = 0.3;
/// The height of the letters, and how wide a line may be, in a window of 1280 by 800.
const LETTERS: f32 = 26.0;
const ROOM: f32 = 1000.0;

/// How one leaves the introduction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntroExit {
    /// The tale is told, or skipped: the adventure begins.
    Told,
    /// Before its first page: nothing begins.
    Back,
}

/// The screen of the introduction.
#[derive(Default)]
pub struct Intro {
    page: usize,
    /// When this page was opened.
    since: f64,
    picture: Picture,
}

impl Intro {
    /// Opens it at its first page.
    pub fn open(&mut self) {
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
        self.draw();
        let clicked = input.click.is_some() && get_time() - self.since > DEAF;
        if input.back {
            return Some(IntroExit::Told);
        }
        if input.right || input.down || input.confirm || clicked {
            if self.page + 1 == PAGES.len() {
                return Some(IntroExit::Told);
            }
            self.turn_to(self.page + 1);
        } else if input.left || input.up {
            if self.page == 0 {
                return Some(IntroExit::Back);
            }
            self.turn_to(self.page - 1);
        }
        None
    }

    fn draw(&mut self) {
        let k = page::proportion();
        let top = 0.5 * screen_height() - 370.0 * k;
        let lit = ((get_time() - self.since) / DAWN).min(1.0) as f32;
        let left = 0.5 * (screen_width() - PICTURE.x * k);
        self.picture.draw(&PICTURES, self.page, vec2(left, top), Color::new(lit, lit, lit, 1.0));
        let size = LETTERS * k;
        for (n, line) in page::lines(text(PAGES[self.page]), size, ROOM * k).iter().enumerate() {
            draw_centered(line, top + (PICTURE.y + 48.0) * k + 1.25 * size * n as f32, size, LIGHTGRAY);
        }
        page::draw_marks(PAGES.len(), self.page, top + 690.0 * k, |page| page <= self.page);
        draw_footer(text("intro.footer"));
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
            for page in PAGES {
                let said = language.find(page).expect("a page");
                let lines = wrapped(said, |l| l.chars().count() as f32 * LETTER * LETTERS <= ROOM).len();
                assert!(lines <= LINES, "{language:?}, {page}: {lines} lines");
            }
        }
    }
}
