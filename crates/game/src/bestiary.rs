// SPDX-License-Identifier: GPL-3.0-or-later
//! The bestiary: a page for each boss, its picture, where it comes from and a word on how to
//! fight it. A page is blank until one has met it.

use game::lang::{boss, boss_page, place, text, text_with, wrapped};
use macroquad::prelude::*;
use sim::adventure::LEVELS;

use crate::controls::MenuCommands;
use crate::menu::draw_footer;

/// The pictures, a level after the other: those of `art/monsters`, lighter (see
/// `art/bestiary/make.py`).
const PICTURES: [&[u8]; LEVELS as usize] = [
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
];

/// How much of a picture shows on the page of a boss one has not met: a dim outline.
const DIM: Color = Color::new(0.09, 0.09, 0.11, 1.0);

/// The screen of the bestiary.
#[derive(Default)]
pub struct Bestiary {
    /// The page shown: the level of its boss, less one.
    page: usize,
    /// The picture in memory, and its page.
    picture: Option<(usize, Texture2D)>,
}

impl Bestiary {
    /// Opens it at the last boss met.
    pub fn open(&mut self, met: impl Fn(u32) -> bool) {
        self.page = (1..=LEVELS).rev().find(|&l| met(l)).unwrap_or(1) as usize - 1;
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
        if input.right || input.down || input.confirm || clicked == Some(true) {
            self.page = (self.page + 1) % count;
        } else if input.left || input.up || clicked == Some(false) {
            self.page = (self.page + count - 1) % count;
        }
        if self.picture.as_ref().is_none_or(|(page, _)| *page != self.page) {
            let texture = Texture2D::from_file_with_format(PICTURES[self.page], Some(ImageFormat::Png));
            self.picture = Some((self.page, texture));
        }
        // All of it in proportion to the window.
        let k = (h / 800.0).min(w / 1280.0);
        let center = |said: &str, y: f32, size: f32, color: Color| {
            let width = measure_text(said, None, size as u16, 1.0).width;
            draw_text(said, (w - width) / 2.0, y, size, color);
        };
        center(text("bestiary.title"), 0.1 * h, 48.0 * k, WHITE);
        let known = (1..=LEVELS).filter(|&l| met(l)).count();
        center(&text_with("bestiary.met", &[("met", &known), ("all", &count)]), 0.1 * h + 30.0 * k, 20.0 * k, GRAY);

        let level = self.page as u32 + 1;
        let is_met = met(level);
        // The picture on the left, what is said of it on the right.
        let (wide, tall) = (640.0 * k, 480.0 * k);
        let (left, top) = (0.5 * w - 610.0 * k, 0.5 * h - 0.5 * tall + 20.0 * k);
        if let Some((_, texture)) = &self.picture {
            let params = DrawTextureParams { dest_size: Some(vec2(wide, tall)), ..Default::default() };
            draw_texture_ex(texture, left, top, if is_met { WHITE } else { DIM }, params);
        }
        draw_rectangle_lines(left, top, wide, tall, 2.0, DARKGRAY);
        let (x, room) = (left + wide + 30.0 * k, 550.0 * k);
        let mut y = top + 26.0 * k;
        let mut say = |said: &str, size: f32, color: Color| {
            let size = size * k;
            for line in wrapped(said, |line| measure_text(line, None, size as u16, 1.0).width <= room) {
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
        for page in 0..count {
            let at = vec2(0.5 * w + (page as f32 - 0.5 * (count - 1) as f32) * 22.0 * k, top + tall + 34.0 * k);
            let color = if met(page as u32 + 1) { WHITE } else { DARKGRAY };
            draw_circle(at.x, at.y, 4.0 * k, color);
            if page == self.page {
                draw_circle_lines(at.x, at.y, 8.0 * k, 2.0, WHITE);
            }
        }
        draw_footer(text("bestiary.footer"));
        input.back || leaves
    }
}
