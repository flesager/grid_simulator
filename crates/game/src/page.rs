// SPDX-License-Identifier: GPL-3.0-or-later
//! What the screens that tell something page by page share: a framed picture, a paragraph, a
//! mark for each page.

use game::lang::wrapped;
use macroquad::prelude::*;

/// The size of a picture, in a window of 1280 by 800.
pub const PICTURE: Vec2 = vec2(640.0, 480.0);

/// How much larger than one of 1280 by 800 the window is: all of a page is in proportion.
pub fn proportion() -> f32 {
    (screen_height() / 800.0).min(screen_width() / 1280.0)
}

/// The picture of the page shown, the only one in memory.
#[derive(Default)]
pub struct Picture(Option<(usize, Texture2D)>);

impl Picture {
    /// Draws the picture of `page`, one of `files`, its top left corner at `at`.
    pub fn draw(&mut self, files: &[&[u8]], page: usize, at: Vec2, tint: Color) {
        if self.0.as_ref().is_none_or(|(shown, _)| *shown != page) {
            self.0 = Some((page, Texture2D::from_file_with_format(files[page], Some(ImageFormat::Png))));
        }
        let size = PICTURE * proportion();
        if let Some((_, texture)) = &self.0 {
            let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
            draw_texture_ex(texture, at.x, at.y, tint, params);
        }
        draw_rectangle_lines(at.x, at.y, size.x, size.y, 2.0, DARKGRAY);
    }
}

/// The lines of a paragraph, of letters `size` high, that hold in `room`.
pub fn lines(said: &str, size: f32, room: f32) -> Vec<String> {
    wrapped(said, |line| measure_text(line, None, size as u16, 1.0).width <= room)
}

/// A mark for each page, at height `y`: lit or not, and the one shown circled.
pub fn draw_marks(count: usize, shown: usize, y: f32, lit: impl Fn(usize) -> bool) {
    let k = proportion();
    for page in 0..count {
        let x = 0.5 * screen_width() + (page as f32 - 0.5 * (count - 1) as f32) * 22.0 * k;
        draw_circle(x, y, 4.0 * k, if lit(page) { WHITE } else { DARKGRAY });
        if page == shown {
            draw_circle_lines(x, y, 8.0 * k, 2.0, WHITE);
        }
    }
}
