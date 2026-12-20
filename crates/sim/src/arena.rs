// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, a player moves around a battlefield and fires
//! wave bursts at a chosen frequency.
//!
//! Version 1: one player and static structures. The structures will become
//! destructible by resonance in a later version, which is why the wavelength
//! of each shot is a choice.

use crate::{Burst, MIN_WAVELENGTH, WaveField};

/// Player speed in cells per tick: well below the wave speed, so a burst
/// always outruns its shooter.
pub const PLAYER_SPEED: f32 = 0.15;
pub const BURST_AMPLITUDE: f32 = 1.5;
pub const BURST_CYCLES: f32 = 3.0;
pub const MAX_WAVELENGTH: f32 = 48.0;

/// What the player asks for during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Movement direction, any length (normalized here). (0, 0) stands still.
    pub move_dir: (f32, f32),
    /// Fire a burst at this wavelength (cells). Ignored while reloading.
    pub fire: Option<f32>,
}

/// A position in continuous grid coordinates (cells).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub x: f32,
    pub y: f32,
}

impl Player {
    pub fn cell(&self) -> (usize, usize) {
        (self.x as usize, self.y as usize)
    }
}

pub struct Arena {
    field: WaveField,
    player: Player,
    /// Tick at which the player can fire again, and the length of the
    /// current reload (for the HUD gauge).
    ready_at: u64,
    reload: u64,
}

impl Arena {
    /// The version 1 map: the player on the left, structures on the right.
    pub fn new(width: usize, height: usize) -> Self {
        let mut field = WaveField::new(width, height);
        field.set_absorbing_edges(true);
        let (w, h) = (width as f32, height as f32);
        // Structures as fractions of the map, so any size works.
        for (x0, y0, x1, y1) in [(0.75, 0.20, 0.79, 0.35), (0.81, 0.45, 0.85, 0.56), (0.75, 0.65, 0.79, 0.80)] {
            fill_rect(&mut field, (x0 * w) as usize, (y0 * h) as usize, (x1 * w) as usize, (y1 * h) as usize);
        }
        let player = Player { x: w * 0.15, y: h * 0.5 };
        Self { field, player, ready_at: 0, reload: 0 }
    }

    pub fn field(&self) -> &WaveField {
        &self.field
    }

    pub fn player(&self) -> Player {
        self.player
    }

    pub fn ready(&self) -> bool {
        self.field.tick() >= self.ready_at
    }

    /// Reload left, from 1 (just fired) to 0 (ready).
    pub fn reload_left(&self) -> f32 {
        if self.ready() {
            0.0
        } else {
            (self.ready_at - self.field.tick()) as f32 / self.reload as f32
        }
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) {
        self.move_player(input.move_dir);
        if let Some(wavelength) = input.fire
            && self.ready()
        {
            let (x, y) = self.player.cell();
            let burst = Burst {
                amplitude: BURST_AMPLITUDE,
                cycles: BURST_CYCLES,
                ..Burst::new(x, y, wavelength.clamp(MIN_WAVELENGTH, MAX_WAVELENGTH))
            };
            // One burst at a time: the weapon is busy while it emits.
            self.reload = burst.duration();
            self.ready_at = self.field.tick() + self.reload;
            self.field.fire(burst);
        }
        self.field.step();
    }

    /// Moves one tick's worth along `dir`. Each axis is tried on its own,
    /// so pushing diagonally into a wall slides along it.
    fn move_player(&mut self, (dx, dy): (f32, f32)) {
        let len = dx.hypot(dy);
        if len < 1e-6 {
            return;
        }
        let (dx, dy) = (dx / len * PLAYER_SPEED, dy / len * PLAYER_SPEED);
        let p = &mut self.player;
        if walkable(&self.field, p.x + dx, p.y) {
            p.x += dx;
        }
        if walkable(&self.field, p.x, p.y + dy) {
            p.y += dy;
        }
    }
}

/// Inside the map, off the border row, and not in a wall.
fn walkable(field: &WaveField, x: f32, y: f32) -> bool {
    let (w, h) = (field.width() as f32, field.height() as f32);
    x >= 1.0 && y >= 1.0 && x < w - 1.0 && y < h - 1.0 && !field.is_wall(x as usize, y as usize)
}

fn fill_rect(field: &mut WaveField, x0: usize, y0: usize, x1: usize, y1: usize) {
    for y in y0..y1 {
        for x in x0..x1 {
            field.set_wall(x, y, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(dir: (f32, f32)) -> Input {
        Input { move_dir: dir, fire: None }
    }

    #[test]
    fn player_moves_at_the_same_speed_in_every_direction() {
        for dir in [(1.0, 0.0), (0.0, -3.0), (1.0, 1.0)] {
            let mut a = Arena::new(320, 200);
            let start = a.player();
            for _ in 0..100 {
                a.step(moving(dir));
            }
            let end = a.player();
            let dist = (end.x - start.x).hypot(end.y - start.y);
            assert!((dist - 100.0 * PLAYER_SPEED).abs() < 1e-3, "{dir:?}: {dist}");
        }
    }

    #[test]
    fn player_stops_at_walls_and_slides_along_them() {
        let mut a = Arena::new(320, 200);
        let p = a.player();
        let wall_x = p.x as usize + 5;
        for y in 0..200 {
            a.field.set_wall(wall_x, y, true);
        }
        for _ in 0..200 {
            a.step(moving((1.0, 1.0)));
        }
        let end = a.player();
        assert!(end.x < wall_x as f32, "went through: {end:?}");
        assert!(end.y > p.y + 10.0, "did not slide: {end:?}");
    }

    #[test]
    fn player_stays_on_the_map() {
        let mut a = Arena::new(60, 40);
        for _ in 0..2000 {
            a.step(moving((-1.0, -1.0)));
        }
        let p = a.player();
        assert!(p.x >= 1.0 && p.y >= 1.0, "{p:?}");
    }

    #[test]
    fn firing_waits_for_the_reload() {
        let mut a = Arena::new(320, 200);
        let fire = Input { move_dir: (0.0, 0.0), fire: Some(16.0) };
        a.step(fire);
        let reload = a.reload;
        assert_eq!(reload, 96);
        assert!(!a.ready());
        for _ in 1..reload {
            a.step(fire); // held trigger: ignored until reloaded
            assert!(a.field().bursts().count() <= 1);
        }
        assert!(a.ready());
        a.step(fire);
        assert!(!a.ready(), "should have fired again");
    }

    #[test]
    fn a_shot_reaches_the_structures() {
        let mut a = Arena::new(320, 200);
        a.step(Input { move_dir: (0.0, 0.0), fire: Some(16.0) });
        // The middle structure is ~ 0.66 · 320 = 211 cells away: at 0.5
        // cells per tick the front gets there in ~ 420 ticks.
        let probe_x = (0.80 * 320.0) as usize;
        let mut peak: f32 = 0.0;
        for _ in 0..700 {
            a.step(Input::default());
            peak = peak.max(a.field().values()[100 * 320 + probe_x].abs());
        }
        assert!(peak > 0.02, "peak {peak}");
    }
}
