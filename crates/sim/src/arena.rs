// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, a player moves around a battlefield and fires
//! wave bursts at a chosen frequency.
//!
//! Version 1: one player and static structures. The structures will become
//! destructible by resonance in a later version, which is why the wavelength
//! of each shot is a choice.
//!
//! Shots are beams aimed by the player: low frequencies fan out wide (about
//! 120° at the longest wavelength), high frequencies go nearly straight
//! (about 22° at the shortest).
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
/// Width of the beam at both ends of the weapon's range, in degrees:
/// `MIN_WAVELENGTH` and `MAX_SHOT_WAVELENGTH`. Measured 120 cells away, as
/// the angle where the wave keeps at least half its strength on the axis.
/// About 22° is the narrowest a source of any width gets at that distance.
const NARROWEST_BEAM_DEG: f32 = 22.0;
const WIDEST_BEAM_DEG: f32 = 120.0;
/// Wavelength / source half-width ratio, by wavelength. A source spreads
/// its wave over an angle that grows with this ratio, so the source narrows
/// as the wavelength grows. Tuned by measuring the beam's width so that it
/// follows `beam_angle_deg`.
const BEAM_RATIOS: [(f32, f32); 5] = [(8.0, 0.534), (16.0, 1.347), (24.0, 1.988), (36.0, 3.079), (48.0, 4.376)];
/// How far ahead of the player's center the beam starts, in cells: at the
/// tip of the cross.
const MUZZLE: f32 = PLAYER_RADIUS + 1.0;
/// Step used to pull the muzzle back from a wall, in cells.
const MUZZLE_STEP: f32 = 0.25;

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

/// The unit vector along `v`, if it has a usable direction (finite, not 0).
fn unit((x, y): (f32, f32)) -> Option<(f32, f32)> {
    let len = x.hypot(y);
    (len > 1e-6 && len.is_finite()).then(|| (x / len, y / len))
}

/// Where along the weapon's range a wavelength is: 0 at `MIN_WAVELENGTH`,
/// 1 at `MAX_SHOT_WAVELENGTH`.
fn range_position(wavelength: f32) -> f32 {
    let w = wavelength.clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
    (w - MIN_WAVELENGTH) / (MAX_SHOT_WAVELENGTH - MIN_WAVELENGTH)
}

/// Approximate width of a shot's beam, in degrees (where it keeps at least
/// half its strength, measured): from 22° at the shortest wavelength to
/// 120° at the longest.
pub fn beam_angle_deg(wavelength: f32) -> f32 {
    NARROWEST_BEAM_DEG + (WIDEST_BEAM_DEG - NARROWEST_BEAM_DEG) * range_position(wavelength)
}

/// Half-width of the source line (`Burst::aperture`) that gives a shot of
/// this wavelength the beam width of `beam_angle_deg`.
pub fn beam_aperture(wavelength: f32) -> f32 {
    let w = wavelength.clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
    let k = BEAM_RATIOS.iter().position(|&(l, _)| l >= w).unwrap_or(BEAM_RATIOS.len() - 1).max(1);
    let ((l0, r0), (l1, r1)) = (BEAM_RATIOS[k - 1], BEAM_RATIOS[k]);
    w / (r0 + (r1 - r0) * (w - l0) / (l1 - l0))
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
    /// Unit vector the player aims at.
    aim: (f32, f32),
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
        let mut arena = Self { field, player: Player { x: 48.0, y: 100.0 }, aim: (1.0, 0.0), ready_at: 0, reload: 0 };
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

    /// Unit vector the player aims at.
    pub fn aim(&self) -> (f32, f32) {
        self.aim
    }

    /// Where a shot toward `aim` would start: the center of its source
    /// line, at the tip of the cross, or closer to the player when a wall
    /// is in the way (so a point-blank shot still fires). Map cells.
    pub fn muzzle(&self, aim: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = unit(aim).unwrap_or(self.aim);
        let Player { x, y } = self.player;
        // The source has a back line one cell behind its center: both must
        // be free. The player's center always is (its body fits).
        let free = |px: f32, py: f32| {
            px >= 0.0
                && py >= 0.0
                && !self.is_wall(px as usize, py as usize)
                && (px as usize) < MAP_WIDTH
                && (py as usize) < MAP_HEIGHT
        };
        let steps = (MUZZLE / MUZZLE_STEP) as usize;
        (0..=steps)
            .map(|k| k as f32 * MUZZLE_STEP)
            .take_while(|&r| free(x + r * dx, y + r * dy) && free(x + (r - 1.0) * dx, y + (r - 1.0) * dy))
            .last()
            .map_or((x, y), |r| (x + r * dx, y + r * dy))
    }

    /// The two edges of the beam a shot would fire toward `aim` at this
    /// wavelength, as (start, end) segments in map cells. Each starts where
    /// the source line falls to half its strength and ends `length` cells
    /// from the muzzle, at the beam's half-angle: near the player they show
    /// the source's width, far away the beam's angle.
    pub fn beam_guide(&self, aim: (f32, f32), wavelength: f32, length: f32) -> [((f32, f32), (f32, f32)); 2] {
        let (dx, dy) = unit(aim).unwrap_or(self.aim);
        let (mx, my) = self.muzzle((dx, dy));
        let (nx, ny) = (-dy, dx); // across the aim
        // Gaussian taper exp(-(t/a)²) is at half strength at t = a·√ln 2.
        let half_width = beam_aperture(wavelength) * std::f32::consts::LN_2.sqrt();
        let half = beam_angle_deg(wavelength).to_radians() / 2.0;
        [1.0f32, -1.0].map(|side| {
            let start = (mx + side * half_width * nx, my + side * half_width * ny);
            let (sin, cos) = (side * half).sin_cos();
            let (ex, ey) = (dx * cos - dy * sin, dx * sin + dy * cos);
            (start, (mx + length * ex, my + length * ey))
        })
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
        if let Some(aim) = unit(input.aim) {
            self.aim = aim;
        }
        if let Some(wavelength) = input.fire
            && self.ready()
        {
            // The burst stays where it was fired while the player moves on
            // (see the open questions in docs/ROADMAP.md).
            let wavelength = wavelength.clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
            let muzzle = self.muzzle(self.aim);
            let x = (muzzle.0.max(0.0) as usize).min(MAP_WIDTH - 1) + MARGIN;
            let y = (muzzle.1.max(0.0) as usize).min(MAP_HEIGHT - 1) + MARGIN;
            let burst = Burst {
                amplitude: BURST_AMPLITUDE,
                cycles: BURST_CYCLES,
                aim: Some(self.aim),
                aperture: beam_aperture(wavelength),
                ..Burst::new(x, y, wavelength)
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
        if !(len > 1e-6 && len.is_finite()) {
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
        Input { move_dir: dir, ..Input::default() }
    }

    fn firing(wavelength: f32) -> Input {
        Input { fire: Some(wavelength), ..Input::default() }
    }

    #[test]
    fn shots_go_where_the_player_aims() {
        // Aim up: strong wave above the player, almost nothing below.
        let mut a = Arena::new();
        a.player = Player { x: 160.0, y: 100.0 };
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
        assert_eq!(a.aim(), (0.0, 1.0));
    }

    #[test]
    fn beam_widens_with_wavelength() {
        assert_eq!(beam_angle_deg(MIN_WAVELENGTH), 22.0);
        assert_eq!(beam_angle_deg(MAX_SHOT_WAVELENGTH), 120.0);
        assert!(beam_angle_deg(16.0) < beam_angle_deg(36.0));
        assert!(beam_aperture(8.0) > beam_aperture(48.0), "high frequencies need a wider source");
    }

    #[test]
    fn measured_beam_matches_the_announced_width_and_strength() {
        // Fire on open ground and find where the peak falls below half the
        // axis value, on a circle 120 cells away, in 2.5° steps.
        let mut axes = Vec::new();
        for wavelength in [8.0, 16.0, 24.0, 36.0, 48.0] {
            let n = 400;
            let mut f = WaveField::new(n, n);
            let burst =
                Burst { aim: Some((1.0, 0.0)), aperture: beam_aperture(wavelength), ..Burst::new(60, 200, wavelength) };
            f.fire(burst);
            let directions: Vec<f32> = (-36..=36).map(|k| (k as f32 * 2.5).to_radians()).collect();
            let probes: Vec<usize> = directions
                .iter()
                .map(|t| (200.5 + 120.0 * t.sin()) as usize * n + (60.5 + 120.0 * t.cos()) as usize)
                .collect();
            let mut peak = vec![0.0f32; probes.len()];
            for _ in 0..(240 + burst.duration() + 60) {
                f.step();
                for (k, &i) in probes.iter().enumerate() {
                    peak[k] = peak[k].max(f.values()[i].abs());
                }
            }
            let axis = peak[36];
            let strong = peak.iter().filter(|&&p| p >= axis / 2.0).count();
            let measured = strong as f32 * 2.5;
            let announced = beam_angle_deg(wavelength);
            // 2.5° steps, plus 3% of the angle.
            let tolerance = 2.5 + 0.03 * announced;
            assert!(
                (measured - announced).abs() <= tolerance,
                "λ {wavelength}: measured {measured}°, announced {announced}°"
            );
            axes.push(axis);
        }
        // Same strength on the axis whatever the wavelength.
        let (lo, hi) = axes.iter().fold((f32::MAX, 0.0f32), |(lo, hi), &a| (lo.min(a), hi.max(a)));
        assert!(hi / lo < 1.2, "axis strengths {axes:?}");
    }

    /// Field energy after `ticks` ticks of one shot fired by a player at
    /// `player`, aiming `aim`.
    fn shot_energy(player: Player, aim: (f32, f32), wavelength: f32, ticks: usize) -> f32 {
        let mut a = Arena::new();
        a.player = player;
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
        let flush = Player { x: 240.0 - PLAYER_RADIUS - 0.05, y: 55.0 };
        for aim in [(1.0, 0.0), (1.0, 0.5), (1.0, -0.5)] {
            for wavelength in [8.0, 48.0] {
                // Compared with the same shot in the open, as long as the
                // shot itself: up close, much of it hits the wall at once.
                let ticks = (6.0 * wavelength) as usize;
                let energy = shot_energy(flush, aim, wavelength, ticks);
                let open = shot_energy(Player { x: 100.0, y: 100.0 }, aim, wavelength, ticks);
                assert!(energy > 0.15 * open, "aim {aim:?}, λ {wavelength}: energy {energy} vs {open} in the open");
            }
        }
    }

    #[test]
    fn muzzle_stays_out_of_walls_and_at_the_tip_in_the_open() {
        let mut a = Arena::new();
        let open = a.muzzle((0.0, -1.0));
        let p = a.player();
        assert!((open.0 - p.x).abs() < 1e-4 && (p.y - open.1 - MUZZLE).abs() < 1e-4, "{open:?}");
        a.player = Player { x: 240.0 - PLAYER_RADIUS - 0.05, y: 55.0 };
        for k in 0..16 {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            let (mx, my) = a.muzzle((t.cos(), t.sin()));
            assert!(!a.is_wall(mx as usize, my as usize), "aim {t}: muzzle ({mx}, {my}) in a wall");
        }
    }

    #[test]
    fn beam_guide_opens_at_the_beam_angle_from_the_source_width() {
        let a = Arena::new();
        for wavelength in [8.0, 48.0] {
            let [(s1, e1), (s2, e2)] = a.beam_guide((1.0, 0.0), wavelength, 100.0);
            let m = a.muzzle((1.0, 0.0));
            // Starts: across the aim, at the source's half-strength width.
            let half_width = beam_aperture(wavelength) * std::f32::consts::LN_2.sqrt();
            assert!((s1.1 - m.1 - half_width).abs() < 1e-3 && (m.1 - s2.1 - half_width).abs() < 1e-3);
            // Ends: seen from the muzzle, the beam's angle apart.
            let angle = |e: (f32, f32)| (e.1 - m.1).atan2(e.0 - m.0);
            let opening = (angle(e1) - angle(e2)).abs().to_degrees();
            assert!((opening - beam_angle_deg(wavelength)).abs() < 0.01, "λ {wavelength}: {opening}°");
        }
    }

    #[test]
    fn non_finite_movement_is_ignored() {
        let mut a = Arena::new();
        let start = a.player();
        a.step(moving((f32::INFINITY, 1.0)));
        a.step(moving((f32::NAN, 0.0)));
        assert_eq!(a.player(), start);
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
