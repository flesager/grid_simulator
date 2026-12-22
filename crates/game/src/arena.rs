// SPDX-License-Identifier: GPL-3.0-or-later
//! Game mode: the player's ship moves on the map and fires wave bursts
//! from its two cannons.

use game::MapSource;
use game::colors;
use game::hud::{self, BARREL_WIDTH, OUTLINE_ALPHA};
use game::keys::Keys;
use macroquad::prelude::*;
use sim::TICKS_PER_SECOND;
use sim::arena::{Arena, Input};
use sim::footprint::{Footprint, Side};
use sim::tuning::SHOT_LEVELS;
use sim::tuning::{KONAMI_HULL, PLAYER_HULL};

use crate::controls::{Aim, Commands, Controls};
use crate::view::{BACKGROUND, FixedStep, GridImage, HUD_HEIGHT, HUD_SHADE, Layout};

const PLAYER: Color = rgba(hud::PLAYER, 1.0);
const OUTLINE: Color = rgba(hud::OUTLINE, OUTLINE_ALPHA);

/// A shared color, at an opacity.
const fn rgba([r, g, b, _]: [u8; 4], alpha: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, alpha)
}

/// How long the view flashes red when the ship is rammed, and how long a
/// new wave's banner stays, in ticks.
const HIT_FLASH_TICKS: u64 = 30;
const WAVE_BANNER_TICKS: u64 = 360;

/// HUD wavelength bar: width in pixels.
const SCALE_WIDTH: f32 = 170.0;

pub struct ArenaView {
    /// Where the map comes from: a restart draws a new random one, or
    /// plays the same file again.
    source: MapSource,
    arena: Arena,
    /// The highest wave reached since the game window opened.
    best_wave: u32,
    /// The tick the ship was last rammed at, for a red flash.
    hit_at: Option<u64>,
    /// The wave that came last and when, for its banner.
    wave_came: Option<(u32, u64)>,
    /// When the Konami code was typed this game, for its banner (once per
    /// game).
    konami_at: Option<u64>,
    grid: GridImage,
    controls: Controls,
    /// The help line of the HUD, naming the keys in use.
    help: String,
    /// The cannons' triggers held this frame (left, right): the HUD shows
    /// them.
    triggers: [bool; 2],
    /// Triggers pressed since the last tick, kept until a tick sees them
    /// so that a click is never lost on a frame that runs no tick.
    pressed: [bool; 2],
    paused: bool,
    /// Whether it was paused when the menu opened.
    paused_before_menu: bool,
    clock: FixedStep,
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
    /// A game in waves on the map `source` gives (checked: see
    /// `Map::check`).
    pub fn new(source: MapSource, best_wave: u32, keys: &Keys) -> Self {
        let arena = Self::start(&source);
        Self {
            source,
            best_wave,
            hit_at: None,
            wave_came: None,
            konami_at: None,
            grid: GridImage::default(),
            arena,
            help: keys.help(),
            controls: {
                // The click on Play does not fire.
                let mut controls = Controls::default();
                controls.set_keys(keys.clone());
                controls.ignore_held_fire();
                controls
            },
            triggers: [false; 2],
            pressed: [false; 2],
            paused: false,
            paused_before_menu: false,
            clock: FixedStep::default(),
            debris: Vec::new(),
        }
    }

    /// The highest wave reached so far.
    pub fn best_wave(&self) -> u32 {
        self.best_wave
    }

    /// Pauses the game for the menu, minding whether it was paused already.
    pub fn pause_for_menu(&mut self) {
        self.paused_before_menu = self.paused;
        self.paused = true;
        self.pressed = [false; 2];
    }

    /// Takes the game up again after the menu, paused if it was, with the
    /// keys as the settings now have them. The triggers held (the click on
    /// Continue) are ignored until let go.
    pub fn resume_from_menu(&mut self, keys: &Keys) {
        self.controls.set_keys(keys.clone());
        self.help = keys.help();
        self.paused = self.paused_before_menu;
        self.controls.ignore_held_fire();
    }

    /// Whether the game is over (the ship's hull is gone).
    pub fn is_over(&self) -> bool {
        self.arena.is_over()
    }

    /// Where the next game's map comes from (see `MapSource::next`).
    pub fn next_source(&self) -> MapSource {
        self.source.next()
    }

    /// Runs one frame: input, simulation, drawing. The view is placed once,
    /// at the start of the frame, so that aiming and drawing agree. Returns
    /// false when the player asks for the menu (Esc): the frame is drawn
    /// still, without a tick.
    pub fn frame(&mut self) -> bool {
        let commands = self.controls.read();
        let layout = self.layout();
        let aim = self.aim(&layout, commands.aim);
        if commands.menu {
            self.draw(&layout, aim);
            return false;
        }
        self.apply(&commands);
        self.update(commands.move_dir, aim, commands.fire);
        self.draw(&layout, aim);
        true
    }

    /// A new game on `source`'s map, in waves of enemies.
    fn start(source: &MapSource) -> Arena {
        // To play the same game again (see the snapshot tool's --generate).
        eprintln!("game: seed {}", source.seed());
        let mut arena = Arena::from_map(&source.map());
        arena.start_waves(source.wave_seed());
        arena
    }

    /// The view: one screen of the map, following the player.
    fn layout(&self) -> Layout {
        let p = self.arena.player();
        Layout::following((self.arena.width(), self.arena.height()), (p.x, p.y))
    }

    /// Pause, restart and the triggers.
    fn apply(&mut self, commands: &Commands) {
        if commands.pause {
            self.paused = !self.paused;
            // A press just before the pause is dropped, not kept for the
            // resume.
            self.pressed = [false; 2];
        }
        if commands.restart {
            // A new game: nothing of the old one carries over, but the
            // best wave.
            self.source = self.source.next();
            self.hit_at = None;
            self.wave_came = None;
            self.konami_at = None;
            self.controls.reset_konami();
            self.arena = Self::start(&self.source);
            self.debris.clear();
            self.pressed = [false; 2];
            self.paused = false;
        }
        if commands.konami && self.konami_at.is_none() && !self.arena.is_over() {
            self.arena.add_hull(KONAMI_HULL);
            self.konami_at = Some(self.arena.tick());
        }
        if !self.paused {
            self.triggers = commands.fire;
            self.pressed = [0, 1].map(|k| self.pressed[k] || commands.fire[k]);
        }
    }

    fn update(&mut self, move_dir: (f32, f32), aim: (f32, f32), held: [bool; 2]) {
        for _ in 0..self.clock.ticks(self.paused, TICKS_PER_SECOND) {
            let fire = [0, 1].map(|k| held[k] || self.pressed[k]);
            self.pressed = [false; 2];
            let events = self.arena.step(Input { move_dir, fire, aim });
            if let Some(n) = events.wave {
                self.best_wave = self.best_wave.max(n);
                self.wave_came = Some((n, self.arena.tick()));
            }
            if events.hit {
                self.hit_at = Some(self.arena.tick());
            }
            let now = self.arena.tick();
            self.debris.retain(|d| now.saturating_sub(d.at) < DEBRIS_TICKS);
            for i in events.broken {
                let s = &self.arena.structures()[i];
                let (shape, at_cell, at) = (s.shape().clone(), s.position(), self.arena.tick());
                self.debris.push(Debris { shape, at_cell, color: colors::structure_color(s), at });
            }
        }
    }

    /// The aim as a direction from the player, in map cells. (0, 0) when
    /// the pointer is on the player: the arena then keeps its previous aim.
    fn aim(&self, layout: &Layout, aim: Aim) -> (f32, f32) {
        match aim {
            Aim::Direction(d) => d,
            Aim::Pointer(pointer) => {
                let p = self.arena.player();
                let d = layout.screen_to_grid(pointer) - vec2(p.x, p.y);
                if d.length() < 0.5 { (0.0, 0.0) } else { (d.x, d.y) }
            }
        }
    }

    fn draw(&mut self, layout: &Layout, aim: (f32, f32)) {
        // Only the view is shown: the rest of the map, and the absorbing
        // margin around it, stay hidden.
        let arena = &self.arena;
        self.grid.draw(layout, |x, y| {
            colors::cell_color(arena.value(x, y), arena.local_wavelength(x, y), arena.is_wall(x, y))
        });
        self.draw_structures(layout);
        self.draw_debris(layout);

        // A light trace where the ship fires, following the mouse even
        // while paused, then the ship.
        for (from, to, alpha) in hud::aim_trace(&self.arena, aim) {
            let (from, to) = (layout.grid_to_screen(from), layout.grid_to_screen(to));
            draw_line(from.x, from.y, to.x, to.y, 3.5, rgba(hud::OUTLINE, OUTLINE_ALPHA * alpha));
            draw_line(from.x, from.y, to.x, to.y, 1.5, rgba(hud::TRACE, alpha));
        }
        self.draw_ship(layout);

        // Whatever was drawn past the view's edges goes under the frame.
        layout.mask_outside(BACKGROUND);
        self.draw_target_arrows(layout);

        self.draw_wave_banner(layout);
        let left = self.arena.enemies_left();
        let wave = self.arena.waves().map_or(0, |w| w.number());
        let hull = self.arena.player().hull();
        let [left_cannon, right_cannon] =
            self.arena.player().cannons().map(|c| hud::cannon_status(&c, self.arena.tick()));
        // Kept short enough to end before the level scale on the right.
        let status = format!(
            "{}wave {wave} (best {})  |  enemies {left}  |  hull {}{}  |  {left_cannon}  |  {right_cannon}  |  {} fps",
            if self.paused { "PAUSED  |  " } else { "" },
            self.best_wave,
            "#".repeat(hull as usize),
            ".".repeat(PLAYER_HULL.saturating_sub(hull) as usize),
            get_fps(),
        );
        let help = &self.help;
        draw_rectangle(0.0, 0.0, screen_width(), HUD_HEIGHT, Color::new(0.0, 0.0, 0.0, HUD_SHADE));
        draw_text(&status, 10.0, HUD_HEIGHT - 28.0, 18.0, LIGHTGRAY);
        draw_text(help, 10.0, HUD_HEIGHT - 8.0, 18.0, GRAY);
        self.draw_wavelength_scale(screen_width() - SCALE_WIDTH - 40.0, HUD_HEIGHT - 42.0);
    }

    /// In the middle of the view: the countdown to the next wave, or the
    /// end of the game.
    fn draw_wave_banner(&self, layout: &Layout) {
        let tick = self.arena.tick();
        // Rammed: the view flashes red for a moment.
        if let Some(at) = self.hit_at.filter(|&at| tick < at + HIT_FLASH_TICKS) {
            let fade = 1.0 - (tick - at) as f32 / HIT_FLASH_TICKS as f32;
            let size = vec2(layout.view.0 as f32, layout.view.1 as f32) * layout.cell;
            draw_rectangle(layout.origin.x, layout.origin.y, size.x, size.y, Color::new(0.9, 0.1, 0.1, 0.35 * fade));
        }
        let text = if self.arena.is_over() {
            let wave = self.arena.waves().map_or(0, |w| w.number());
            let seed = self.source.seed();
            format!("GAME OVER  -  wave {wave}  -  best {}  -  seed {seed}  -  R to play again", self.best_wave)
        } else if self.konami_at.is_some_and(|at| tick < at + WAVE_BANNER_TICKS) {
            format!("KONAMI!  +{KONAMI_HULL} hull")
        } else if let Some((n, _)) = self.wave_came.filter(|&(_, at)| tick < at + WAVE_BANNER_TICKS) {
            format!("WAVE {n}")
        } else if let Some(at) = self.arena.waves().and_then(|w| w.next_at()) {
            let n = self.arena.waves().map_or(1, |w| w.number() + 1);
            let seconds = at.saturating_sub(self.arena.tick()) as f64 / TICKS_PER_SECOND;
            format!("wave {n} in {:.0}", seconds.ceil())
        } else {
            return;
        };
        let size = 32.0;
        let width = measure_text(&text, None, size as u16, 1.0).width;
        let view = vec2(layout.view.0 as f32, layout.view.1 as f32) * layout.cell;
        let (x, y) = (layout.origin.x + (view.x - width) / 2.0, layout.origin.y + view.y * 0.3);
        draw_text(&text, x + 2.0, y + 2.0, size, BLACK);
        draw_text(&text, x, y, size, WHITE);
    }

    /// The player's ship: its hull, and a cannon on each side whose barrel
    /// fills with its color as it reloads.
    fn draw_ship(&self, layout: &Layout) {
        let look = hud::ship_look(self.arena.player(), self.arena.tick());
        let [nose, rear_left, rear_right] = look.hull.map(|p| layout.grid_to_screen(p));
        draw_triangle(nose, rear_left, rear_right, PLAYER);
        draw_triangle_lines(nose, rear_left, rear_right, 2.0, OUTLINE);
        let width = (BARREL_WIDTH * layout.cell).max(3.0);
        for cannon in &look.cannons {
            let (from, to) = (layout.grid_to_screen(cannon.from), layout.grid_to_screen(cannon.to));
            draw_line(from.x, from.y, to.x, to.y, width + 2.0, OUTLINE);
            draw_line(from.x, from.y, to.x, to.y, width, rgba(hud::BARREL, 1.0));
            let filled = from + (to - from) * cannon.loaded;
            draw_line(from.x, from.y, filled.x, filled.y, width, rgba(cannon.color, 1.0));
        }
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
            if let Some((x, y, w, h)) = look.core.map(rect) {
                draw_rectangle(x, y, w, h, rgba(hud::BARREL, 1.0));
            }
            if let Some((center, radius)) = look.ring {
                let center = layout.grid_to_screen(center);
                draw_circle_lines(center.x, center.y, radius * layout.cell, 3.0, rgba(hud::SHIELD, 0.9));
            }
            if let Some((bar, filled)) = look.bar {
                let (x, y, w, h) = rect(bar);
                draw_rectangle(x, y, w, h, rgba(hud::STRENGTH_BAR_BACK, 1.0));
                draw_rectangle(x, y, w * filled, h, rgba(hud::STRENGTH_BAR, 1.0));
            }
        }
    }

    /// Arrows at the view's edge toward targets out of view, in their color.
    fn draw_target_arrows(&self, layout: &Layout) {
        let p = self.arena.player();
        // The view below the HUD's band, where arrows show.
        let hidden = ((HUD_HEIGHT - layout.origin.y).max(0.0) / layout.cell).ceil();
        let corner = (layout.camera.0, layout.camera.1 + hidden);
        let size = (layout.view.0, layout.view.1.saturating_sub(hidden as usize));
        for s in self.arena.structures().iter().filter(|s| s.is_breakable() && !s.is_broken()) {
            let Some(arrow) = hud::target_arrow(corner, size, (p.x, p.y), s.bounds()) else { continue };
            let [tip, left, right] = arrow.corners().map(|c| layout.grid_to_screen(c));
            draw_triangle(tip, left, right, rgba(colors::structure_color(s), 1.0));
            draw_triangle_lines(tip, left, right, 2.0, OUTLINE);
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

    /// The three levels' colors, high frequency on the left, with what
    /// fires each and a frame around the one firing: the key to the waves'
    /// colors.
    fn draw_wavelength_scale(&self, x: f32, y: f32) {
        let width = SCALE_WIDTH / SHOT_LEVELS.len() as f32;
        // What fires each level, under its color; framed while it fires.
        let inputs = ["left", "both/mid", "right"];
        let firing = hud::level_fired(self.arena.player().cannons(), &self.triggers);
        for (k, &wavelength) in SHOT_LEVELS.iter().enumerate() {
            let left = x + k as f32 * width;
            draw_rectangle(left, y, width - 2.0, 12.0, rgba(colors::shot_color(wavelength), 1.0));
            if firing == Some(k) {
                draw_rectangle_lines(left - 2.0, y - 3.0, width + 2.0, 18.0, 2.0, WHITE);
            }
            draw_text(inputs[k], left, y + 30.0, 14.0, GRAY);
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
