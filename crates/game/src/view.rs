// SPDX-License-Identifier: GPL-3.0-or-later
//! Window plumbing: where the map sits on screen (a view that follows the
//! player), how it gets there, and the fixed-timestep clock.

use game::night::{GRAIN, VEIL};
use macroquad::prelude::*;

pub const BACKGROUND: Color = Color::new(0.02, 0.02, 0.03, 1.0);
/// Upper bound on sim steps per frame, so a slow frame can't snowball
/// into an ever-growing backlog ("spiral of death").
const MAX_STEPS_PER_FRAME: u32 = 16;

/// Where the map sits on screen: a view of `view` cells, its top-left at
/// map point `camera`, scaled to fit the window (the overlay lies over it).
/// Recomputed each frame, so window resizing just works.
pub struct Layout {
    /// Screen position of the view's top-left corner.
    pub origin: Vec2,
    /// Size of a cell, in pixels.
    pub cell: f32,
    /// Map point at the view's top-left corner: not a whole cell, so the
    /// view glides smoothly.
    pub camera: (f32, f32),
    /// Size of the view, in cells.
    pub view: (usize, usize),
    /// Size of the map, in cells.
    pub map: (usize, usize),
}

impl Layout {
    /// The player's view of a `map`-sized map, around `focus` (map cells):
    /// see `sim::map::camera`.
    pub fn following(map: (usize, usize), focus: (f32, f32)) -> Self {
        let (camera, view) = sim::map::camera(map, focus);
        // The whole window: cells may take a fraction of a pixel, the grid
        // being drawn smoothly (see `GridImage`).
        let avail = vec2(screen_width(), screen_height());
        let cell = (avail.x / view.0 as f32).min(avail.y / view.1 as f32);
        let size = vec2(view.0 as f32, view.1 as f32) * cell;
        let origin = vec2((avail.x - size.x) / 2.0, (avail.y - size.y) / 2.0);
        Self { origin, cell, camera, view, map }
    }

    /// The same view, moved by so many cells, but never past the edge of the map.
    pub fn shaken(mut self, by: (f32, f32)) -> Self {
        let within = |at: f32, by: f32, map: usize, view: usize| (at + by).clamp(0.0, map.saturating_sub(view) as f32);
        self.camera.0 = within(self.camera.0, by.0, self.map.0, self.view.0);
        self.camera.1 = within(self.camera.1, by.1, self.map.1, self.view.1);
        self
    }

    /// Continuous map coordinates of a screen point (may be off the map).
    pub fn screen_to_grid(&self, pos: Vec2) -> Vec2 {
        (pos - self.origin) / self.cell + vec2(self.camera.0, self.camera.1)
    }

    /// Screen position of a point in continuous map coordinates.
    pub fn grid_to_screen(&self, (x, y): (f32, f32)) -> Vec2 {
        self.origin + (vec2(x, y) - vec2(self.camera.0, self.camera.1)) * self.cell
    }

    /// The cells of the map in view.
    pub fn cells_in_view(&self) -> (usize, usize, usize, usize) {
        let (x, y) = (self.camera.0 as usize, self.camera.1 as usize);
        (x, y, (x + self.view.0 + 1).min(self.map.0), (y + self.view.1 + 1).min(self.map.1))
    }

    /// The view on screen, in pixels.
    pub fn view_rect(&self) -> Rect {
        let size = vec2(self.view.0 as f32, self.view.1 as f32) * self.cell;
        Rect::new(self.origin.x, self.origin.y, size.x, size.y)
    }

    /// The overlay's scale: 1 when a screen of the map is 1280 pixels wide,
    /// growing with the cells, so that it keeps its size next to the map
    /// (even on a map narrower than a screen).
    pub fn overlay_scale(&self) -> f32 {
        (sim::map::SCREEN_WIDTH as f32 * self.cell / 1280.0).max(0.5)
    }

    /// Covers everything around the view with `color`: what is drawn in
    /// map coordinates past the view's edges disappears. Call before
    /// drawing the overlay.
    pub fn mask_outside(&self, color: Color) {
        let size = vec2(self.view.0 as f32, self.view.1 as f32) * self.cell;
        let (left, top) = (self.origin.x, self.origin.y);
        let (right, bottom) = (left + size.x, top + size.y);
        draw_rectangle(0.0, 0.0, screen_width(), top, color);
        draw_rectangle(0.0, bottom, screen_width(), screen_height() - bottom, color);
        draw_rectangle(0.0, top, left, size.y, color);
        draw_rectangle(right, top, screen_width() - right, size.y, color);
    }
}

/// A grid drawn as one texture: one pixel per cell, scaled up as a single
/// quad, so one draw call regardless of grid size.
#[derive(Default)]
pub struct GridImage {
    /// The image and its texture, made at the size the view needs.
    canvas: Option<(Image, Texture2D)>,
}

impl GridImage {
    /// Colors the cells the view shows, `paint` a row of them at a time: the row, its first column, in map
    /// cells, and its pixels; and draws them at `layout`. The view starts between cells, so one
    /// more column and row are drawn; what falls past the view is left to
    /// `Layout::mask_outside`.
    pub fn draw(&mut self, layout: &Layout, paint: impl Fn(usize, usize, &mut [[u8; 4]]) + Sync) {
        let (w, h) = (layout.view.0 + 1, layout.view.1 + 1);
        let fits = self.canvas.as_ref().is_some_and(|(image, _)| (image.width(), image.height()) == (w, h));
        if !fits {
            let image = Image::gen_image_color(w as u16, h as u16, BLACK);
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear); // smooth between cells
            self.canvas = Some((image, texture));
        }
        let (image, texture) = self.canvas.as_mut().expect("made above");
        let (cx, cy) = (layout.camera.0.floor() as usize, layout.camera.1.floor() as usize);
        let outside = color_bytes(BACKGROUND);
        let pixels = image.get_image_data_mut();
        let on_map = layout.map.0.saturating_sub(cx).min(w);
        sim::fill_rows(pixels, w, |y, row| {
            let (inside, past) = row.split_at_mut(if y + cy < layout.map.1 { on_map } else { 0 });
            past.fill(outside);
            if !inside.is_empty() {
                paint(y + cy, cx, inside);
            }
        });
        texture.update(image);
        let corner = layout.grid_to_screen((cx as f32, cy as f32));
        let size = vec2(w as f32, h as f32) * layout.cell;
        draw_texture_ex(
            texture,
            corner.x,
            corner.y,
            WHITE,
            DrawTextureParams { dest_size: Some(size), ..Default::default() },
        );
    }
}

/// The night, a pixel for each of its squares, scaled up as one quad.
#[derive(Default)]
pub struct VeilImage {
    canvas: Option<(Image, Texture2D)>,
}

impl VeilImage {
    /// Draws it over the view: `dark` tells how dark each square of the map is.
    pub fn draw(&mut self, layout: &Layout, dark: impl Fn((usize, usize)) -> f32) {
        let (w, h) = (layout.view.0 / GRAIN + 2, layout.view.1 / GRAIN + 2);
        let fits = self.canvas.as_ref().is_some_and(|(image, _)| (image.width(), image.height()) == (w, h));
        if !fits {
            let image = Image::gen_image_color(w as u16, h as u16, BLANK);
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear);
            self.canvas = Some((image, texture));
        }
        let (image, texture) = self.canvas.as_mut().expect("made above");
        let (cx, cy) = (layout.camera.0 as usize / GRAIN, layout.camera.1 as usize / GRAIN);
        let [r, g, b, _] = VEIL;
        for (k, pixel) in image.get_image_data_mut().iter_mut().enumerate() {
            *pixel = [r, g, b, (255.0 * dark((cx + k % w, cy + k / w))) as u8];
        }
        texture.update(image);
        let corner = layout.grid_to_screen(((cx * GRAIN) as f32, (cy * GRAIN) as f32));
        let size = vec2(w as f32, h as f32) * GRAIN as f32 * layout.cell;
        let whole = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, corner.x, corner.y, WHITE, whole);
    }
}

/// A color as the bytes of an image pixel.
fn color_bytes(c: Color) -> [u8; 4] {
    [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8)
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
        // Never less than nothing: the clock of the system may be set back.
        self.accumulator += get_frame_time().max(0.0) as f64;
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
/// That size, or a smaller one for the text to hold in that many pixels: some languages
/// take more room than others.
pub fn fitting(text: &str, size: f32, wide: f32) -> f32 {
    size * (wide / measure_text(text, None, size as u16, 1.0).width).min(1.0)
}
