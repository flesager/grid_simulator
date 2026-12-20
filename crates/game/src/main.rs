// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the main loop, reads input, renders the `sim` field.
//!
//! Two modes, switched with Tab: the game (`arena`) and the wave
//! playground (the rest of this file).

mod arena;
mod colors;
mod panel;

use arena::ArenaView;
use macroquad::prelude::*;
use panel::Panel;
use sim::scenes::Scene;
use sim::{Emitter, MIN_WAVELENGTH, WaveField};

/// Playground grid size, in cells (the game's map size is in `sim::arena`).
const GRID_W: usize = 320;
const GRID_H: usize = 200;
const HUD_HEIGHT: f32 = 48.0;

/// Selectable simulation rates, in ticks per second.
const RATES: [f64; 7] = [30.0, 60.0, 120.0, 180.0, 240.0, 360.0, 480.0];
/// Upper bound on sim steps per frame, so a slow frame can't snowball
/// into an ever-growing backlog ("spiral of death").
const MAX_STEPS_PER_FRAME: u32 = 16;

const PULSE_AMPLITUDE: f32 = 3.0;
const PULSE_RADIUS: f32 = 2.0;
const WALL_BRUSH_RADIUS: i32 = 1;
/// How close (in cells) a click must be to an emitter to grab it.
const PICK_RADIUS: f32 = 3.0;
/// Longest wavelength of playground emitters, in cells.
const MAX_EMITTER_WAVELENGTH: f32 = 60.0;
const MAX_AMPLITUDE: f32 = 2.0;

const BACKGROUND: Color = Color::new(0.02, 0.02, 0.03, 1.0);
const SELECTION: Color = Color::new(1.0, 0.9, 0.2, 1.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pulse,
    Wall,
    Emitter,
}

impl Tool {
    fn name(self) -> &'static str {
        match self {
            Tool::Pulse => "Pulse",
            Tool::Wall => "Wall",
            Tool::Emitter => "Emitter",
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Grid simulator".to_owned(),
        window_width: 1280,
        window_height: 800 + HUD_HEIGHT as i32,
        high_dpi: true,
        ..Default::default()
    }
}

/// Where the grid sits on screen. Recomputed each frame so window
/// resizing just works.
struct Layout {
    origin: Vec2,
    cell: f32,
}

impl Layout {
    fn fit(grid_w: usize, grid_h: usize) -> Self {
        let avail = vec2(screen_width(), screen_height() - HUD_HEIGHT);
        let cell = (avail.x / grid_w as f32).min(avail.y / grid_h as f32);
        let size = vec2(grid_w as f32, grid_h as f32) * cell;
        let origin = vec2((avail.x - size.x) / 2.0, HUD_HEIGHT + (avail.y - size.y) / 2.0);
        Self { origin, cell }
    }

    /// Continuous grid coordinates of a screen point (may be out of bounds).
    fn screen_to_grid(&self, pos: Vec2) -> Vec2 {
        (pos - self.origin) / self.cell
    }

    fn cell_center(&self, x: usize, y: usize) -> Vec2 {
        self.origin + (vec2(x as f32, y as f32) + 0.5) * self.cell
    }
}

/// Calls `f` for every cell on the line from `a` to `b` (Bresenham), so a
/// fast mouse drag leaves a continuous stroke instead of dotted gaps.
fn for_line(a: (i32, i32), b: (i32, i32), mut f: impl FnMut(i32, i32)) {
    let (mut x, mut y) = a;
    let (dx, dy) = ((b.0 - x).abs(), -(b.1 - y).abs());
    let (sx, sy) = ((b.0 - x).signum(), (b.1 - y).signum());
    let mut err = dx + dy;
    loop {
        f(x, y);
        if (x, y) == b {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

fn paint_walls(field: &mut WaveField, a: (i32, i32), b: (i32, i32), wall: bool) {
    let r = WALL_BRUSH_RADIUS;
    for_line(a, b, |cx, cy| {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (cx + dx, cy + dy);
                if dx * dx + dy * dy <= r * r && field.in_bounds(x as i64, y as i64) {
                    field.set_wall(x as usize, y as usize, wall);
                }
            }
        }
    });
}

/// Removes an emitter and keeps the selection pointing at the same one
/// (indices after the removed emitter shift down by one).
fn remove_emitter(field: &mut WaveField, selected: &mut Option<usize>, index: usize) {
    field.remove_emitter(index);
    *selected = match *selected {
        Some(s) if s == index => None,
        Some(s) if s > index => Some(s - 1),
        other => other,
    };
}

/// Uploads the field into the texture: one pixel per cell, drawn later as a
/// single scaled quad. One draw call regardless of grid size.
fn upload(field: &WaveField, image: &mut Image, texture: &Texture2D) {
    upload_view(field, (0, 0), image, texture);
}

/// Like `upload`, for the part of the field that starts at `origin` and is
/// as large as the image.
fn upload_view(field: &WaveField, origin: (usize, usize), image: &mut Image, texture: &Texture2D) {
    let (w, h) = (image.width(), image.height());
    let (values, walls) = (field.values(), field.walls());
    let pixels = image.get_image_data_mut();
    for y in 0..h {
        let row = (origin.1 + y) * field.width() + origin.0;
        for x in 0..w {
            pixels[y * w + x] = colors::cell_color(values[row + x], walls[row + x]);
        }
    }
    texture.update(image);
}

/// Side panel editing the selected emitter.
fn emitter_panel(panel: &mut Panel, field: &mut WaveField, selected: &mut Option<usize>) {
    let Some(i) = *selected else { return };
    let e = field.emitters()[i];
    let (mut wavelength, mut phase_deg, mut amplitude) = (e.wavelength(), e.phase.to_degrees(), e.amplitude);

    panel.begin();
    panel.label(&format!("Emitter {} of {}   at ({}, {})", i + 1, field.emitters().len(), e.x, e.y));
    let mut changed = panel
        .slider("Wavelength", &mut wavelength, MIN_WAVELENGTH..=MAX_EMITTER_WAVELENGTH, |v| format!("{v:.1} cells"));
    changed |= panel.slider("Phase", &mut phase_deg, 0.0..=360.0, |v| format!("{v:.0} deg"));
    changed |= panel.slider("Amplitude", &mut amplitude, 0.0..=MAX_AMPLITUDE, |v| format!("{v:.2}"));
    if changed {
        let e = &mut field.emitters_mut()[i];
        e.set_wavelength(wavelength);
        e.phase = phase_deg.to_radians();
        e.amplitude = amplitude;
    }
    match panel.buttons(["Same freq for all", "Delete"]) {
        Some(0) => {
            let period = field.emitters()[i].period;
            field.emitters_mut().iter_mut().for_each(|e| e.period = period);
        }
        Some(1) => remove_emitter(field, selected, i),
        _ => {}
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut field = WaveField::new(GRID_W, GRID_H);
    let mut scene = Scene::DoubleSlit;
    scene.apply(&mut field);

    let mut image = Image::gen_image_color(GRID_W as u16, GRID_H as u16, BLACK);
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest); // crisp pixels, no blur when scaled

    // Rows: title, 3 sliders (2 rows each), buttons.
    let mut panel = Panel::new(340.0, 8);
    let mut tool = Tool::Pulse;
    let mut selected: Option<usize> = None;
    let mut dragging_emitter = false;
    let mut paused = false;
    let mut rate_idx = 3; // 180 ticks/s
    let mut accumulator = 0.0;
    let mut last_paint: Option<(i32, i32)> = None;

    let mut game = ArenaView::new();
    let mut in_game = true;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Tab) {
            in_game = !in_game;
        }
        if in_game {
            clear_background(BACKGROUND);
            game.frame(HUD_HEIGHT);
            next_frame().await;
            continue;
        }

        // --- Input -----------------------------------------------------
        let scene_keys = [KeyCode::Key0, KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
        for (key, s) in scene_keys.into_iter().zip(Scene::ALL) {
            if is_key_pressed(key) {
                scene = s;
                scene.apply(&mut field);
                selected = None;
            }
        }
        for (key, t) in [(KeyCode::P, Tool::Pulse), (KeyCode::W, Tool::Wall), (KeyCode::E, Tool::Emitter)] {
            if is_key_pressed(key) {
                tool = t;
            }
        }
        if tool != Tool::Emitter {
            selected = None;
        }
        if is_key_pressed(KeyCode::Space) {
            paused = !paused;
        }
        if is_key_pressed(KeyCode::N) && paused {
            field.step();
        }
        if is_key_pressed(KeyCode::C) {
            field.clear_waves();
        }
        if is_key_pressed(KeyCode::X) {
            field.clear_all();
            selected = None;
        }
        if is_key_pressed(KeyCode::B) {
            field.set_absorbing_edges(!field.absorbing_edges());
        }
        if let Some(i) = selected {
            let e = &mut field.emitters_mut()[i];
            if is_key_pressed(KeyCode::Up) {
                e.set_wavelength((e.wavelength() + 1.0).min(MAX_EMITTER_WAVELENGTH));
            }
            if is_key_pressed(KeyCode::Down) {
                e.set_wavelength(e.wavelength() - 1.0);
            }
            if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
                remove_emitter(&mut field, &mut selected, i);
            }
        }
        if is_key_pressed(KeyCode::Right) {
            rate_idx = (rate_idx + 1).min(RATES.len() - 1);
        }
        if is_key_pressed(KeyCode::Left) {
            rate_idx = rate_idx.saturating_sub(1);
        }

        let layout = Layout::fit(GRID_W, GRID_H);
        panel.place_top_right(vec2(screen_width() - 10.0, HUD_HEIGHT + 10.0));
        let mouse_screen: Vec2 = mouse_position().into();
        let over_panel = selected.is_some() && panel.captures_mouse(mouse_screen);
        let mouse = layout.screen_to_grid(mouse_screen);
        let hovered = (mouse.x.floor() as i32, mouse.y.floor() as i32);
        let in_grid = !over_panel && field.in_bounds(hovered.0 as i64, hovered.1 as i64);
        let (lmb, rmb) = (MouseButton::Left, MouseButton::Right);

        match tool {
            Tool::Pulse => {
                if in_grid && is_mouse_button_pressed(lmb) {
                    field.add_pulse(mouse.x, mouse.y, PULSE_AMPLITUDE, PULSE_RADIUS);
                }
            }
            Tool::Wall => {
                let paint = if is_mouse_button_down(lmb) {
                    Some(true)
                } else if is_mouse_button_down(rmb) {
                    Some(false)
                } else {
                    None
                };
                match (paint, in_grid) {
                    (Some(wall), true) => {
                        paint_walls(&mut field, last_paint.unwrap_or(hovered), hovered, wall);
                        last_paint = Some(hovered);
                    }
                    _ => last_paint = None,
                }
            }
            Tool::Emitter => {
                let (x, y) = (hovered.0 as usize, hovered.1 as usize);
                if in_grid && is_mouse_button_pressed(lmb) {
                    // Grab an existing emitter, or create one that copies the
                    // selected emitter's settings (handy for building arrays).
                    let index = field.emitter_near(mouse.x, mouse.y, PICK_RADIUS).unwrap_or_else(|| {
                        let template = selected.map_or(Emitter::new(x, y), |s| field.emitters()[s]);
                        field.add_emitter(Emitter { x, y, ..template })
                    });
                    selected = Some(index);
                    dragging_emitter = true;
                }
                if !is_mouse_button_down(lmb) {
                    dragging_emitter = false;
                }
                if dragging_emitter
                    && in_grid
                    && !field.is_wall(x, y)
                    && let Some(i) = selected
                {
                    let e = &mut field.emitters_mut()[i];
                    (e.x, e.y) = (x, y);
                }
                if in_grid
                    && is_mouse_button_pressed(rmb)
                    && let Some(i) = field.emitter_near(mouse.x, mouse.y, PICK_RADIUS)
                {
                    remove_emitter(&mut field, &mut selected, i);
                }
            }
        }

        // --- Update: fixed timestep, decoupled from frame rate ----------
        let tick = 1.0 / RATES[rate_idx];
        if paused {
            accumulator = 0.0;
        } else {
            accumulator += get_frame_time() as f64;
            let mut steps = 0;
            while accumulator >= tick && steps < MAX_STEPS_PER_FRAME {
                field.step();
                accumulator -= tick;
                steps += 1;
            }
            if steps == MAX_STEPS_PER_FRAME {
                accumulator = 0.0; // drop the backlog rather than chase it
            }
        }

        // --- Render ----------------------------------------------------
        clear_background(BACKGROUND);
        upload(&field, &mut image, &texture);
        draw_texture_ex(
            &texture,
            layout.origin.x,
            layout.origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(GRID_W as f32, GRID_H as f32) * layout.cell),
                ..Default::default()
            },
        );
        for e in field.emitters() {
            let p = layout.cell_center(e.x, e.y);
            draw_circle(p.x, p.y, layout.cell * 0.9, WHITE);
        }
        if let Some(i) = selected {
            let e = field.emitters()[i];
            let p = layout.cell_center(e.x, e.y);
            draw_circle_lines(p.x, p.y, layout.cell * 2.5, 2.0, SELECTION);
        }
        emitter_panel(&mut panel, &mut field, &mut selected);

        let status = format!(
            "{}  |  scene: {}  |  tool: {}  |  emitters: {}  |  {} ticks/s  |  edges: {}  |  {} fps",
            if paused { "PAUSED" } else { "RUNNING" },
            scene.name(),
            tool.name(),
            field.emitters().len(),
            RATES[rate_idx],
            if field.absorbing_edges() { "absorbing" } else { "reflective" },
            get_fps(),
        );
        let help = match tool {
            Tool::Emitter => {
                "Emitter: LMB place / select / drag  RMB remove  Up/Down wavelength  Del delete  |  \
                 P W E tools  0-4 scenes  Space pause  B edges  C clear waves  X clear all  Tab game"
            }
            _ => {
                "Tools: P pulse  W wall (RMB erase)  E emitter  |  Scenes: 0-4  |  \
                 Space pause  N step  Left/Right speed  B edges  C clear waves  X clear all  Tab game"
            }
        };
        draw_text(&status, 10.0, 20.0, 20.0, LIGHTGRAY);
        draw_text(help, 10.0, 40.0, 18.0, GRAY);

        next_frame().await;
    }
}
