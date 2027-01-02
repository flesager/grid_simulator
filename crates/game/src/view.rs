// SPDX-License-Identifier: GPL-3.0-or-later
//! Window plumbing: where the map sits on screen (a view that follows the
//! player), how it gets there, and the fixed-timestep clock.

use game::colors::WavePainter;
use game::night::{GRAIN, VEIL};
use game::waves::{self, Look};
use macroquad::prelude::*;
use sim::arena::Arena;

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
        // being drawn smoothly (see `WaveImage`).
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

/// The waves, drawn by the graphics card from what passes in each cell (see `game::waves`).
#[derive(Default)]
pub struct WaveImage {
    /// The image and its texture, made at the size the view needs.
    canvas: Option<(Image, Texture2D)>,
    /// What draws them: made once there is a window. None inside if the graphics card would not have it: each
    /// cell then only takes its color.
    material: Option<Option<Material>>,
}

impl WaveImage {
    /// Draws the waves the view shows. The view starts between cells, so one more column and row are drawn;
    /// what falls past the view is left to `Layout::mask_outside`.
    pub fn draw(&mut self, layout: &Layout, arena: &Arena, look: Look) {
        let material = self.material.get_or_insert_with(wave_material).as_ref();
        let (w, h) = (layout.view.0 + 1, layout.view.1 + 1);
        // Side by side, where one is in the wave and its color; or only the color.
        let wide = if material.is_some() { 2 * w } else { w };
        let fits = self.canvas.as_ref().is_some_and(|(image, _)| (image.width(), image.height()) == (wide, h));
        if !fits {
            let image = Image::gen_image_color(wide as u16, h as u16, BLACK);
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear); // smooth between cells
            self.canvas = Some((image, texture));
        }
        let (image, texture) = self.canvas.as_mut().expect("made above");
        let (cx, cy) = (layout.camera.0.floor() as usize, layout.camera.1.floor() as usize);
        let painter = WavePainter::new();
        sim::fill_rows(image.get_image_data_mut(), wide, |y, row| {
            if material.is_some() {
                waves::row(&painter, arena, y + cy, cx, row);
            } else {
                painter.row(arena, y + cy, cx, row);
            }
        });
        texture.update(image);
        if let Some(material) = material {
            material.set_uniform("cells", vec2(w as f32, h as f32));
            material.set_uniform("corner", vec2(cx as f32, cy as f32));
            material.set_uniform("torn", look.torn);
            material.set_uniform("halo", look.halo);
            material.set_uniform("front", look.front);
            gl_use_material(material);
        }
        let corner = layout.grid_to_screen((cx as f32, cy as f32));
        let size = vec2(w as f32, h as f32) * layout.cell;
        let whole = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, corner.x, corner.y, WHITE, whole);
        gl_use_default_material();
    }
}

/// What draws the waves, if the graphics card takes it.
fn wave_material() -> Option<Material> {
    let uniform = |name: &str, kind| UniformDesc::new(name, kind);
    let uniforms = vec![
        uniform("cells", UniformType::Float2),
        uniform("corner", UniformType::Float2),
        uniform("torn", UniformType::Float1),
        uniform("halo", UniformType::Float1),
        uniform("front", UniformType::Float1),
    ];
    let shader = ShaderSource::Glsl { vertex: waves::VERTEX, fragment: waves::FRAGMENT };
    load_material(shader, MaterialParams { uniforms, ..Default::default() })
        .inspect_err(|e| eprintln!("game: the waves are drawn plainly: {e}"))
        .ok()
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
