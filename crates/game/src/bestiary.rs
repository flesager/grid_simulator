// SPDX-License-Identifier: GPL-3.0-or-later
//! The bestiary: a page for each boss, its picture, where it comes from and a word on how to
//! fight it. A page is blank until one has met it.

use game::lang::{boss, boss_page, place, text, text_with};
use macroquad::prelude::*;
use sim::adventure::LEVELS;

use crate::controls::{MenuCommands, Side};
use crate::menu::{draw_centered, draw_help};
use crate::page::{self, PICTURE, Picture};

/// The pictures, a level after the other: those of `art/monsters`, lighter (see
/// `art/bestiary/make.py`).
pub const PICTURES: [&[u8]; LEVELS as usize] = [
    include_bytes!("../../../art/bestiary/1.png"),
    include_bytes!("../../../art/bestiary/2.png"),
    include_bytes!("../../../art/bestiary/3.png"),
    include_bytes!("../../../art/bestiary/4.png"),
    include_bytes!("../../../art/bestiary/5.png"),
    include_bytes!("../../../art/bestiary/6.png"),
    include_bytes!("../../../art/bestiary/7.png"),
    include_bytes!("../../../art/bestiary/8.png"),
    include_bytes!("../../../art/bestiary/9.png"),
    include_bytes!("../../../art/bestiary/10.png"),
    include_bytes!("../../../art/bestiary/11.png"),
    include_bytes!("../../../art/bestiary/12.png"),
    include_bytes!("../../../art/bestiary/13.png"),
    include_bytes!("../../../art/bestiary/14.png"),
    include_bytes!("../../../art/bestiary/15.png"),
    include_bytes!("../../../art/bestiary/16.png"),
    include_bytes!("../../../art/bestiary/17.png"),
    include_bytes!("../../../art/bestiary/18.png"),
    include_bytes!("../../../art/bestiary/19.png"),
    include_bytes!("../../../art/bestiary/20.png"),
    include_bytes!("../../../art/bestiary/21.png"),
    include_bytes!("../../../art/bestiary/22.png"),
    include_bytes!("../../../art/bestiary/23.png"),
    include_bytes!("../../../art/bestiary/24.png"),
    include_bytes!("../../../art/bestiary/25.png"),
    include_bytes!("../../../art/bestiary/26.png"),
    include_bytes!("../../../art/bestiary/27.png"),
    include_bytes!("../../../art/bestiary/28.png"),
    include_bytes!("../../../art/bestiary/29.png"),
    include_bytes!("../../../art/bestiary/30.png"),
    include_bytes!("../../../art/bestiary/31.png"),
    include_bytes!("../../../art/bestiary/32.png"),
    include_bytes!("../../../art/bestiary/33.png"),
    include_bytes!("../../../art/bestiary/34.png"),
    include_bytes!("../../../art/bestiary/35.png"),
    include_bytes!("../../../art/bestiary/36.png"),
    include_bytes!("../../../art/bestiary/37.png"),
    include_bytes!("../../../art/bestiary/38.png"),
    include_bytes!("../../../art/bestiary/39.png"),
    include_bytes!("../../../art/bestiary/40.png"),
    include_bytes!("../../../art/bestiary/41.png"),
    include_bytes!("../../../art/bestiary/42.png"),
    include_bytes!("../../../art/bestiary/43.png"),
    include_bytes!("../../../art/bestiary/44.png"),
    include_bytes!("../../../art/bestiary/45.png"),
    include_bytes!("../../../art/bestiary/46.png"),
    include_bytes!("../../../art/bestiary/47.png"),
    include_bytes!("../../../art/bestiary/48.png"),
    include_bytes!("../../../art/bestiary/49.png"),
    include_bytes!("../../../art/bestiary/50.png"),
    include_bytes!("../../../art/bestiary/51.png"),
    include_bytes!("../../../art/bestiary/52.png"),
    include_bytes!("../../../art/bestiary/53.png"),
    include_bytes!("../../../art/bestiary/54.png"),
    include_bytes!("../../../art/bestiary/55.png"),
    include_bytes!("../../../art/bestiary/56.png"),
    include_bytes!("../../../art/bestiary/57.png"),
    include_bytes!("../../../art/bestiary/58.png"),
    include_bytes!("../../../art/bestiary/59.png"),
    include_bytes!("../../../art/bestiary/60.png"),
    include_bytes!("../../../art/bestiary/61.png"),
    include_bytes!("../../../art/bestiary/62.png"),
    include_bytes!("../../../art/bestiary/63.png"),
    include_bytes!("../../../art/bestiary/64.png"),
    include_bytes!("../../../art/bestiary/65.png"),
    include_bytes!("../../../art/bestiary/66.png"),
    include_bytes!("../../../art/bestiary/67.png"),
    include_bytes!("../../../art/bestiary/68.png"),
    include_bytes!("../../../art/bestiary/69.png"),
    include_bytes!("../../../art/bestiary/70.png"),
    include_bytes!("../../../art/bestiary/71.png"),
    include_bytes!("../../../art/bestiary/72.png"),
    include_bytes!("../../../art/bestiary/73.png"),
    include_bytes!("../../../art/bestiary/74.png"),
    include_bytes!("../../../art/bestiary/75.png"),
    include_bytes!("../../../art/bestiary/76.png"),
    include_bytes!("../../../art/bestiary/77.png"),
    include_bytes!("../../../art/bestiary/78.png"),
    include_bytes!("../../../art/bestiary/79.png"),
    include_bytes!("../../../art/bestiary/80.png"),
    include_bytes!("../../../art/bestiary/81.png"),
    include_bytes!("../../../art/bestiary/82.png"),
    include_bytes!("../../../art/bestiary/83.png"),
    include_bytes!("../../../art/bestiary/84.png"),
    include_bytes!("../../../art/bestiary/85.png"),
    include_bytes!("../../../art/bestiary/86.png"),
    include_bytes!("../../../art/bestiary/87.png"),
    include_bytes!("../../../art/bestiary/88.png"),
    include_bytes!("../../../art/bestiary/89.png"),
    include_bytes!("../../../art/bestiary/90.png"),
    include_bytes!("../../../art/bestiary/91.png"),
    include_bytes!("../../../art/bestiary/92.png"),
    include_bytes!("../../../art/bestiary/93.png"),
    include_bytes!("../../../art/bestiary/94.png"),
    include_bytes!("../../../art/bestiary/95.png"),
    include_bytes!("../../../art/bestiary/96.png"),
    include_bytes!("../../../art/bestiary/97.png"),
    include_bytes!("../../../art/bestiary/98.png"),
    include_bytes!("../../../art/bestiary/99.png"),
    include_bytes!("../../../art/bestiary/100.png"),
];

/// How much of a picture shows on the page of a boss one has not met: a dim outline.
pub const DIM: Color = Color::new(0.09, 0.09, 0.11, 1.0);

/// The screen of the bestiary.
#[derive(Default)]
pub struct Bestiary {
    /// The page shown: the level of its boss, less one.
    page: usize,
    picture: Picture,
    /// When a side still held turns another page.
    again_at: f64,
}

/// A side held turns the pages one after the other: after so long, then every so often, in
/// seconds.
const HELD: f64 = 0.5;
const EVERY: f64 = 0.12;

impl Bestiary {
    /// Opens it at the last boss met.
    pub fn open(&mut self, met: impl Fn(u32) -> bool) {
        self.page = (1..=LEVELS).rev().find(|&l| met(l)).unwrap_or(1) as usize - 1;
        self.again_at = get_time() + HELD;
    }

    /// The page shown, from 0.
    pub fn page(&self) -> usize {
        self.page
    }

    /// Draws a page and reads `input`; `met` says which bosses the player knows. True when
    /// the player goes back.
    pub fn frame(&mut self, input: &MenuCommands, met: impl Fn(u32) -> bool) -> bool {
        let count = PICTURES.len();
        let (w, h) = (screen_width(), screen_height());
        // A click on a half of the screen turns the page that way; on the last line, it
        // leaves.
        let leaves = input.click.is_some_and(|at| at.y > h - 50.0);
        let clicked = input.click.filter(|_| !leaves).map(|at| at.x > w / 2.0);
        let now = get_time();
        let again = input.held_side.filter(|_| now >= self.again_at);
        if input.right || input.down || input.confirm || clicked == Some(true) {
            (self.page, self.again_at) = ((self.page + 1) % count, now + HELD);
        } else if input.left || input.up || clicked == Some(false) {
            (self.page, self.again_at) = ((self.page + count - 1) % count, now + HELD);
        } else if let Some(side) = again {
            let next = if side == Side::Right { self.page + 1 } else { self.page + count - 1 };
            (self.page, self.again_at) = (next % count, now + EVERY);
        }
        // All of it in proportion to the window.
        let k = page::proportion();
        draw_centered(text("bestiary.title"), 0.1 * h, 48.0 * k, WHITE);
        let known = (1..=LEVELS).filter(|&l| met(l)).count();
        draw_centered(
            &text_with("bestiary.met", &[("met", &known), ("all", &count)]),
            0.1 * h + 30.0 * k,
            20.0 * k,
            GRAY,
        );

        let level = self.page as u32 + 1;
        let is_met = met(level);
        // The picture on the left, what is said of it on the right.
        let (wide, tall) = (PICTURE * k).into();
        let (left, top) = (0.5 * w - 610.0 * k, 0.5 * h - 0.5 * tall + 20.0 * k);
        self.picture.draw(&PICTURES, self.page, vec2(left, top), if is_met { WHITE } else { DIM });
        let (x, room) = (left + wide + 30.0 * k, 550.0 * k);
        let mut y = top + 26.0 * k;
        let mut say = |said: &str, size: f32, color: Color| {
            let size = size * k;
            for line in page::lines(said, size, room) {
                draw_text(&line, x, y, size, color);
                y += 1.18 * size;
            }
            y += 0.5 * size;
        };
        say(&format!("{} - {}", text_with("game.level", &[("n", &level)]), place(level).1), 20.0, GRAY);
        if is_met {
            let ((name, epithet), (tale, fight)) = (boss(level), boss_page(level));
            say(name, 36.0, WHITE);
            say(epithet, 24.0, LIGHTGRAY);
            say("", 10.0, WHITE);
            say(tale, 25.0, LIGHTGRAY);
            say("", 10.0, WHITE);
            say(text("bestiary.fight"), 25.0, WHITE);
            say(&fight, 25.0, LIGHTGRAY);
        } else {
            say("?", 90.0, GRAY);
            say(text("bestiary.unknown"), 24.0, GRAY);
        }
        // A mark for each page, lit if its boss is known.
        page::draw_marks(count, self.page, top + tall + 34.0 * k, |page| met(page as u32 + 1));
        draw_help(input, "bestiary.footer", "pad.bestiary_footer");
        input.back || leaves
    }
}
