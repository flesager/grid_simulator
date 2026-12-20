// SPDX-License-Identifier: GPL-3.0-or-later
//! The wave playground: draw walls, place emitters, drop pulses, and watch
//! the classic wave phenomena of `sim::scenes`.

use game::colors;
use macroquad::prelude::*;
use sim::scenes::Scene;
use sim::{Emitter, MIN_WAVELENGTH, WaveField};

use crate::panel::Panel;
use crate::view::{FixedStep, GridImage, HUD_HEIGHT, Layout};

/// Playground grid size, in cells (the game's map size is in `sim::arena`).
const GRID_W: usize = 320;
const GRID_H: usize = 200;
/// Selectable simulation rates, in ticks per second.
const RATES: [f64; 7] = [30.0, 60.0, 120.0, 180.0, 240.0, 360.0, 480.0];
const PULSE_AMPLITUDE: f32 = 3.0;
const PULSE_RADIUS: f32 = 2.0;
const WALL_BRUSH_RADIUS: i32 = 1;
/// How close (in cells) a click must be to an emitter to grab it.
const PICK_RADIUS: f32 = 3.0;
/// Longest wavelength of playground emitters, in cells.
const MAX_EMITTER_WAVELENGTH: f32 = 60.0;
const MAX_AMPLITUDE: f32 = 2.0;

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

/// The playground's state, from one frame to the next.
pub struct PlaygroundView {
    field: WaveField,
    scene: Scene,
    grid: GridImage,
    panel: Panel,
    tool: Tool,
    selected: Option<usize>,
    dragging_emitter: bool,
    paused: bool,
    rate_idx: usize,
    clock: FixedStep,
    last_paint: Option<(i32, i32)>,
}

impl PlaygroundView {
    pub fn new() -> Self {
        let mut field = WaveField::new(GRID_W, GRID_H);
        let scene = Scene::DoubleSlit;
        scene.apply(&mut field);
        Self {
            field,
            scene,
            grid: GridImage::new(GRID_W, GRID_H),
            // Rows: title, 3 sliders (2 rows each), buttons.
            panel: Panel::new(340.0, 8),
            tool: Tool::Pulse,
            selected: None,
            dragging_emitter: false,
            paused: false,
            rate_idx: 3, // 180 ticks/s
            clock: FixedStep::default(),
            last_paint: None,
        }
    }

    /// Runs one frame: input, simulation, drawing.
    pub fn frame(&mut self) {
        // --- Input -----------------------------------------------------
        let scene_keys = [KeyCode::Key0, KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
        for (key, s) in scene_keys.into_iter().zip(Scene::ALL) {
            if is_key_pressed(key) {
                self.scene = s;
                self.scene.apply(&mut self.field);
                self.selected = None;
            }
        }
        for (key, t) in [(KeyCode::P, Tool::Pulse), (KeyCode::W, Tool::Wall), (KeyCode::E, Tool::Emitter)] {
            if is_key_pressed(key) {
                self.tool = t;
            }
        }
        if self.tool != Tool::Emitter {
            self.selected = None;
        }
        if is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::N) && self.paused {
            self.field.step();
        }
        if is_key_pressed(KeyCode::C) {
            self.field.clear_waves();
        }
        if is_key_pressed(KeyCode::X) {
            self.field.clear_all();
            self.selected = None;
        }
        if is_key_pressed(KeyCode::B) {
            self.field.set_absorbing_edges(!self.field.absorbing_edges());
        }
        if let Some(i) = self.selected {
            let e = &mut self.field.emitters_mut()[i];
            if is_key_pressed(KeyCode::Up) {
                e.set_wavelength((e.wavelength() + 1.0).min(MAX_EMITTER_WAVELENGTH));
            }
            if is_key_pressed(KeyCode::Down) {
                e.set_wavelength(e.wavelength() - 1.0);
            }
            if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::Backspace) {
                remove_emitter(&mut self.field, &mut self.selected, i);
            }
        }
        if is_key_pressed(KeyCode::Right) {
            self.rate_idx = (self.rate_idx + 1).min(RATES.len() - 1);
        }
        if is_key_pressed(KeyCode::Left) {
            self.rate_idx = self.rate_idx.saturating_sub(1);
        }

        let layout = Layout::fit(GRID_W, GRID_H);
        self.panel.place_top_right(vec2(screen_width() - 10.0, HUD_HEIGHT + 10.0));
        let mouse_screen: Vec2 = mouse_position().into();
        let over_panel = self.selected.is_some() && self.panel.captures_mouse(mouse_screen);
        let mouse = layout.screen_to_grid(mouse_screen);
        let hovered = (mouse.x.floor() as i32, mouse.y.floor() as i32);
        let in_grid = !over_panel && self.field.in_bounds(hovered.0 as i64, hovered.1 as i64);
        let (lmb, rmb) = (MouseButton::Left, MouseButton::Right);

        match self.tool {
            Tool::Pulse => {
                if in_grid && is_mouse_button_pressed(lmb) {
                    self.field.add_pulse(mouse.x, mouse.y, PULSE_AMPLITUDE, PULSE_RADIUS);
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
                        paint_walls(&mut self.field, self.last_paint.unwrap_or(hovered), hovered, wall);
                        self.last_paint = Some(hovered);
                    }
                    _ => self.last_paint = None,
                }
            }
            Tool::Emitter => {
                let (x, y) = (hovered.0 as usize, hovered.1 as usize);
                if in_grid && is_mouse_button_pressed(lmb) {
                    // Grab an existing emitter, or create one that copies the
                    // selected emitter's settings (handy for building arrays).
                    let index = self.field.emitter_near(mouse.x, mouse.y, PICK_RADIUS).unwrap_or_else(|| {
                        let template = self.selected.map_or(Emitter::new(x, y), |s| self.field.emitters()[s]);
                        self.field.add_emitter(Emitter { x, y, ..template })
                    });
                    self.selected = Some(index);
                    self.dragging_emitter = true;
                }
                if !is_mouse_button_down(lmb) {
                    self.dragging_emitter = false;
                }
                if self.dragging_emitter
                    && in_grid
                    && !self.field.is_wall(x, y)
                    && let Some(i) = self.selected
                {
                    let e = &mut self.field.emitters_mut()[i];
                    (e.x, e.y) = (x, y);
                }
                if in_grid
                    && is_mouse_button_pressed(rmb)
                    && let Some(i) = self.field.emitter_near(mouse.x, mouse.y, PICK_RADIUS)
                {
                    remove_emitter(&mut self.field, &mut self.selected, i);
                }
            }
        }

        // --- Update: fixed timestep, decoupled from frame rate ----------
        for _ in 0..self.clock.ticks(self.paused, RATES[self.rate_idx]) {
            self.field.step();
        }

        // --- Render ----------------------------------------------------
        let field = &self.field;
        self.grid.draw(&layout, |x, y| {
            let i = y * GRID_W + x;
            colors::signed_color(field.values()[i], field.walls()[i])
        });
        for e in self.field.emitters() {
            let p = layout.cell_center(e.x, e.y);
            draw_circle(p.x, p.y, layout.cell * 0.9, WHITE);
        }
        if let Some(i) = self.selected {
            let e = self.field.emitters()[i];
            let p = layout.cell_center(e.x, e.y);
            draw_circle_lines(p.x, p.y, layout.cell * 2.5, 2.0, SELECTION);
        }
        emitter_panel(&mut self.panel, &mut self.field, &mut self.selected);

        let status = format!(
            "{}  |  scene: {}  |  tool: {}  |  emitters: {}  |  {} ticks/s  |  edges: {}  |  {} fps",
            if self.paused { "PAUSED" } else { "RUNNING" },
            self.scene.name(),
            self.tool.name(),
            self.field.emitters().len(),
            RATES[self.rate_idx],
            if self.field.absorbing_edges() { "absorbing" } else { "reflective" },
            get_fps(),
        );
        let help = match self.tool {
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
    }
}
