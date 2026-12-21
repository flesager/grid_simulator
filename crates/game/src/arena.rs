// SPDX-License-Identifier: GPL-3.0-or-later
//! Game mode: a player, drawn as a cross, moves on the map and fires wave
//! bursts at the selected wavelength.

use game::colors;
use game::hud::{self, AIM_ALPHA, AIM_LENGTH, OUTLINE_ALPHA, RELOAD_RADIUS, shot_summary};
use macroquad::prelude::*;
use sim::TICKS_PER_SECOND;
use sim::arena::{Arena, Input, UNIT_RADIUS};
use sim::footprint::{Footprint, Side};
use sim::map::Map;
use sim::tuning::SHOT_LEVELS;

use crate::view::{BACKGROUND, FixedStep, GridImage, HUD_HEIGHT, Layout};

const PLAYER: Color = rgba(hud::PLAYER, 1.0);
const RELOAD: Color = rgba(hud::RELOAD, 1.0);
const OUTLINE: Color = rgba(hud::OUTLINE, OUTLINE_ALPHA);

/// A shared color, at an opacity.
const fn rgba([r, g, b, _]: [u8; 4], alpha: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, alpha)
}

/// HUD wavelength bar: width in pixels.
const SCALE_WIDTH: f32 = 170.0;

pub struct ArenaView {
    /// The map played, kept to restart on it.
    map: Map,
    arena: Arena,
    grid: GridImage,
    /// The selected frequency level: an index into `SHOT_LEVELS`.
    level: usize,
    paused: bool,
    clock: FixedStep,
    /// A shot requested this frame, kept until a tick consumes it so a
    /// click is never lost on a frame that runs no tick.
    fire_requested: bool,
    /// Structures that just broke, shown as a fading flash for a moment.
    debris: Vec<Debris>,
}

/// A structure that just broke.
struct Debris {
    /// Its shape, and where its box was.
    shape: Footprint,
    at_cell: (usize, usize),
    color: [u8; 4],
    /// Tick it broke at.
    at: u64,
}

/// How long the flash of a breaking structure lasts, in ticks.
const DEBRIS_TICKS: u64 = 60;
/// How far the flash spreads around the structure, in cells.
const DEBRIS_SPREAD: f32 = 4.0;

impl ArenaView {
    /// A game on `map` (checked: see `Map::check`).
    pub fn new(map: Map) -> Self {
        let arena = Arena::from_map(&map);
        Self {
            map,
            grid: {
                let (_, (w, h)) = sim::map::view((arena.width(), arena.height()), (0.0, 0.0));
                GridImage::new(w, h)
            },
            arena,
            level: 1,
            paused: false,
            clock: FixedStep::default(),
            fire_requested: false,
            debris: Vec::new(),
        }
    }

    /// Runs one frame: input, simulation, drawing. The view is placed once,
    /// at the start of the frame, so that aiming and drawing agree.
    pub fn frame(&mut self) {
        self.input();
        let layout = self.layout();
        self.update(&layout);
        self.draw(&layout);
    }

    /// The view: one screen of the map, following the player.
    fn layout(&self) -> Layout {
        let p = self.arena.player();
        Layout::following((self.arena.width(), self.arena.height()), (p.x, p.y))
    }

    fn input(&mut self) {
        if is_key_pressed(KeyCode::P) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::R) {
            // A new game: nothing of the old one carries over.
            self.arena = Arena::from_map(&self.map);
            self.debris.clear();
        }
        // Frequency level: the wheel or +/- step to the next level (wheel up
        // toward low frequency), keys 1 to 3 pick one.
        let wheel = mouse_wheel().1;
        let mut step = if wheel > 0.0 {
            1
        } else if wheel < 0.0 {
            -1
        } else {
            0
        };
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            step += 1;
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            step -= 1;
        }
        self.level = self.level.saturating_add_signed(step).min(SHOT_LEVELS.len() - 1);
        let level_keys = [[KeyCode::Key1, KeyCode::Kp1], [KeyCode::Key2, KeyCode::Kp2], [KeyCode::Key3, KeyCode::Kp3]];
        for (level, keys) in level_keys.into_iter().enumerate() {
            if keys.into_iter().any(is_key_pressed) {
                self.level = level;
            }
        }
        if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
            self.fire_requested = true;
        }
    }

    /// Wavelength of the selected level, in cells.
    fn wavelength(&self) -> f32 {
        SHOT_LEVELS[self.level]
    }

    /// Movement direction from the keyboard. Both WASD and ZQSD work, so
    /// QWERTY and AZERTY players are both at home; arrows too.
    fn move_dir() -> (f32, f32) {
        let down = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k)) as i32 as f32;
        let right = down(&[KeyCode::D, KeyCode::Right]) - down(&[KeyCode::A, KeyCode::Q, KeyCode::Left]);
        let south = down(&[KeyCode::S, KeyCode::Down]) - down(&[KeyCode::W, KeyCode::Z, KeyCode::Up]);
        (right, south)
    }

    fn update(&mut self, layout: &Layout) {
        if self.paused {
            self.fire_requested = false;
        }
        let (move_dir, aim) = (Self::move_dir(), self.mouse_aim(layout));
        for _ in 0..self.clock.ticks(self.paused, TICKS_PER_SECOND) {
            let fire = std::mem::take(&mut self.fire_requested).then_some(self.wavelength());
            let events = self.arena.step(Input { move_dir, fire, aim });
            let now = self.arena.tick();
            self.debris.retain(|d| now.saturating_sub(d.at) < DEBRIS_TICKS);
            for i in events.broken {
                let s = &self.arena.structures()[i];
                let (shape, at_cell, at) = (s.shape().clone(), s.position(), self.arena.tick());
                self.debris.push(Debris { shape, at_cell, color: colors::structure_color(s), at });
            }
        }
    }

    /// Direction from the player to the mouse, in map cells. (0, 0) when
    /// the mouse is on the player: the arena then keeps its previous aim.
    fn mouse_aim(&self, layout: &Layout) -> (f32, f32) {
        let mouse = layout.screen_to_grid(mouse_position().into());
        let p = self.arena.player();
        let d = mouse - vec2(p.x, p.y);
        if d.length() < 0.5 { (0.0, 0.0) } else { (d.x, d.y) }
    }

    fn draw(&mut self, layout: &Layout) {
        // Only the view is shown: the rest of the map, and the absorbing
        // margin around it, stay hidden.
        let arena = &self.arena;
        self.grid.draw(layout, |x, y| {
            colors::cell_color(arena.value(x, y), arena.local_wavelength(x, y), arena.is_wall(x, y))
        });
        self.draw_structures(layout);
        self.draw_debris(layout);

        // The player: a cross filling its body, with an arc around it while
        // reloading.
        let p = self.arena.player();
        let c = layout.grid_to_screen((p.x, p.y));
        let arm = layout.cell * UNIT_RADIUS;
        let thickness = (layout.cell * 0.6).max(2.0);
        draw_line(c.x - arm, c.y - arm, c.x + arm, c.y + arm, thickness, PLAYER);
        draw_line(c.x - arm, c.y + arm, c.x + arm, c.y - arm, thickness, PLAYER);
        // Aim guide: the edges of the beam the current wavelength would fire,
        // following the mouse even while paused.
        let shot = hud::aim_color(self.wavelength());
        let shot_color = Color::from_rgba(shot[0], shot[1], shot[2], (AIM_ALPHA * 255.0) as u8);
        for edge in self.arena.beam_guide(self.mouse_aim(layout), self.wavelength(), AIM_LENGTH) {
            for pair in edge.windows(2) {
                let (start, end) = (layout.grid_to_screen(pair[0]), layout.grid_to_screen(pair[1]));
                draw_line(start.x, start.y, end.x, end.y, 3.5, OUTLINE);
                draw_line(start.x, start.y, end.x, end.y, 1.5, shot_color);
            }
        }
        let reload = p.reload_left(self.arena.tick());
        if reload > 0.0 {
            let radius = arm * RELOAD_RADIUS;
            draw_arc(c.x, c.y, 48, radius - 1.0, -90.0, 4.0, 360.0 * reload, OUTLINE);
            draw_arc(c.x, c.y, 48, radius, -90.0, 2.0, 360.0 * reload, RELOAD);
        }

        // Whatever was drawn past the view's edges goes under the frame.
        layout.mask_outside(BACKGROUND);

        let (left, total) = self.arena.targets_left();
        let status = format!(
            "GAME  |  {}  |  {}  |  {}  |  targets {left}/{total}  |  {} fps",
            if self.paused { "PAUSED" } else { "RUNNING" },
            shot_summary(self.wavelength()),
            if p.ready(self.arena.tick()) { "ready to fire" } else { "reloading" },
            get_fps(),
        );
        let help = "ZQSD/WASD/arrows move  mouse aim  Space/click fire  wheel +/- 1-3 level  \
                    P pause  R restart  Esc quit";
        draw_text(&status, 10.0, HUD_HEIGHT - 28.0, 20.0, LIGHTGRAY);
        draw_text(help, 10.0, HUD_HEIGHT - 8.0, 18.0, GRAY);
        self.draw_wavelength_scale(screen_width() - SCALE_WIDTH - 40.0, HUD_HEIGHT - 42.0);
    }

    /// Structures over the grid: their color, its strength bar showing damage, and a
    /// shake while they are being hit. Broken ones are gone.
    fn draw_structures(&self, layout: &Layout) {
        let rect = |(x, y, w, h): (f32, f32, f32, f32)| {
            let corner = layout.grid_to_screen((x, y));
            (corner.x, corner.y, w * layout.cell, h * layout.cell)
        };
        for s in self.arena.structures() {
            let Some(look) = hud::structure_look(s, self.arena.tick()) else { continue };
            let (ox, oy) = look.origin;
            for &(y, x0, x1) in look.shape.spans() {
                let (x, y, w, h) = rect((ox + x0 as f32, oy + y as f32, (x1 - x0) as f32, 1.0));
                draw_rectangle(x, y, w, h, rgba(look.fill, 1.0));
            }
            draw_outline(layout, look.shape, look.origin, 0.0, rgba(hud::STRUCTURE_OUTLINE, 1.0));
            if let Some((bar, filled)) = look.bar {
                let (x, y, w, h) = rect(bar);
                draw_rectangle(x, y, w, h, rgba(hud::STRENGTH_BAR_BACK, 1.0));
                draw_rectangle(x, y, w * filled, h, rgba(hud::STRENGTH_BAR, 1.0));
            }
        }
    }

    /// Breaking structures: a flash of their color that spreads and fades.
    fn draw_debris(&self, layout: &Layout) {
        let now = self.arena.tick();
        for d in &self.debris {
            let t = now.saturating_sub(d.at) as f32 / DEBRIS_TICKS as f32;
            let origin = (d.at_cell.0 as f32, d.at_cell.1 as f32);
            for &(y, x0, x1) in d.shape.spans() {
                let corner = layout.grid_to_screen((origin.0 + x0 as f32, origin.1 + y as f32));
                let size = vec2((x1 - x0) as f32, 1.0) * layout.cell;
                draw_rectangle(corner.x, corner.y, size.x, size.y, rgba([255, 255, 255, 255], 0.5 * (1.0 - t)));
            }
            // Its outline spreads outward as it fades.
            draw_outline(layout, &d.shape, origin, DEBRIS_SPREAD * t, rgba(d.color, 1.0 - t));
        }
    }

    /// The three levels' colors, high frequency on the left, with a frame
    /// around the selected one: the key to the waves' colors.
    fn draw_wavelength_scale(&self, x: f32, y: f32) {
        let width = SCALE_WIDTH / SHOT_LEVELS.len() as f32;
        for (k, &w) in SHOT_LEVELS.iter().enumerate() {
            let left = x + k as f32 * width;
            draw_rectangle(left, y, width - 2.0, 12.0, rgba(colors::shot_color(w), 1.0));
            if k == self.level {
                draw_rectangle_lines(left - 2.0, y - 3.0, width + 2.0, 18.0, 2.0, WHITE);
            }
        }
        draw_text("high", x - 34.0, y + 11.0, 16.0, GRAY);
        draw_text("low", x + SCALE_WIDTH + 6.0, y + 11.0, 16.0, GRAY);
    }
}

/// Width of a structure's outline, in pixels.
const OUTLINE_WIDTH: f32 = 2.0;

/// Draws a shape's outline, its box starting at `origin` (map cells), just
/// inside the shape; or grown about its box's center so that the box is
/// `out` cells larger on every side (the outline stays closed).
fn draw_outline(layout: &Layout, shape: &Footprint, origin: (f32, f32), out: f32, color: Color) {
    let half = OUTLINE_WIDTH / 2.0;
    let (w, h) = shape.size();
    let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
    let grow = |v: f32, half_size: f32| half_size + (v - half_size) * (half_size + out) / half_size;
    for edge in shape.outline() {
        // Toward the inside of the shape: the line runs half its width
        // inside the edge.
        let (nx, ny) = match edge.side {
            Side::Top => (0.0, 1.0),
            Side::Bottom => (0.0, -1.0),
            Side::Left => (1.0, 0.0),
            Side::Right => (-1.0, 0.0),
        };
        let point = |(x, y): (usize, usize)| {
            let p = layout.grid_to_screen((origin.0 + grow(x as f32, hw), origin.1 + grow(y as f32, hh)));
            vec2(p.x + nx * half, p.y + ny * half)
        };
        let (a, b) = (point(edge.from), point(edge.to));
        draw_line(a.x, a.y, b.x, b.y, OUTLINE_WIDTH, color);
    }
}
