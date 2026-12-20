// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, a player moves around a battlefield and fires
//! wave bursts at a chosen frequency.
//!
//! Version 1: one player and static structures. The structures will become
//! destructible by resonance in a later version, which is why the wavelength
//! of each shot is a choice.
//!
//! The visible map is surrounded by a hidden absorbing margin: waves leave
//! the map as if it were open ground, and the whole map is playable.
//! Positions are in map cells; the field is larger by `MARGIN` on each side.

use crate::{Burst, MIN_WAVELENGTH, WaveField};

/// Width of the visible map, in cells.
pub const MAP_WIDTH: usize = 320;
/// Height of the visible map, in cells.
pub const MAP_HEIGHT: usize = 200;
/// Hidden absorbing layer around the map, in cells. Thick and gentle so even
/// the longest wavelength leaves with little echo (about 10% at λ = 48).
pub const MARGIN: usize = 48;
const MARGIN_DAMPING: f32 = 0.06;

/// Player speed in cells per tick: well below the wave speed, so a burst
/// always outruns its shooter.
pub const PLAYER_SPEED: f32 = 0.15;
/// Half-size of the player's body, in cells: the cross drawn on screen fits
/// in it, and walls keep it at that distance.
pub const PLAYER_RADIUS: f32 = 2.0;
/// Peak value of a shot's source signal.
pub const BURST_AMPLITUDE: f32 = 1.5;
/// Oscillations per shot. The weapon reloads while they are emitted, so a
/// shot takes `BURST_CYCLES` periods: low frequencies fire more slowly.
pub const BURST_CYCLES: f32 = 3.0;
/// Longest wavelength the weapon can fire, in cells.
pub const MAX_SHOT_WAVELENGTH: f32 = 48.0;

/// What the player asks for during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Movement direction, any length (normalized here). (0, 0) stands still.
    pub move_dir: (f32, f32),
    /// Fire a burst at this wavelength (cells), clamped to the weapon's
    /// range. Ignored while reloading.
    pub fire: Option<f32>,
}

/// The player's position, in map cells (continuous).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Column, from the map's left edge.
    pub x: f32,
    /// Row, from the map's top edge.
    pub y: f32,
}

/// The game state: wave field, map and player.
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
    pub fn new() -> Self {
        let mut field = WaveField::new(MAP_WIDTH + 2 * MARGIN, MAP_HEIGHT + 2 * MARGIN);
        field.set_absorbing_edges(true);
        field.set_sponge(MARGIN, MARGIN_DAMPING);
        let mut arena = Self { field, player: Player { x: 48.0, y: 100.0 }, ready_at: 0, reload: 0 };
        // Structures, in map cells: (left, top, right, bottom), exclusive.
        for rect in [(240, 40, 252, 70), (259, 90, 272, 112), (240, 130, 252, 160)] {
            arena.fill_rect(rect);
        }
        arena
    }

    /// The whole wave field, margin included. The map starts at `map_origin`.
    pub fn field(&self) -> &WaveField {
        &self.field
    }

    /// Field cell of the map's top-left corner.
    pub fn map_origin(&self) -> (usize, usize) {
        (MARGIN, MARGIN)
    }

    /// Whether a map cell is a wall.
    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        x < MAP_WIDTH && y < MAP_HEIGHT && self.field.is_wall(x + MARGIN, y + MARGIN)
    }

    /// Wave value at a map cell.
    pub fn value(&self, x: usize, y: usize) -> f32 {
        self.field.values()[(y + MARGIN) * self.field.width() + x + MARGIN]
    }

    /// Where the player is now.
    pub fn player(&self) -> Player {
        self.player
    }

    /// Whether the weapon can fire this tick.
    pub fn ready(&self) -> bool {
        self.field.tick() >= self.ready_at
    }

    /// Reload left, from 1 (just fired) to 0 (ready).
    pub fn reload_left(&self) -> f32 {
        if self.ready() { 0.0 } else { (self.ready_at - self.field.tick()) as f32 / self.reload as f32 }
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) {
        self.move_player(input.move_dir);
        if let Some(wavelength) = input.fire
            && self.ready()
        {
            // The burst stays on the cell it was fired from while the
            // player moves on (see the open questions in docs/ROADMAP.md).
            let (x, y) = (self.player.x as usize + MARGIN, self.player.y as usize + MARGIN);
            let burst = Burst {
                amplitude: BURST_AMPLITUDE,
                cycles: BURST_CYCLES,
                ..Burst::new(x, y, wavelength.clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH))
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
        let Player { x, y } = self.player;
        if self.fits(x + dx, y) {
            self.player.x += dx;
        }
        let x = self.player.x;
        if self.fits(x, y + dy) {
            self.player.y += dy;
        }
    }

    /// Whether the player's body fits at (x, y): on the map, off the walls.
    /// Samples one point per cell across the body, so even one-cell walls
    /// are caught.
    fn fits(&self, x: f32, y: f32) -> bool {
        let r = PLAYER_RADIUS;
        if x - r < 0.0 || y - r < 0.0 || x + r >= MAP_WIDTH as f32 || y + r >= MAP_HEIGHT as f32 {
            return false;
        }
        let steps = (2.0 * r).ceil() as usize;
        (0..=steps).all(|j| {
            (0..=steps).all(|i| {
                let px = x - r + 2.0 * r * i as f32 / steps as f32;
                let py = y - r + 2.0 * r * j as f32 / steps as f32;
                !self.is_wall(px as usize, py as usize)
            })
        })
    }

    fn fill_rect(&mut self, (x0, y0, x1, y1): (usize, usize, usize, usize)) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.field.set_wall(x + MARGIN, y + MARGIN, true);
            }
        }
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moving(dir: (f32, f32)) -> Input {
        Input { move_dir: dir, fire: None }
    }

    fn firing(wavelength: f32) -> Input {
        Input { move_dir: (0.0, 0.0), fire: Some(wavelength) }
    }

    #[test]
    fn player_moves_at_the_same_speed_in_every_direction() {
        for dir in [(1.0, 0.0), (0.0, -3.0), (1.0, 1.0)] {
            let mut a = Arena::new();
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
    fn player_body_stops_at_walls_and_slides_along_them() {
        let mut a = Arena::new();
        let p = a.player();
        let wall_x = p.x as usize + 8;
        for y in 0..MAP_HEIGHT {
            a.fill_rect((wall_x, y, wall_x + 1, y + 1)); // a one-cell-thin wall
        }
        for _ in 0..300 {
            a.step(moving((1.0, 1.0)));
        }
        let end = a.player();
        assert!(end.x + PLAYER_RADIUS < wall_x as f32, "body overlaps the wall: {end:?}");
        assert!(end.y > p.y + 20.0, "did not slide: {end:?}");
    }

    #[test]
    fn player_stays_on_the_map_in_every_corner() {
        for dir in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let mut a = Arena::new();
            for _ in 0..3000 {
                a.step(moving(dir));
            }
            let p = a.player();
            let r = PLAYER_RADIUS;
            assert!(p.x - r >= 0.0 && p.y - r >= 0.0, "{dir:?}: {p:?}");
            assert!(p.x + r < MAP_WIDTH as f32 && p.y + r < MAP_HEIGHT as f32, "{dir:?}: {p:?}");
        }
    }

    #[test]
    fn map_has_structures_and_a_free_start() {
        let a = Arena::new();
        let walls = (0..MAP_HEIGHT).flat_map(|y| (0..MAP_WIDTH).map(move |x| (x, y)));
        assert!(walls.filter(|&(x, y)| a.is_wall(x, y)).count() > 500);
        let p = a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn firing_waits_for_the_reload() {
        let mut a = Arena::new();
        a.step(firing(16.0));
        let reload = a.reload;
        assert_eq!(reload, 96);
        assert!(!a.ready());
        for _ in 1..reload {
            a.step(firing(16.0)); // held trigger: ignored until reloaded
            assert!(a.field().bursts().count() <= 1);
        }
        assert!(a.ready());
        a.step(firing(16.0));
        assert!(!a.ready(), "should have fired again");
    }

    #[test]
    fn reload_lasts_the_shot_and_wavelength_is_clamped() {
        // Reload = BURST_CYCLES periods = 3 · (λ / speed) = 6λ ticks.
        for (asked, fired) in [(1.0, MIN_WAVELENGTH), (16.0, 16.0), (1000.0, MAX_SHOT_WAVELENGTH)] {
            let mut a = Arena::new();
            a.step(firing(asked));
            assert_eq!(a.reload, (6.0 * fired) as u64, "asked {asked}");
        }
    }

    /// Wave value in front of the middle structure, tick by tick, after
    /// one shot from the start position.
    fn probe_series(field: &mut WaveField, source: (usize, usize), probe: (usize, usize), wavelength: f32) -> Vec<f32> {
        field.fire(Burst { amplitude: BURST_AMPLITUDE, ..Burst::new(source.0, source.1, wavelength) });
        (0..800)
            .map(|_| {
                field.step();
                field.values()[probe.1 * field.width() + probe.0]
            })
            .collect()
    }

    #[test]
    fn map_edges_send_back_little_echo() {
        // The shot as received in front of the middle structure, compared
        // with the same shot on open ground (a field so large that its own
        // edges are out of reach during the test).
        for (wavelength, max_echo) in [(16.0, 0.06), (48.0, 0.15)] {
            let mut map = Arena::new().field;
            for y in 0..map.height() {
                for x in 0..map.width() {
                    map.set_wall(x, y, false); // structures aside: edges only
                }
            }
            let (src, probe) = ((48 + MARGIN, 100 + MARGIN), (255 + MARGIN, 100 + MARGIN));
            let on_map = probe_series(&mut map, src, probe, wavelength);
            let mut open = WaveField::new(900, 900);
            let open_ground = probe_series(&mut open, (300, 450), (507, 450), wavelength);

            let diff: f32 = on_map.iter().zip(&open_ground).map(|(a, b)| (a - b).powi(2)).sum();
            let reference: f32 = open_ground.iter().map(|b| b * b).sum();
            let echo = (diff / reference).sqrt();
            assert!(echo < max_echo, "λ {wavelength}: echo {echo}");
        }
    }

    #[test]
    fn a_shot_reaches_the_structures() {
        let mut a = Arena::new();
        a.step(firing(16.0));
        // In front of the middle structure, ~ 207 cells away: at 0.5 cells
        // per tick the front gets there in ~ 420 ticks.
        let mut peak: f32 = 0.0;
        for _ in 0..700 {
            a.step(Input::default());
            peak = peak.max(a.value(255, 100).abs());
        }
        assert!(peak > 0.05, "peak {peak}");
    }
}
