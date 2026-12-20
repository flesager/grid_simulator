// SPDX-License-Identifier: GPL-3.0-or-later
//! Window plumbing shared by both modes: where the grid sits on screen, how
//! it gets there, and the fixed-timestep clock.

use macroquad::prelude::*;

/// Height of the text area above the grid, in pixels.
pub const HUD_HEIGHT: f32 = 48.0;
pub const BACKGROUND: Color = Color::new(0.02, 0.02, 0.03, 1.0);
/// Upper bound on sim steps per frame, so a slow frame can't snowball
/// into an ever-growing backlog ("spiral of death").
const MAX_STEPS_PER_FRAME: u32 = 16;

/// Where the grid sits on screen. Recomputed each frame so window
/// resizing just works.
pub struct Layout {
    pub origin: Vec2,
    /// Size of a cell, in pixels.
    pub cell: f32,
}

impl Layout {
    /// The largest grid of `grid_w` × `grid_h` cells that fits below the HUD,
    /// centered.
    pub fn fit(grid_w: usize, grid_h: usize) -> Self {
        let avail = vec2(screen_width(), screen_height() - HUD_HEIGHT);
        let cell = (avail.x / grid_w as f32).min(avail.y / grid_h as f32);
        let size = vec2(grid_w as f32, grid_h as f32) * cell;
        let origin = vec2((avail.x - size.x) / 2.0, HUD_HEIGHT + (avail.y - size.y) / 2.0);
        Self { origin, cell }
    }

    /// Continuous grid coordinates of a screen point (may be out of bounds).
    pub fn screen_to_grid(&self, pos: Vec2) -> Vec2 {
        (pos - self.origin) / self.cell
    }

    /// Screen position of a point in continuous grid coordinates.
    pub fn grid_to_screen(&self, (x, y): (f32, f32)) -> Vec2 {
        self.origin + vec2(x, y) * self.cell
    }

    pub fn cell_center(&self, x: usize, y: usize) -> Vec2 {
        self.origin + (vec2(x as f32, y as f32) + 0.5) * self.cell
    }
}

/// A grid drawn as one texture: one pixel per cell, scaled up as a single
/// quad, so one draw call regardless of grid size.
pub struct GridImage {
    image: Image,
    texture: Texture2D,
}

impl GridImage {
    pub fn new(width: usize, height: usize) -> Self {
        let image = Image::gen_image_color(width as u16, height as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest); // crisp pixels, no blur when scaled
        Self { image, texture }
    }

    /// Recolors every cell with `color(x, y)` and draws the grid at `layout`.
    pub fn draw(&mut self, layout: &Layout, color: impl Fn(usize, usize) -> [u8; 4]) {
        let (w, h) = (self.image.width(), self.image.height());
        let pixels = self.image.get_image_data_mut();
        for y in 0..h {
            for x in 0..w {
                pixels[y * w + x] = color(x, y);
            }
        }
        self.texture.update(&self.image);
        draw_texture_ex(
            &self.texture,
            layout.origin.x,
            layout.origin.y,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(w as f32, h as f32) * layout.cell), ..Default::default() },
        );
    }
}

/// Fixed-timestep clock: the simulation advances in whole ticks at a set
/// rate, decoupled from the frame rate.
#[derive(Default)]
pub struct FixedStep {
    accumulator: f64,
}

impl FixedStep {
    /// How many ticks to run this frame at `rate` ticks per second. While
    /// paused, none, and the time is not owed afterwards.
    pub fn ticks(&mut self, paused: bool, rate: f64) -> u32 {
        if paused {
            self.accumulator = 0.0;
            return 0;
        }
        self.accumulator += get_frame_time() as f64;
        let tick = 1.0 / rate;
        let mut steps = 0;
        while self.accumulator >= tick && steps < MAX_STEPS_PER_FRAME {
            self.accumulator -= tick;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            self.accumulator = 0.0; // drop the backlog rather than chase it
        }
        steps
    }
}
