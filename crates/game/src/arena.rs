// SPDX-License-Identifier: GPL-3.0-or-later
//! Game mode: a player, drawn as a cross, moves on the map and fires wave
//! bursts at the selected wavelength.

use game::colors;
use game::hud::{self, AIM_ALPHA, AIM_LENGTH, OUTLINE_ALPHA, RELOAD_RADIUS, shot_summary};
use macroquad::prelude::*;
use sim::MIN_WAVELENGTH;
use sim::TICKS_PER_SECOND;
use sim::arena::{Arena, Input, MAP_HEIGHT, MAP_WIDTH, UNIT_RADIUS};
use sim::structure::Rect;
use sim::tuning::SHOT_PRESETS;
use sim::weapon::{MAX_SHOT_WAVELENGTH, shot_wavelength};

use crate::view::{FixedStep, GridImage, HUD_HEIGHT, Layout};

/// Wavelength change per wheel notch or +/- press, in cells.
const WAVELENGTH_STEP: f32 = 2.0;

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
    arena: Arena,
    grid: GridImage,
    wavelength: f32,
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
    rect: Rect,
    color: [u8; 4],
    /// Tick it broke at.
    at: u64,
}

/// How long the flash of a breaking structure lasts, in ticks.
const DEBRIS_TICKS: u64 = 60;
/// How far the flash spreads around the structure, in cells.
const DEBRIS_SPREAD: f32 = 4.0;

impl ArenaView {
    pub fn new() -> Self {
        Self {
            arena: Arena::new(),
            grid: GridImage::new(MAP_WIDTH, MAP_HEIGHT),
            wavelength: SHOT_PRESETS[1],
            paused: false,
            clock: FixedStep::default(),
            fire_requested: false,
            debris: Vec::new(),
        }
    }

    /// Runs one frame: input, simulation, drawing.
    pub fn frame(&mut self) {
        self.input();
        self.update();
        self.draw();
    }

    fn input(&mut self) {
        if is_key_pressed(KeyCode::P) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::R) {
            // A new game: nothing of the old one carries over.
            self.arena = Arena::new();
            self.debris.clear();
        }
        // Wavelength: wheel or +/- for fine steps, presets for quick swaps.
        let wheel = mouse_wheel().1;
        let mut delta = wheel.signum() * (wheel != 0.0) as i32 as f32 * WAVELENGTH_STEP;
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            delta += WAVELENGTH_STEP;
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            delta -= WAVELENGTH_STEP;
        }
        self.wavelength = shot_wavelength(self.wavelength + delta);
        let preset_keys = [
            [KeyCode::Key1, KeyCode::Kp1],
            [KeyCode::Key2, KeyCode::Kp2],
            [KeyCode::Key3, KeyCode::Kp3],
            [KeyCode::Key4, KeyCode::Kp4],
        ];
        for (keys, wavelength) in preset_keys.into_iter().zip(SHOT_PRESETS) {
            if keys.into_iter().any(is_key_pressed) {
                self.wavelength = wavelength;
            }
        }
        if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
            self.fire_requested = true;
        }
    }

    /// Movement direction from the keyboard. Both WASD and ZQSD work, so
    /// QWERTY and AZERTY players are both at home; arrows too.
    fn move_dir() -> (f32, f32) {
        let down = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k)) as i32 as f32;
        let right = down(&[KeyCode::D, KeyCode::Right]) - down(&[KeyCode::A, KeyCode::Q, KeyCode::Left]);
        let south = down(&[KeyCode::S, KeyCode::Down]) - down(&[KeyCode::W, KeyCode::Z, KeyCode::Up]);
        (right, south)
    }

    fn update(&mut self) {
        if self.paused {
            self.fire_requested = false;
        }
        let (move_dir, aim) = (Self::move_dir(), self.mouse_aim());
        for _ in 0..self.clock.ticks(self.paused, TICKS_PER_SECOND) {
            let fire = std::mem::take(&mut self.fire_requested).then_some(self.wavelength);
            let events = self.arena.step(Input { move_dir, fire, aim });
            let now = self.arena.tick();
            self.debris.retain(|d| now.saturating_sub(d.at) < DEBRIS_TICKS);
            for i in events.broken {
                let s = &self.arena.structures()[i];
                self.debris.push(Debris { rect: s.rect(), color: colors::structure_color(s), at: self.arena.tick() });
            }
        }
    }

    /// Direction from the player to the mouse, in map cells. (0, 0) when
    /// the mouse is on the player: the arena then keeps its previous aim.
    fn mouse_aim(&self) -> (f32, f32) {
        let layout = Layout::fit(MAP_WIDTH, MAP_HEIGHT);
        let mouse = layout.screen_to_grid(mouse_position().into());
        let p = self.arena.player();
        let d = mouse - vec2(p.x, p.y);
        if d.length() < 0.5 { (0.0, 0.0) } else { (d.x, d.y) }
    }

    fn draw(&mut self) {
        // Only the map is shown: the absorbing margin around it stays hidden.
        let layout = Layout::fit(MAP_WIDTH, MAP_HEIGHT);
        let arena = &self.arena;
        self.grid.draw(&layout, |x, y| {
            colors::cell_color(arena.value(x, y), arena.local_wavelength(x, y), arena.is_wall(x, y))
        });
        self.draw_structures(&layout);
        self.draw_debris(&layout);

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
        let shot = colors::shot_color(self.wavelength);
        let shot_color = Color::from_rgba(shot[0], shot[1], shot[2], (AIM_ALPHA * 255.0) as u8);
        for edge in self.arena.beam_guide(self.mouse_aim(), self.wavelength, AIM_LENGTH) {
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

        let (left, total) = self.arena.targets_left();
        let status = format!(
            "GAME  |  {}  |  {}  |  {}  |  targets {left}/{total}  |  {} fps",
            if self.paused { "PAUSED" } else { "RUNNING" },
            shot_summary(self.wavelength),
            if p.ready(self.arena.tick()) { "ready to fire" } else { "reloading" },
            get_fps(),
        );
        let help = "ZQSD/WASD/arrows move  mouse aim  Space/click fire  wheel +/- 1-4 wavelength  \
                    P pause  R restart  Esc quit";
        draw_text(&status, 10.0, HUD_HEIGHT - 28.0, 20.0, LIGHTGRAY);
        draw_text(help, 10.0, HUD_HEIGHT - 8.0, 18.0, GRAY);
        self.draw_wavelength_scale(screen_width() - SCALE_WIDTH - 40.0, HUD_HEIGHT - 42.0);
    }

    /// Structures over the grid: their color, its strength bar showing damage, and a
    /// shake while they are being hit. Broken ones are gone.
    fn draw_structures(&self, layout: &Layout) {
        let outline = rgba(hud::STRUCTURE_OUTLINE, 1.0);
        for s in self.arena.structures().iter().filter(|s| !s.is_broken()) {
            let (x0, y0, x1, y1) = s.rect();
            let (dx, dy) = hud::structure_shake(s, self.arena.tick());
            let corner = layout.grid_to_screen((x0 as f32 + dx, y0 as f32 + dy));
            let size = vec2((x1 - x0) as f32, (y1 - y0) as f32) * layout.cell;
            draw_rectangle(corner.x, corner.y, size.x, size.y, rgba(colors::structure_color(s), 1.0));
            draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 2.0, outline);
            if s.is_breakable() {
                let bar_h = hud::STRENGTH_BAR_HEIGHT * layout.cell;
                let bar_y = corner.y - (hud::STRENGTH_BAR_GAP + hud::STRENGTH_BAR_HEIGHT) * layout.cell;
                draw_rectangle(corner.x, bar_y, size.x, bar_h, rgba(hud::STRENGTH_BAR_BACK, 1.0));
                let left = size.x * (1.0 - s.damage());
                draw_rectangle(corner.x, bar_y, left, bar_h, rgba(hud::STRENGTH_BAR, 1.0));
            }
        }
    }

    /// Breaking structures: a flash of their color that spreads and fades.
    fn draw_debris(&self, layout: &Layout) {
        let now = self.arena.tick();
        for d in &self.debris {
            let t = now.saturating_sub(d.at) as f32 / DEBRIS_TICKS as f32;
            let (x0, y0, x1, y1) = d.rect;
            let grow = DEBRIS_SPREAD * t;
            let corner = layout.grid_to_screen((x0 as f32 - grow, y0 as f32 - grow));
            let size = vec2((x1 - x0) as f32 + 2.0 * grow, (y1 - y0) as f32 + 2.0 * grow) * layout.cell;
            draw_rectangle(corner.x, corner.y, size.x, size.y, rgba([255, 255, 255, 255], 0.5 * (1.0 - t)));
            draw_rectangle_lines(corner.x, corner.y, size.x, size.y, 3.0, rgba(d.color, 1.0 - t));
        }
    }

    /// The colors of the whole weapon range, high frequency on the left,
    /// with a mark on the selected wavelength: the key to the waves' colors.
    fn draw_wavelength_scale(&self, x: f32, y: f32) {
        let steps = 40;
        let span = MAX_SHOT_WAVELENGTH - MIN_WAVELENGTH;
        for k in 0..steps {
            let w = MIN_WAVELENGTH + span * (k as f32 + 0.5) / steps as f32;
            let [r, g, b, _] = colors::shot_color(w);
            let step = SCALE_WIDTH / steps as f32;
            draw_rectangle(x + k as f32 * step, y, step + 0.5, 12.0, Color::from_rgba(r, g, b, 255));
        }
        let mark = x + SCALE_WIDTH * (self.wavelength - MIN_WAVELENGTH) / span;
        draw_rectangle(mark - 2.0, y - 3.0, 4.0, 18.0, OUTLINE);
        draw_rectangle(mark - 1.0, y - 2.0, 2.0, 16.0, WHITE);
        draw_text("high", x - 34.0, y + 11.0, 16.0, GRAY);
        draw_text("low", x + SCALE_WIDTH + 6.0, y + 11.0, 16.0, GRAY);
    }
}
