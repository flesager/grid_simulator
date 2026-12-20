// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, a unit moves around a battlefield and fires
//! wave bursts at a chosen frequency.
//!
//! Version 1: one unit (the player) and static structures. The structures
//! will become destructible by resonance in a later version, which is why
//! the wavelength of each shot is a choice.
//!
//! Shots are beams aimed by the player: low frequencies fan out wide (about
//! 120° at the longest wavelength), high frequencies go nearly straight
//! (about 22° at the shortest). See `weapon`.
//!
//! The visible map is surrounded by a hidden absorbing margin: waves leave
//! the map as if it were open ground, and the whole map is playable.
//! Positions are in map cells; the field is larger by `MARGIN` on each side.

use crate::weapon::{
    BURST_AMPLITUDE, BURST_CYCLES, MAX_SHOT_WAVELENGTH, beam_angle_deg, beam_aperture, near_field_spread,
    shot_wavelength,
};
use crate::{Burst, MIN_WAVELENGTH, Spectrum, WaveField};

/// Width of the visible map, in cells.
pub const MAP_WIDTH: usize = 320;
/// Height of the visible map, in cells.
pub const MAP_HEIGHT: usize = 200;
/// Hidden absorbing layer around the map, in cells. Thick and gentle so even
/// the longest wavelength leaves with little echo (about 10% at λ = 48).
pub(crate) const MARGIN: usize = 48;
const MARGIN_DAMPING: f32 = 0.06;

/// Unit speed in cells per tick: well below the wave speed, so a burst
/// always outruns its shooter.
pub const UNIT_SPEED: f32 = 0.15;
/// Half-size of a unit's body, in cells: the cross drawn on screen fits in
/// it, and walls keep it at that distance.
pub const UNIT_RADIUS: f32 = 2.0;
/// How far ahead of a unit's center its beam starts, in cells: at the tip
/// of the cross.
const MUZZLE: f32 = UNIT_RADIUS + 1.0;
/// Step used to pull the muzzle back from a wall, in cells.
const MUZZLE_STEP: f32 = 0.25;

/// The version 1 map: where the player starts, and the structures, as
/// (left, top, right, bottom) rectangles in map cells, right and bottom
/// exclusive.
const V1_START: (f32, f32) = (48.0, 100.0);
const V1_STRUCTURES: [Rect; 3] = [(240, 40, 252, 70), (259, 90, 272, 112), (240, 130, 252, 160)];

/// A rectangle of map cells: (left, top, right, bottom), right and bottom
/// exclusive.
pub type Rect = (usize, usize, usize, usize);

/// What the player asks for during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Movement direction, any length (normalized here). (0, 0) stands still.
    pub move_dir: (f32, f32),
    /// Fire a burst at this wavelength (cells), clamped to the weapon's
    /// range. Ignored while reloading.
    pub fire: Option<f32>,
    /// Where the player aims, as a direction from the player (any length,
    /// for example toward the mouse). (0, 0) keeps the previous aim.
    pub aim: (f32, f32),
}

/// What happened during one tick, for the display to react to. Positions
/// in map cells, like the rest of `Arena`'s interface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Events {
    /// The shot fired this tick, if any.
    pub fired: Option<Shot>,
}

/// A shot, as fired.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// Center of its source, in map cells (the cell it was fired from).
    pub at: (usize, usize),
    /// Wavelength in cells, within the weapon's range.
    pub wavelength: f32,
    /// Unit vector of its aim.
    pub aim: (f32, f32),
    /// How long it is emitted, in ticks: the reload it causes.
    pub duration: u64,
}

/// A unit on the map: the player for now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    /// Column, from the map's left edge (continuous).
    pub x: f32,
    /// Row, from the map's top edge (continuous).
    pub y: f32,
    /// Unit vector it aims at.
    aim: (f32, f32),
    /// Tick at which it can fire again, and the length of its current
    /// reload (for the HUD gauge).
    ready_at: u64,
    reload: u64,
}

impl Unit {
    /// A unit at (x, y), aiming right, ready to fire.
    fn new((x, y): (f32, f32)) -> Self {
        Self { x, y, aim: (1.0, 0.0), ready_at: 0, reload: 0 }
    }

    /// Unit vector it aims at.
    pub fn aim(&self) -> (f32, f32) {
        self.aim
    }

    /// Whether it can fire at `tick`.
    pub fn ready(&self, tick: u64) -> bool {
        tick >= self.ready_at
    }

    /// Reload left at `tick`, from 1 (just fired) to 0 (ready).
    pub fn reload_left(&self, tick: u64) -> f32 {
        if self.ready(tick) { 0.0 } else { (self.ready_at - tick) as f32 / self.reload as f32 }
    }
}

/// A structure: a block of wall on the map. Its own frequency and strength
/// come with resonance (version 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Structure {
    /// Cells it covers.
    pub rect: Rect,
}

/// The unit vector along `v`, if it has a usable direction (finite, not 0).
fn unit((x, y): (f32, f32)) -> Option<(f32, f32)> {
    let len = x.hypot(y);
    (len > 1e-6 && len.is_finite()).then(|| (x / len, y / len))
}

/// The game state: wave field, map, structures and the player.
pub struct Arena {
    field: WaveField,
    /// Which wavelength passes where, for display (see `Spectrum`). Its
    /// walls must always match the field's: change walls with `set_wall`.
    spectrum: Spectrum,
    structures: Vec<Structure>,
    player: Unit,
}

impl Arena {
    /// The version 1 map: the player on the left, structures on the right.
    pub fn new() -> Self {
        Self::with_layout(V1_START, &V1_STRUCTURES)
    }

    /// A map with the player at `start` and these structures. Structures
    /// must lie on the map; the player must not start inside one.
    pub fn with_layout(start: (f32, f32), structures: &[Rect]) -> Self {
        let mut field = WaveField::new(MAP_WIDTH + 2 * MARGIN, MAP_HEIGHT + 2 * MARGIN);
        field.set_absorbing_edges(true);
        field.set_sponge(MARGIN, MARGIN_DAMPING);
        // Tracked over the visible map only: the margin is never shown.
        let range = (MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
        let spectrum = Spectrum::new(&field, range, (MARGIN, MARGIN), (MAP_WIDTH, MAP_HEIGHT));
        let mut arena = Self { field, spectrum, structures: Vec::new(), player: Unit::new(start) };
        for &rect in structures {
            arena.add_structure(rect);
        }
        assert!(arena.fits(start.0, start.1), "the player starts in a wall or off the map");
        arena
    }

    /// The whole wave field, margin included. The map starts at `map_origin`.
    pub fn field(&self) -> &WaveField {
        &self.field
    }

    /// Ticks since the game started.
    pub fn tick(&self) -> u64 {
        self.field.tick()
    }

    /// The structures on the map.
    pub fn structures(&self) -> &[Structure] {
        &self.structures
    }

    /// Whether a map cell is a wall.
    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        x < MAP_WIDTH && y < MAP_HEIGHT && self.field.is_wall(x + MARGIN, y + MARGIN)
    }

    /// Wavelength of the waves at a map cell: exact where one shot passes,
    /// a blend weighted by strength where shots overlap (see `Spectrum`).
    /// `None` where there is no wave.
    pub fn local_wavelength(&self, x: usize, y: usize) -> Option<f32> {
        assert!(x < MAP_WIDTH && y < MAP_HEIGHT, "({x}, {y}) is off the map");
        self.spectrum.wavelength(x, y)
    }

    /// Wave value at a map cell.
    pub fn value(&self, x: usize, y: usize) -> f32 {
        assert!(x < MAP_WIDTH && y < MAP_HEIGHT, "({x}, {y}) is off the map");
        self.field.values()[(y + MARGIN) * self.field.width() + x + MARGIN]
    }

    /// The player.
    pub fn player(&self) -> &Unit {
        &self.player
    }

    /// Where a shot toward `aim` would start: the center of its source
    /// line, at the tip of the cross, or closer to the player when a wall
    /// is in the way (so a point-blank shot still fires). Map cells.
    pub fn muzzle(&self, aim: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = unit(aim).unwrap_or(self.player.aim);
        let Unit { x, y, .. } = self.player;
        // The source's back line, one cell behind its center, then lies
        // within the player's body, which is always free (it fits).
        let steps = (MUZZLE / MUZZLE_STEP) as usize;
        (0..=steps)
            .map(|k| k as f32 * MUZZLE_STEP)
            .take_while(|&r| self.is_open(x + r * dx, y + r * dy))
            .last()
            .map_or((x, y), |r| (x + r * dx, y + r * dy))
    }

    /// The two edges of the beam a shot would fire toward `aim` at this
    /// wavelength, as polylines in map cells, one point per cell along the
    /// aim. They start where the source line falls to half its strength and
    /// widen as the beam does: half-width √(w₀² + (d·tan(θ/2))²) at distance
    /// d, with w₀ the source's half-width and θ the beam's angle. Near the
    /// player they show the source, far away the beam's angle. They stop at
    /// the first wall and at the map's edge.
    pub fn beam_guide(&self, aim: (f32, f32), wavelength: f32, length: f32) -> [Vec<(f32, f32)>; 2] {
        let (dx, dy) = unit(aim).unwrap_or(self.player.aim);
        let (mx, my) = self.muzzle((dx, dy));
        let (nx, ny) = (-dy, dx); // across the aim
        // Gaussian taper exp(-(t/a)²) is at half strength at t = a·√ln 2.
        let source_half_width = beam_aperture(wavelength) * std::f32::consts::LN_2.sqrt();
        let spread = (beam_angle_deg(wavelength).to_radians() / 2.0).tan() * near_field_spread(wavelength);
        [1.0f32, -1.0].map(|side| {
            // Like the source line, the start stops short of a wall.
            let steps = (source_half_width / MUZZLE_STEP).ceil() as usize;
            let w0 = (0..=steps)
                .map(|k| (k as f32 * MUZZLE_STEP).min(source_half_width))
                .take_while(|&t| self.is_open(mx + side * t * nx, my + side * t * ny))
                .last()
                .unwrap_or(0.0);
            (0..=length.max(0.0) as usize)
                .map(|d| {
                    let d = d as f32;
                    let w = (w0 * w0 + (d * spread).powi(2)).sqrt();
                    (mx + d * dx + side * w * nx, my + d * dy + side * w * ny)
                })
                .take_while(|&(px, py)| self.is_open(px, py))
                .collect()
        })
    }

    /// Whether a point (map cells) is on the map and not in a wall.
    fn is_open(&self, x: f32, y: f32) -> bool {
        x >= 0.0 && y >= 0.0 && x < MAP_WIDTH as f32 && y < MAP_HEIGHT as f32 && !self.is_wall(x as usize, y as usize)
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> Events {
        let mut events = Events::default();
        self.move_player(input.move_dir);
        if let Some(aim) = unit(input.aim) {
            self.player.aim = aim;
        }
        let tick = self.tick();
        if let Some(wavelength) = input.fire
            && self.player.ready(tick)
        {
            // The burst stays where it was fired while the player moves on
            // (see the open questions in docs/ROADMAP.md).
            let wavelength = shot_wavelength(wavelength);
            let muzzle = self.muzzle(self.player.aim);
            let x = (muzzle.0.max(0.0) as usize).min(MAP_WIDTH - 1);
            let y = (muzzle.1.max(0.0) as usize).min(MAP_HEIGHT - 1);
            let burst = Burst {
                amplitude: BURST_AMPLITUDE,
                cycles: BURST_CYCLES,
                ..Burst::beam(x + MARGIN, y + MARGIN, wavelength, self.player.aim, beam_aperture(wavelength))
            };
            // One burst at a time: the weapon is busy while it emits.
            self.player.reload = burst.duration();
            self.player.ready_at = tick + self.player.reload;
            self.emit(burst);
            let aim = self.player.aim;
            events.fired = Some(Shot { at: (x, y), wavelength, aim, duration: burst.duration() });
        }
        self.field.step();
        self.spectrum.step(&self.field);
        events
    }

    /// Moves one tick's worth along `dir`. Each axis is tried on its own,
    /// so pushing diagonally into a wall slides along it.
    fn move_player(&mut self, dir: (f32, f32)) {
        let Some((dx, dy)) = unit(dir) else { return };
        let (dx, dy) = (dx * UNIT_SPEED, dy * UNIT_SPEED);
        let Unit { x, y, .. } = self.player;
        if self.fits(x + dx, y) {
            self.player.x += dx;
        }
        let x = self.player.x;
        if self.fits(x, y + dy) {
            self.player.y += dy;
        }
    }

    /// Whether a unit's body fits at (x, y): on the map, off the walls.
    /// Samples one point per cell across the body, so even one-cell walls
    /// are caught.
    fn fits(&self, x: f32, y: f32) -> bool {
        let r = UNIT_RADIUS;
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

    /// Sends a burst into the field and its spectrum alike: the only way
    /// waves enter the game, so colors stay exact.
    fn emit(&mut self, burst: Burst) {
        self.field.fire(burst);
        self.spectrum.fire(burst);
    }

    /// Puts a structure on the map.
    fn add_structure(&mut self, rect: Rect) {
        let (x0, y0, x1, y1) = rect;
        assert!(x0 < x1 && y0 < y1 && x1 <= MAP_WIDTH && y1 <= MAP_HEIGHT, "structure {rect:?} is off the map");
        let overlaps = |&(a0, b0, a1, b1): &Rect| x0 < a1 && a0 < x1 && y0 < b1 && b0 < y1;
        assert!(!self.structures.iter().any(|s| overlaps(&s.rect)), "structure {rect:?} overlaps another one");
        for y in y0..y1 {
            for x in x0..x1 {
                self.set_wall(x, y, true);
            }
        }
        self.structures.push(Structure { rect });
    }

    /// Sets or clears a wall at a map cell, in the field and in its
    /// spectrum alike.
    fn set_wall(&mut self, x: usize, y: usize, wall: bool) {
        self.field.set_wall(x + MARGIN, y + MARGIN, wall);
        self.spectrum.set_wall(x + MARGIN, y + MARGIN, wall);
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
        Input { move_dir: dir, ..Input::default() }
    }

    fn firing(wavelength: f32) -> Input {
        Input { fire: Some(wavelength), ..Input::default() }
    }

    #[test]
    fn shots_go_where_the_player_aims() {
        // Aim up: strong wave above the player, almost nothing below.
        let mut a = Arena::with_layout((160.0, 100.0), &V1_STRUCTURES);
        a.step(Input { fire: Some(16.0), aim: (0.0, -1.0), ..Input::default() });
        let (mut above, mut below) = (0.0f32, 0.0f32);
        for _ in 0..300 {
            a.step(Input::default());
            above = above.max(a.value(160, 40).abs());
            below = below.max(a.value(160, 160).abs());
        }
        assert!(above > 0.1, "above {above}");
        assert!(below < 0.05 * above, "above {above}, below {below}");
    }

    #[test]
    fn aim_is_kept_when_no_direction_is_given() {
        let mut a = Arena::new();
        a.step(Input { aim: (0.0, 3.0), ..Input::default() });
        a.step(Input::default());
        a.step(Input { aim: (f32::INFINITY, 0.0), ..Input::default() });
        assert_eq!(a.player().aim(), (0.0, 1.0));
    }

    /// Field energy after `ticks` ticks of one shot fired by a player at
    /// `player`, aiming `aim`.
    fn shot_energy(player: (f32, f32), aim: (f32, f32), wavelength: f32, ticks: usize) -> f32 {
        let mut a = Arena::with_layout(player, &V1_STRUCTURES);
        a.step(Input { fire: Some(wavelength), aim, ..Input::default() });
        for _ in 0..ticks {
            a.step(Input::default());
        }
        a.field().energy()
    }

    #[test]
    fn point_blank_shots_still_fire() {
        // Flush against the left face of the first structure (x = 240),
        // aiming at it, straight or at an angle.
        let flush = (240.0 - UNIT_RADIUS - 0.05, 55.0);
        for aim in [(1.0, 0.0), (1.0, 0.5), (1.0, -0.5)] {
            for wavelength in [8.0, 48.0] {
                // Compared with the same shot in the open, as long as the
                // shot itself: up close, much of it hits the wall at once.
                let ticks = (6.0 * wavelength) as usize;
                let energy = shot_energy(flush, aim, wavelength, ticks);
                let open = shot_energy((100.0, 100.0), aim, wavelength, ticks);
                assert!(energy > 0.15 * open, "aim {aim:?}, λ {wavelength}: energy {energy} vs {open} in the open");
            }
        }
    }

    #[test]
    fn muzzle_stays_out_of_walls_and_at_the_tip_in_the_open() {
        let a = Arena::new();
        let open = a.muzzle((0.0, -1.0));
        let p = *a.player();
        assert!((open.0 - p.x).abs() < 1e-4 && (p.y - open.1 - MUZZLE).abs() < 1e-4, "{open:?}");
        let a = Arena::with_layout((240.0 - UNIT_RADIUS - 0.05, 55.0), &V1_STRUCTURES);
        for k in 0..16 {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            let (mx, my) = a.muzzle((t.cos(), t.sin()));
            assert!(!a.is_wall(mx as usize, my as usize), "aim {t}: muzzle ({mx}, {my}) in a wall");
        }
    }

    #[test]
    fn beam_guide_follows_the_beam_and_stops_at_walls() {
        let a = Arena::new();
        for wavelength in [8.0, 24.0, 48.0] {
            let guide = a.beam_guide((1.0, 0.0), wavelength, 30.0);
            let m = a.muzzle((1.0, 0.0));
            let half_width = beam_aperture(wavelength) * std::f32::consts::LN_2.sqrt();
            let spread = (beam_angle_deg(wavelength).to_radians() / 2.0).tan() * near_field_spread(wavelength);
            for (side, edge) in [1.0f32, -1.0].iter().zip(&guide) {
                assert!(!edge.is_empty());
                // Starts at the source's half-width, never narrows, and
                // follows √(w₀² + (d·tan(θ/2))²).
                assert!((side * (edge[0].1 - m.1) - half_width).abs() < 1e-3, "{:?}", edge[0]);
                for w in edge.windows(2) {
                    assert!((w[1].1 - m.1).abs() >= (w[0].1 - m.1).abs());
                }
                for &(x, y) in edge {
                    let d = x - m.0;
                    let expected = (half_width.powi(2) + (d * spread).powi(2)).sqrt();
                    assert!((side * (y - m.1) - expected).abs() < 1e-3);
                }
            }
        }
        // Flush against a structure, aiming along and into it: the guide
        // never enters a wall nor leaves the map.
        let a = Arena::with_layout((240.0 - UNIT_RADIUS - 0.05, 55.0), &V1_STRUCTURES);
        for aim in [(1.0, 0.0), (1.0, 1.0), (0.0, -1.0), (-1.0, -1.0)] {
            for edge in a.beam_guide(aim, 48.0, 60.0) {
                for (x, y) in edge {
                    assert!(a.is_open(x, y), "aim {aim:?}: ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn beam_guide_matches_the_measured_beam_width() {
        // Half-width at half the axis amplitude, measured across the beam
        // 30 cells ahead (the guide's length in the game), against the
        // guide.
        for wavelength in [8.0, 16.0, 24.0, 36.0, 42.0, 48.0] {
            let n = 300;
            let mut f = WaveField::new(n, n);
            let burst = Burst::beam(100, 150, wavelength, (1.0, 0.0), beam_aperture(wavelength));
            f.fire(burst);
            let x = 100 + 30;
            let mut peak = vec![0.0f32; n];
            for _ in 0..(60 + burst.duration() + 40) {
                f.step();
                for (y, p) in peak.iter_mut().enumerate() {
                    *p = p.max(f.values()[y * n + x].abs());
                }
            }
            let axis = peak[150];
            let measured = (0..150).take_while(|&k| peak[150 - k] >= axis / 2.0).count() as f32;
            let a = Arena::new();
            let guide = a.beam_guide((1.0, 0.0), wavelength, 30.0);
            let m = a.muzzle((1.0, 0.0));
            let shown = (guide[0].last().unwrap().1 - m.1).abs();
            assert!((shown / measured - 1.0).abs() < 0.25, "λ {wavelength}: guide {shown}, measured {measured}");
        }
    }

    #[test]
    fn each_shot_keeps_its_own_wavelength() {
        // λ 48 aimed down-right, then λ 8 aimed up-right 300 ticks later.
        let mut a = Arena::new();
        assert_eq!(a.local_wavelength(60, 100), None, "no wave yet");
        a.step(Input { fire: Some(48.0), aim: (1.0, 0.6), ..Input::default() });
        for t in 1..420 {
            let fire = (t == 300).then_some(8.0);
            a.step(Input { fire, aim: (1.0, -0.6), ..Input::default() });
        }
        // Lower half: the long wave only, still λ 48.
        let mut checked = 0;
        for y in 150..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                if a.value(x, y).abs() > 0.02 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!(w > 46.0, "({x}, {y}) in the long wave reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 100, "only {checked} cells checked");
        // Along the short wave's axis, where it dominates: λ 8 or close.
        let p = *a.player();
        let (dx, dy) = unit((1.0, -0.6)).unwrap();
        for d in 50..56 {
            let (x, y) = ((p.x + d as f32 * dx) as usize, (p.y + d as f32 * dy) as usize);
            if a.value(x, y).abs() > 0.05 {
                let w = a.local_wavelength(x, y).unwrap();
                assert!(w < 12.0, "({x}, {y}) on the short wave's axis reads {w}");
            }
        }
    }

    #[test]
    fn colors_stay_exact_around_structures() {
        // The spectrum must see the same walls as the field: a single shot
        // reads its exact wavelength everywhere, echoes off structures
        // included.
        let mut a = Arena::new();
        a.step(Input { fire: Some(16.0), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..600 {
            a.step(Input::default());
        }
        let mut checked = 0;
        for y in 0..MAP_HEIGHT {
            for x in 180..MAP_WIDTH {
                if a.value(x, y).abs() > 0.005 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!((w - 16.0).abs() < 0.01, "({x}, {y}) reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 1000, "only {checked} cells checked");
    }

    #[test]
    fn step_reports_the_shot_it_fires() {
        let mut a = Arena::new();
        let first = a.step(Input { fire: Some(16.0), ..Input::default() });
        let fired = first.fired.expect("ready: the shot should fire");
        assert_eq!((fired.wavelength, fired.duration), (16.0, 96));
        assert_eq!(fired.at, (51, 100), "from the tip of the cross, in map cells");
        let held = a.step(Input { fire: Some(16.0), ..Input::default() });
        assert_eq!(held.fired, None, "reloading: no second shot");
    }

    #[test]
    #[should_panic(expected = "overlaps")]
    fn structures_may_not_overlap() {
        Arena::with_layout(V1_START, &[(100, 100, 120, 120), (110, 110, 130, 130)]);
    }

    #[test]
    fn non_finite_movement_is_ignored() {
        let mut a = Arena::new();
        let start = *a.player();
        a.step(moving((f32::INFINITY, 1.0)));
        a.step(moving((f32::NAN, 0.0)));
        assert_eq!(*a.player(), start);
    }

    #[test]
    fn player_moves_at_the_same_speed_in_every_direction() {
        for dir in [(1.0, 0.0), (0.0, -3.0), (1.0, 1.0)] {
            let mut a = Arena::new();
            let start = *a.player();
            for _ in 0..100 {
                a.step(moving(dir));
            }
            let end = *a.player();
            let dist = (end.x - start.x).hypot(end.y - start.y);
            assert!((dist - 100.0 * UNIT_SPEED).abs() < 1e-3, "{dir:?}: {dist}");
        }
    }

    #[test]
    fn player_body_stops_at_walls_and_slides_along_them() {
        // A one-cell-thin wall, 8 cells to the right of the start.
        let wall_x = V1_START.0 as usize + 8;
        let mut a = Arena::with_layout(V1_START, &[(wall_x, 0, wall_x + 1, MAP_HEIGHT)]);
        let p = *a.player();
        for _ in 0..300 {
            a.step(moving((1.0, 1.0)));
        }
        let end = *a.player();
        assert!(end.x + UNIT_RADIUS < wall_x as f32, "body overlaps the wall: {end:?}");
        assert!(end.y > p.y + 20.0, "did not slide: {end:?}");
    }

    #[test]
    fn player_stays_on_the_map_in_every_corner() {
        // Start a few cells from each corner and push into it.
        let (w, h) = (MAP_WIDTH as f32, MAP_HEIGHT as f32);
        for (start, dir) in [
            ((8.0, 8.0), (-1.0, -1.0)),
            ((w - 8.0, 8.0), (1.0, -1.0)),
            ((8.0, h - 8.0), (-1.0, 1.0)),
            ((w - 8.0, h - 8.0), (1.0, 1.0)),
        ] {
            let mut a = Arena::with_layout(start, &[]);
            for _ in 0..100 {
                a.step(moving(dir));
            }
            let p = *a.player();
            let r = UNIT_RADIUS;
            assert!(p.x - r >= 0.0 && p.y - r >= 0.0, "{dir:?}: {p:?}");
            assert!(p.x + r < MAP_WIDTH as f32 && p.y + r < MAP_HEIGHT as f32, "{dir:?}: {p:?}");
        }
    }

    #[test]
    fn map_has_structures_and_a_free_start() {
        let a = Arena::new();
        assert_eq!(a.structures().len(), 3);
        let walls = (0..MAP_HEIGHT).flat_map(|y| (0..MAP_WIDTH).map(move |x| (x, y)));
        let area: usize = V1_STRUCTURES.iter().map(|&(x0, y0, x1, y1)| (x1 - x0) * (y1 - y0)).sum();
        assert_eq!(walls.filter(|&(x, y)| a.is_wall(x, y)).count(), area);
        for s in a.structures() {
            let (x0, y0, x1, y1) = s.rect;
            assert!(a.is_wall(x0, y0) && a.is_wall(x1 - 1, y1 - 1) && !a.is_wall(x1, y1));
        }
        let p = *a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn firing_waits_for_the_reload() {
        let mut a = Arena::new();
        let reload = a.step(firing(16.0)).fired.unwrap().duration;
        assert_eq!(reload, 96);
        assert!(!a.player().ready(a.tick()));
        for _ in 1..reload {
            a.step(firing(16.0)); // held trigger: ignored until reloaded
            assert!(a.field().bursts().count() <= 1);
        }
        assert!(a.player().ready(a.tick()));
        a.step(firing(16.0));
        assert!(!a.player().ready(a.tick()), "should have fired again");
    }

    #[test]
    fn reload_lasts_the_shot_and_wavelength_is_clamped() {
        // Reload = BURST_CYCLES periods = 3 · (λ / speed) = 6λ ticks.
        for (asked, fired) in [(1.0, MIN_WAVELENGTH), (16.0, 16.0), (1000.0, MAX_SHOT_WAVELENGTH)] {
            let shot = Arena::new().step(firing(asked)).fired.unwrap();
            assert_eq!(shot.wavelength, fired, "asked {asked}");
            assert_eq!(shot.duration, (6.0 * fired) as u64, "asked {asked}");
        }
    }

    /// Wave value in front of the middle structure, tick by tick, after
    /// one shot from the start position.
    fn probe_series(field: &mut WaveField, source: (usize, usize), probe: (usize, usize), wavelength: f32) -> Vec<f32> {
        field.fire(Burst { amplitude: BURST_AMPLITUDE, ..Burst::point(source.0, source.1, wavelength) });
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
            // The arena's field without structures: its edges only.
            let mut map = Arena::with_layout(V1_START, &[]).field;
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
