// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, a unit moves around a battlefield and fires
//! wave bursts at a chosen frequency.
//!
//! Version 2: one unit (the player), scenery, and breakable structures
//! (some patrolling) that absorb the shots near their color and break (see
//! `structure`). The wavelength of each shot is a choice: matching a
//! structure's color is what breaks it.
//!
//! Shots are beams aimed by the player: low frequencies fan out wide (about
//! 120° at the longest wavelength), high frequencies go nearly straight
//! (about 22° at the shortest). See `weapon`.
//!
//! The visible map is surrounded by a hidden absorbing margin: waves leave
//! the map as if it were open ground, and the whole map is playable.
//! Positions are in map cells; the field is larger by `MARGIN` on each side.
//!
//! On a map larger than the screen, waves live only in a window around the
//! player's view, and fade out past it (see `follow_player`): the cost of a
//! tick depends on the screen, not on the map.

use std::collections::BTreeMap;

use crate::map::{Map, MapError, SCREEN_HEIGHT, SCREEN_WIDTH, view};
use crate::structure::{self, Rect, Structure};
use crate::tuning::{BURST_AMPLITUDE, BURST_CYCLES, UNIT_SPEED, WAVE_REACH, WAVE_REACH_DAMPING};
use crate::wave::Window;
use crate::weapon::{
    MAX_SHOT_WAVELENGTH, beam_angle_deg, beam_aperture, near_field_spread, shot_strength, shot_wavelength,
};
use crate::{Burst, MIN_WAVELENGTH, Spectrum, WaveField};

/// Hidden absorbing layer around the map, in cells. Thick and gentle so even
/// the longest wavelength leaves with little echo (about 10% at λ = 48).
pub(crate) const MARGIN: usize = 48;
const MARGIN_DAMPING: f32 = 0.06;

/// Half-size of a unit's body, in cells: the cross drawn on screen fits in
/// it, and walls keep it at that distance.
pub const UNIT_RADIUS: f32 = 2.0;
/// How far ahead of a unit's center its beam starts, in cells: at the tip
/// of the cross.
const MUZZLE: f32 = UNIT_RADIUS + 1.0;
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

/// What happened during one tick, for the display to react to. Positions
/// in map cells, like the rest of `Arena`'s interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events {
    /// The shot fired this tick, if any.
    pub fired: Option<Shot>,
    /// Structures that broke this tick, by index in `Arena::structures`.
    pub broken: Vec<usize>,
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

/// The unit vector along `v`, if it has a usable direction (finite, not 0).
fn unit((x, y): (f32, f32)) -> Option<(f32, f32)> {
    let len = x.hypot(y);
    (len > 1e-6 && len.is_finite()).then(|| (x / len, y / len))
}

/// The game state: wave field, map, structures and the player.
pub struct Arena {
    field: WaveField,
    /// Which wavelength passes where (see `Spectrum`): for the colors on
    /// screen, and for the structures' absorption. Its walls, damping and
    /// window must always match the field's: change them with `set_wall`,
    /// `set_damping`, and both fields' `set_window` together (see
    /// `follow_player`).
    spectrum: Spectrum,
    /// Indices stay stable: a broken structure stays, marked broken.
    structures: Vec<Structure>,
    /// Size of the map, in cells.
    width: usize,
    height: usize,
    player: Unit,
    /// Where waves live (see `follow_player`).
    window: Option<Window>,
    /// Map cells whose damping a structure's skin set this tick, to reset
    /// before the next.
    skin_cells: Vec<(usize, usize)>,
}

impl Arena {
    /// The game's map (see `Map::game`).
    pub fn new() -> Self {
        Self::from_map(&Map::game())
    }

    /// A one-screen map with the player at `start` and these structures.
    pub fn with_layout(start: (f32, f32), structures: &[Structure]) -> Self {
        Self::from_map(&Map::one_screen(start, structures.to_vec()))
    }

    /// A game on this map. Its structures must lie on the map and not
    /// overlap; the player must not start inside one.
    pub fn from_map(map: &Map) -> Self {
        Self::try_from_map(map).unwrap_or_else(|e| panic!("invalid map: {e}"))
    }

    /// A game on this map, or what is wrong with it (see `Map::check`).
    pub fn try_from_map(map: &Map) -> Result<Self, MapError> {
        map.check()?;
        let (width, height, start) = (map.width, map.height, map.start);
        let mut field = WaveField::new(width + 2 * MARGIN, height + 2 * MARGIN);
        field.set_absorbing_edges(true);
        field.set_sponge(MARGIN, MARGIN_DAMPING);
        // Tracked over the visible map only: the margin is never shown.
        let range = (MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
        let spectrum = Spectrum::new(&field, range, (MARGIN, MARGIN), (width, height));
        let player = Unit::new(start);
        let mut arena = Self {
            field,
            spectrum,
            width,
            height,
            structures: Vec::new(),
            player,
            window: None,
            skin_cells: Vec::new(),
        };
        for structure in &map.structures {
            arena.add_structure(structure.clone());
        }
        Ok(arena)
    }

    /// The whole wave field, margin included: the map starts `MARGIN` cells
    /// in. For tools that inspect the field (energy, bursts in flight).
    pub fn field(&self) -> &WaveField {
        &self.field
    }

    /// Width of the map, in cells.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height of the map, in cells.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Ticks since the game started.
    pub fn tick(&self) -> u64 {
        self.field.tick()
    }

    /// The structures on the map.
    pub fn structures(&self) -> &[Structure] {
        &self.structures
    }

    /// Breakable structures still standing, and how many there were.
    pub fn targets_left(&self) -> (usize, usize) {
        let breakable = || self.structures.iter().filter(|s| s.is_breakable());
        (breakable().filter(|s| !s.is_broken()).count(), breakable().count())
    }

    /// Whether a map cell is a wall.
    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.field.is_wall(x + MARGIN, y + MARGIN)
    }

    /// Wavelength of the waves at a map cell: exact where one shot passes,
    /// a blend weighted by strength where shots overlap (see `Spectrum`).
    /// `None` where there is no wave.
    pub fn local_wavelength(&self, x: usize, y: usize) -> Option<f32> {
        assert!(x < self.width && y < self.height, "({x}, {y}) is off the map");
        self.spectrum.wavelength(x, y)
    }

    /// Wave value at a map cell.
    pub fn value(&self, x: usize, y: usize) -> f32 {
        assert!(x < self.width && y < self.height, "({x}, {y}) is off the map");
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
        x >= 0.0 && y >= 0.0 && x < self.width as f32 && y < self.height as f32 && !self.is_wall(x as usize, y as usize)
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
            let x = (muzzle.0.max(0.0) as usize).min(self.width - 1);
            let y = (muzzle.1.max(0.0) as usize).min(self.height - 1);
            let burst = Burst {
                amplitude: BURST_AMPLITUDE * shot_strength(wavelength),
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
        self.move_structures();
        self.follow_player();
        let absorbed = self.apply_skins();
        self.field.step();
        self.spectrum.step(&self.field);
        for (i, energy) in absorbed.into_iter().enumerate() {
            if self.structures[i].absorb(energy) {
                self.clear_cells(i);
                events.broken.push(i);
            }
        }
        events
    }

    /// Keeps the waves around the player's view (see `map::view` and
    /// `WAVE_REACH`): undamped in the view, fading out in a ramp past its
    /// edges, not computed beyond. On a map no larger than the view, waves
    /// live everywhere, as before.
    fn follow_player(&mut self) {
        let map = (self.width, self.height);
        let ((vx, vy), (vw, vh)) = view(map, (self.player.x, self.player.y));
        let ramp_x = (WAVE_REACH * SCREEN_WIDTH as f32).round() as usize;
        let ramp_y = (WAVE_REACH * SCREEN_HEIGHT as f32).round() as usize;
        // A side where the view reaches the map's edge gets no ramp: the
        // map's margin absorbs there.
        let field = (self.field.width(), self.field.height());
        let (left, ramp_left) = if vx == 0 { (0, 0) } else { (vx + MARGIN, ramp_x) };
        let (top, ramp_top) = if vy == 0 { (0, 0) } else { (vy + MARGIN, ramp_y) };
        let (right, ramp_right) = if vx + vw == map.0 { (field.0, 0) } else { (vx + vw + MARGIN, ramp_x) };
        let (bottom, ramp_bottom) = if vy + vh == map.1 { (field.1, 0) } else { (vy + vh + MARGIN, ramp_y) };
        let ramp = [ramp_left, ramp_top, ramp_right, ramp_bottom];
        let window = (ramp != [0; 4]).then_some(Window {
            inner: (left, top, right, bottom),
            ramp,
            edge_damping: WAVE_REACH_DAMPING,
        });
        if window != self.window {
            self.window = window;
            self.field.set_window(window);
            self.spectrum.set_window(window);
        }
    }

    /// Moves the mobile structures one tick along their patrol. A structure
    /// whose way is blocked (by another structure or the player) waits,
    /// then turns back (see `Structure::blocked`).
    fn move_structures(&mut self) {
        for i in 0..self.structures.len() {
            let Some(next) = self.structures[i].advance_patrol() else { continue };
            let s = &self.structures[i];
            let others_clear =
                self.structures.iter().enumerate().all(|(j, o)| j == i || o.is_broken() || !s.overlaps_at(next, o));
            if !others_clear || s.covers_any_at(next, self.player_cells()) {
                self.structures[i].blocked();
                continue;
            }
            self.clear_cells(i);
            self.structures[i].move_on();
            self.fill_cells(i);
        }
    }

    /// The cells the player's body touches.
    fn player_cells(&self) -> Rect {
        let Unit { x, y, .. } = self.player;
        let r = UNIT_RADIUS;
        let left = (x - r).floor().max(0.0) as usize;
        let top = (y - r).floor().max(0.0) as usize;
        (left, top, (x + r).floor() as usize + 1, (y + r).floor() as usize + 1)
    }

    /// Sets the absorbing skin of every breakable structure for this tick,
    /// each skin cell absorbing according to the wavelength passing there,
    /// and returns what each structure is about to absorb. Where skins
    /// overlap, a cell belongs to the structure that absorbs most there.
    fn apply_skins(&mut self) -> Vec<f32> {
        // Skins only lie on the map, never in the absorbing margin around
        // it: clearing their damping leaves the margin's alone.
        for (x, y) in std::mem::take(&mut self.skin_cells) {
            self.set_damping(x, y, 0.0);
        }
        // Each skin cell's damping, and which structure sets it.
        // An ordered map: the same summing order every run (determinism).
        let mut cells: BTreeMap<(usize, usize), (f32, usize, f32)> = BTreeMap::new();
        // Only where waves are computed: elsewhere there is nothing to absorb.
        let area = self.spectrum.active_area();
        for (i, s) in self.structures.iter().enumerate() {
            if !s.is_breakable() || s.is_broken() {
                continue;
            }
            for (x, y, share) in s.skin(area) {
                let Some(wavelength) = self.spectrum.wavelength(x, y) else { continue };
                let damping = s.absorption(wavelength) * share;
                if damping <= 0.0 || self.is_wall(x, y) {
                    continue;
                }
                let best = cells.entry((x, y)).or_insert((damping, i, wavelength));
                if damping > best.0 {
                    *best = (damping, i, wavelength);
                }
            }
        }
        let mut absorbed = vec![0.0; self.structures.len()];
        for ((x, y), (damping, i, wavelength)) in cells {
            let velocity = self.field.velocity(x + MARGIN, y + MARGIN);
            absorbed[i] += structure::absorbed(velocity, wavelength, damping);
            self.set_damping(x, y, damping);
            self.skin_cells.push((x, y));
        }
        absorbed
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
        if x - r < 0.0 || y - r < 0.0 || x + r >= self.width as f32 || y + r >= self.height as f32 {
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

    /// Puts a structure on the map (checked by `Map::check`).
    fn add_structure(&mut self, structure: Structure) {
        debug_assert!(!self.structures.iter().any(|s| s.overlaps(&structure)), "unchecked map");
        self.structures.push(structure);
        self.fill_cells(self.structures.len() - 1);
    }

    /// Makes structure `i`'s cells walls, where it is now.
    fn fill_cells(&mut self, i: usize) {
        self.set_walls(i, true);
    }

    /// Frees structure `i`'s cells, where it is now.
    fn clear_cells(&mut self, i: usize) {
        self.set_walls(i, false);
    }

    fn set_walls(&mut self, i: usize, wall: bool) {
        let structure = &self.structures[i];
        let cells: Vec<_> = structure.cells().collect();
        for (x, y) in cells {
            self.set_wall(x, y, wall);
        }
    }

    /// Sets a map cell's damping, in the field and in its spectrum alike
    /// (the same coefficients keep the colors exact).
    fn set_damping(&mut self, x: usize, y: usize, damping: f32) {
        self.field.set_damping(x + MARGIN, y + MARGIN, damping);
        self.spectrum.set_damping(x + MARGIN, y + MARGIN, damping);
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
    use crate::structure::Motion;
    use crate::tuning::SHOT_LEVELS;

    /// The version 1 map, as scenery: tests of movement and shots that do
    /// not depend on the game's current map.
    const V1_START: (f32, f32) = (48.0, 100.0);
    const V1_RECTS: [Rect; 3] = [(240, 40, 252, 70), (259, 90, 272, 112), (240, 130, 252, 160)];

    fn v1() -> Vec<Structure> {
        V1_RECTS.iter().map(|&r| Structure::scenery(r)).collect()
    }

    fn v1_arena() -> Arena {
        Arena::with_layout(V1_START, &v1())
    }

    /// Whether the walls in `area` are exactly the cells of the standing
    /// structures.
    fn walls_match_structures(a: &Arena, area: Rect) -> bool {
        let covered: std::collections::BTreeSet<_> =
            a.structures().iter().filter(|s| !s.is_broken()).flat_map(|s| s.cells()).collect();
        let (x0, y0, x1, y1) = area;
        (y0..y1).all(|y| (x0..x1).all(|x| a.is_wall(x, y) == covered.contains(&(x, y))))
    }

    #[test]
    fn shapes_move_into_hollows_and_break_cell_for_cell() {
        use crate::footprint::Footprint;
        // A U, open at the top, 30 by 30 with arms 6 thick.
        let u_cells =
            (0..30).flat_map(|y| (0..30).map(move |x| (x, y))).filter(|&(x, y)| !(6..24).contains(&x) || y >= 24);
        let (u, _) = Footprint::from_cells(u_cells).unwrap();
        // A block above it, patrolling down into its hollow, farther than
        // the hollow goes.
        let block =
            Structure::breakable((110, 20, 120, 30), 24.0).with_strength(1e9).patrolling((0, 70)).with_speed(1.0);
        // An L to break, in the line of fire.
        let l = Footprint::from_rows(&["#.....", "#.....", "######"]).unwrap();
        let l = Structure::breakable_shaped((200, 140), l, 10.0).with_strength(1e-6);
        // A rock in the L's corner, inside its box: breaking the L must not
        // free it.
        let rock = Structure::scenery((203, 140, 205, 142));
        let mut a = Arena::with_layout((40.0, 150.0), &[Structure::scenery_shaped((100, 60), u), block, l, rock]);
        assert!(walls_match_structures(&a, (190, 130, 215, 150)));
        let mut deepest = 0;
        for _ in 0..120 {
            a.step(Input::default());
            deepest = deepest.max(a.structures()[1].bounds().1);
            assert!(
                walls_match_structures(&a, (90, 10, 140, 100)),
                "walls differ from the shapes at tick {}",
                a.tick()
            );
        }
        // Down the hollow (y 60 to 84) to the U's bottom arm.
        assert_eq!(deepest, 74, "the block stops on the U's bottom arm");
        // Fire at the L until it breaks: only its own cells are freed.
        let mut broken = false;
        for _ in 0..600 {
            let fire = Some(10.0);
            broken |= a.step(Input { fire, aim: (1.0, -0.05), ..Input::default() }).broken.contains(&2);
        }
        assert!(broken, "the L should break");
        assert!(walls_match_structures(&a, (190, 130, 215, 150)));
        assert!(a.is_wall(203, 140), "the rock in the L's corner stays");
        assert!(walls_match_structures(&a, (90, 10, 140, 100)));
    }

    fn scenery(rects: &[Rect]) -> Vec<Structure> {
        rects.iter().map(|&r| Structure::scenery(r)).collect()
    }

    fn moving(dir: (f32, f32)) -> Input {
        Input { move_dir: dir, ..Input::default() }
    }

    fn firing(wavelength: f32) -> Input {
        Input { fire: Some(wavelength), ..Input::default() }
    }

    #[test]
    fn shots_go_where_the_player_aims() {
        // Aim up: strong wave above the player, almost nothing below.
        let mut a = Arena::with_layout((160.0, 100.0), &v1());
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
        let mut a = v1_arena();
        a.step(Input { aim: (0.0, 3.0), ..Input::default() });
        a.step(Input::default());
        a.step(Input { aim: (f32::INFINITY, 0.0), ..Input::default() });
        assert_eq!(a.player().aim(), (0.0, 1.0));
    }

    /// Field energy after `ticks` ticks of one shot fired by a player at
    /// `player`, aiming `aim`.
    fn shot_energy(player: (f32, f32), aim: (f32, f32), wavelength: f32, ticks: usize) -> f32 {
        let mut a = Arena::with_layout(player, &v1());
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
        let a = v1_arena();
        let open = a.muzzle((0.0, -1.0));
        let p = *a.player();
        assert!((open.0 - p.x).abs() < 1e-4 && (p.y - open.1 - MUZZLE).abs() < 1e-4, "{open:?}");
        let a = Arena::with_layout((240.0 - UNIT_RADIUS - 0.05, 55.0), &v1());
        for k in 0..16 {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            let (mx, my) = a.muzzle((t.cos(), t.sin()));
            assert!(!a.is_wall(mx as usize, my as usize), "aim {t}: muzzle ({mx}, {my}) in a wall");
        }
    }

    #[test]
    fn beam_guide_follows_the_beam_and_stops_at_walls() {
        let a = v1_arena();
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
        let a = Arena::with_layout((240.0 - UNIT_RADIUS - 0.05, 55.0), &v1());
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
            let a = v1_arena();
            let guide = a.beam_guide((1.0, 0.0), wavelength, 30.0);
            let m = a.muzzle((1.0, 0.0));
            let shown = (guide[0].last().unwrap().1 - m.1).abs();
            assert!((shown / measured - 1.0).abs() < 0.25, "λ {wavelength}: guide {shown}, measured {measured}");
        }
    }

    #[test]
    fn each_shot_keeps_its_own_wavelength() {
        // λ 48 aimed down-right, then λ 8 aimed up-right 300 ticks later.
        let mut a = v1_arena();
        assert_eq!(a.local_wavelength(60, 100), None, "no wave yet");
        a.step(Input { fire: Some(48.0), aim: (1.0, 0.6), ..Input::default() });
        for t in 1..420 {
            let fire = (t == 300).then_some(8.0);
            a.step(Input { fire, aim: (1.0, -0.6), ..Input::default() });
        }
        // Lower half: the long wave only, still λ 48.
        let mut checked = 0;
        for y in 150..SCREEN_HEIGHT {
            for x in 0..SCREEN_WIDTH {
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
        let mut a = v1_arena();
        a.step(Input { fire: Some(16.0), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..600 {
            a.step(Input::default());
        }
        let mut checked = 0;
        for y in 0..SCREEN_HEIGHT {
            for x in 180..SCREEN_WIDTH {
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
        let mut a = v1_arena();
        let first = a.step(Input { fire: Some(16.0), ..Input::default() });
        let fired = first.fired.expect("ready: the shot should fire");
        assert_eq!((fired.wavelength, fired.duration), (16.0, 96));
        assert_eq!(fired.at, (51, 100), "from the tip of the cross, in map cells");
        let held = a.step(Input { fire: Some(16.0), ..Input::default() });
        assert_eq!(held.fired, None, "reloading: no second shot");
    }

    #[test]
    #[should_panic(expected = "overlap")]
    fn structures_may_not_overlap() {
        Arena::with_layout(V1_START, &scenery(&[(100, 100, 120, 120), (110, 110, 130, 130)]));
    }

    /// A breakable structure of color 24 in the open, 120 cells ahead of
    /// the player.
    const TARGET: Rect = (180, 85, 192, 115);
    const TARGET_COLOR: f32 = 24.0;

    fn target_arena(kind: &Structure) -> Arena {
        Arena::with_layout((60.0, 100.0), std::slice::from_ref(kind))
    }

    /// Damage one shot does to the target, and field energy left on the
    /// shooter's side (x < 120) once the shot has bounced back.
    fn hit(target: &Structure, wavelength: f32) -> (f32, f32) {
        let mut a = target_arena(target);
        a.step(Input { fire: Some(wavelength), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..(6.0 * wavelength) as usize + 520 {
            a.step(Input::default());
        }
        let echo =
            (0..SCREEN_HEIGHT).flat_map(|y| (0..120).map(move |x| (x, y))).map(|(x, y)| a.value(x, y).powi(2)).sum();
        (a.structures()[0].damage(), echo)
    }

    #[test]
    fn a_structure_takes_most_damage_from_its_own_color() {
        // A very strong target, so that damage never saturates.
        let strength = 1000.0;
        let target = Structure::breakable(TARGET, TARGET_COLOR).with_strength(strength);
        let damage: Vec<(f32, f32)> = [8.0, 16.0, 20.0, 24.0, 28.0, 32.0, 40.0, 48.0]
            .into_iter()
            .map(|w| (w, hit(&target, w).0 * strength))
            .collect();
        let best = damage.iter().copied().fold((0.0, 0.0), |b, d| if d.1 > b.1 { d } else { b });
        assert!(
            (best.0 - TARGET_COLOR).abs() <= 4.0,
            "most damage at λ {} instead of near {TARGET_COLOR}: {damage:?}",
            best.0
        );
        let far: f32 = damage.iter().filter(|d| (d.0 - TARGET_COLOR).abs() >= 16.0).map(|d| d.1).fold(0.0, f32::max);
        assert!(far < 0.05 * best.1, "far from its color it should barely suffer: {damage:?}");
    }

    #[test]
    fn a_matching_shot_from_200_cells_does_part_of_the_job() {
        // A structure about 210 cells away, at the reference strength.
        let strength = crate::tuning::STRUCTURE_STRENGTH;
        let target = Structure::breakable((262, 88, 274, 112), TARGET_COLOR).with_strength(strength);
        let mut a = Arena::with_layout((48.0, 100.0), &[target]);
        a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..900 {
            a.step(Input::default());
        }
        let damage = a.structures()[0].damage();
        assert!(damage > 0.2 && damage < 0.7, "one shot did {damage} of its strength");
    }

    #[test]
    fn scenery_never_takes_damage() {
        let (damage, _) = hit(&Structure::scenery(TARGET), TARGET_COLOR);
        assert_eq!(damage, 0.0);
    }

    #[test]
    fn absorption_weakens_the_echo() {
        // A tall wall that catches the whole beam. At its own color, a
        // structure absorbs a good part of a wave and reflects the rest.
        let wall = (180, 20, 192, 180);
        let (_, absorbed) = hit(&Structure::breakable(wall, TARGET_COLOR).with_strength(1e9), TARGET_COLOR);
        let (_, reflected) = hit(&Structure::scenery(wall), TARGET_COLOR);
        assert!(absorbed < 0.6 * reflected, "echo {absorbed} with absorption vs {reflected} off scenery");
    }

    #[test]
    fn enough_hits_break_a_structure_and_free_its_cells() {
        let mut a = target_arena(&Structure::breakable(TARGET, TARGET_COLOR));
        let mut broken_at = None;
        for t in 0..6000 {
            let events = a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() });
            if !events.broken.is_empty() {
                assert_eq!(events.broken, vec![0]);
                broken_at = Some(t);
                break;
            }
        }
        assert!(broken_at.is_some(), "never broke");
        let s = &a.structures()[0];
        assert!(s.is_broken() && s.damage() == 1.0);
        let (x0, y0, x1, y1) = TARGET;
        assert!((y0..y1).all(|y| (x0..x1).all(|x| !a.is_wall(x, y))), "its cells are free");
        // Waves now pass where it stood.
        for _ in 0..400 {
            a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() });
        }
        assert!((0..SCREEN_HEIGHT).any(|y| a.value(230, y).abs() > 0.01), "waves pass through");
    }

    #[test]
    fn colors_stay_exact_on_absorbing_skins() {
        // The skin damps the real field and its spectrum alike.
        let mut a = target_arena(&Structure::breakable(TARGET, TARGET_COLOR));
        a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..400 {
            a.step(Input::default());
        }
        let mut checked = 0;
        for y in 60..140 {
            for x in 150..220 {
                if a.value(x, y).abs() > 0.005 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!((w - TARGET_COLOR).abs() < 0.01, "({x}, {y}) reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 200, "only {checked} cells checked");
    }

    #[test]
    fn a_mobile_structure_patrols_and_never_crushes_the_player() {
        // Patrolling down toward a player standing in its way.
        let mover = Structure::breakable((100, 20, 110, 30), 16.0).patrolling((0, 150));
        let mut a = Arena::with_layout((105.0, 100.0), &[mover]);
        let mut lowest = 0;
        for _ in 0..4000 {
            a.step(Input::default());
            let (x0, y0, x1, y1) = a.structures()[0].bounds();
            lowest = lowest.max(y1);
            assert!((y0..y1).all(|y| (x0..x1).all(|x| a.is_wall(x, y))), "its walls follow it");
            let p = *a.player();
            assert!(a.fits(p.x, p.y), "the player is crushed at {p:?}");
        }
        assert!(lowest > 40, "it moved: lowest edge {lowest}");
        // The player's body starts at row 98: the structure stops there.
        assert!(lowest <= 98, "it ran into the player: lowest edge {lowest}");
    }

    #[test]
    fn a_patrol_blocked_by_the_player_waits_instead_of_shuttling() {
        // The player just below where a patrol starts, heading down.
        let mover = Structure::breakable((100, 20, 110, 30), 16.0).patrolling((0, 100));
        let mut a = Arena::with_layout((105.0, 33.0), &[mover]);
        let mut moves = 0;
        let mut last = a.structures()[0].bounds();
        // A little over two waits.
        for _ in 0..1000 {
            a.step(Input::default());
            let now = a.structures()[0].bounds();
            moves += (now != last) as usize;
            last = now;
        }
        // Before: 122 one-cell moves in 20 seconds, so about 34 in these.
        assert!(moves < 10, "{moves} moves in 5.5 s next to the player");
    }

    #[test]
    fn on_a_large_map_waves_live_around_the_view() {
        // The game map (two screens by two): the window follows the player,
        // and keeps the view free of damping.
        let mut a = Arena::new();
        a.step(Input::default());
        let window = a.window.expect("a map larger than the screen has a window");
        let ((vx, vy), (vw, vh)) = view((a.width, a.height), (a.player.x, a.player.y));
        let (x0, y0, x1, y1) = window.inner;
        assert!(x0 <= vx + MARGIN && y0 <= vy + MARGIN && x1 >= vx + vw + MARGIN && y1 >= vy + vh + MARGIN);
    }

    #[test]
    fn waves_live_everywhere_on_a_one_screen_map() {
        let mut a = v1_arena();
        a.step(Input::default());
        assert_eq!(a.window, None);
    }

    #[test]
    fn the_game_map_is_valid() {
        let a = Arena::new();
        assert!(a.structures().iter().any(|s| !s.is_breakable()));
        assert!(a.structures().iter().any(|s| matches!(s.motion(), Motion::Patrol { .. })));
        let p = *a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn overlapping_skins_count_each_cell_once() {
        // Two breakable structures 2 cells apart: their skins overlap.
        let a_rect = (180, 85, 192, 115);
        let b_rect = (194, 85, 206, 115);
        let pair = [Structure::breakable(a_rect, TARGET_COLOR), Structure::breakable(b_rect, TARGET_COLOR)];
        let mut a = Arena::with_layout((60.0, 100.0), &pair);
        a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..300 {
            a.step(Input::default());
            let mut cells = a.skin_cells.clone();
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), a.skin_cells.len(), "a skin cell was set twice");
        }
        assert!(a.skin_cells.iter().any(|&(x, _)| x == 193), "the shared cells between them are skin");
    }

    /// Share of its own waves a tall wall of this color absorbs: the echo
    /// it sends back, against scenery of the same shape, minus what reaches
    /// that area anyway.
    fn absorbed_share(color: f32) -> f32 {
        let wall = (180, 20, 192, 180);
        // A tiny structure far off: what reaches that area with no wall.
        let (_, base) = hit(&Structure::breakable((300, 0, 301, 1), color), color);
        let (_, kept) = hit(&Structure::breakable(wall, color).with_strength(1e9), color);
        let (_, bounced) = hit(&Structure::scenery(wall), color);
        1.0 - (kept - base) / (bounced - base)
    }

    // One test per level, so that they run in parallel.
    #[test]
    fn high_level_absorbs_about_half_of_its_own_waves() {
        assert!((0.45..0.65).contains(&absorbed_share(SHOT_LEVELS[0])));
    }

    #[test]
    fn middle_level_absorbs_about_half_of_its_own_waves() {
        assert!((0.45..0.65).contains(&absorbed_share(SHOT_LEVELS[1])));
    }

    #[test]
    fn low_level_absorbs_about_half_of_its_own_waves() {
        assert!((0.45..0.65).contains(&absorbed_share(SHOT_LEVELS[2])));
    }

    #[test]
    fn high_frequencies_hit_harder() {
        // The user's rule: one shot of a structure's own color, 200 cells
        // away in the open, does less as the wavelength grows.
        let damage = |color: f32| {
            let target = Structure::breakable((250, 85, 262, 115), color).with_strength(1000.0);
            let mut a = Arena::with_layout((48.0, 100.0), &[target]);
            a.step(Input { fire: Some(color), aim: (1.0, 0.0), ..Input::default() });
            for _ in 0..1000 {
                a.step(Input::default());
            }
            a.structures()[0].damage()
        };
        let (d16, d26, d44) = (damage(16.0), damage(26.0), damage(44.0));
        assert!(d16 > d26 && d26 > d44, "per shot: color 16 {d16}, 26 {d26}, 44 {d44}");
    }

    #[test]
    fn the_game_is_deterministic() {
        let play = || {
            let mut a = Arena::new();
            for t in 0..400u64 {
                let fire = (t % 100 == 0).then_some(SHOT_LEVELS[(t / 100) as usize % 3]);
                a.step(Input { move_dir: (1.0, 0.3), fire, aim: (1.0, (t as f32 * 0.01).sin()) });
            }
            let damage: Vec<f32> = a.structures().iter().map(|s| s.damage()).collect();
            (a.field().values().to_vec(), damage, *a.player())
        };
        let (first, second) = (play(), play());
        assert!(first.0.iter().zip(&second.0).all(|(a, b)| a.to_bits() == b.to_bits()), "fields differ");
        assert_eq!((first.1, first.2), (second.1, second.2));
    }

    #[test]
    fn overlapping_shots_act_as_their_blend() {
        // The user's rule (ROADMAP, open question 5): a short and a long
        // wave together hurt a structure of a color in between, which
        // neither hurts alone.
        let target = Structure::breakable(TARGET, 26.0).with_strength(1000.0);
        let alone = |w: f32| hit(&target, w).0;
        let both = {
            let mut a = target_arena(&target);
            a.player.aim = (1.0, 0.0);
            a.step(Input { fire: Some(10.0), aim: (1.0, 0.0), ..Input::default() });
            // A second shooter's beam at λ 44, fired at the same moment.
            let burst = Burst::beam(63 + MARGIN, 100 + MARGIN, 44.0, (1.0, 0.0), beam_aperture(44.0));
            a.emit(Burst { amplitude: BURST_AMPLITUDE * shot_strength(44.0), cycles: BURST_CYCLES, ..burst });
            for _ in 0..800 {
                a.step(Input::default());
            }
            a.structures()[0].damage()
        };
        assert!(both > 5.0 * (alone(10.0) + alone(44.0)), "blend {both} vs alone {} + {}", alone(10.0), alone(44.0));
    }

    #[test]
    fn a_skin_cell_belongs_to_the_structure_that_absorbs_most_there() {
        // Two structures one above the other, colors 44 and 26, with a
        // one-cell corridor between them facing the shooter. Under a λ 26
        // shot, the corridor absorbs as the color-26 skin does, whichever
        // structure comes first in the list.
        let pair = [Structure::breakable((180, 70, 192, 99), 44.0), Structure::breakable((180, 100, 192, 130), 26.0)];
        let mut a = Arena::with_layout((60.0, 100.0), &pair);
        a.step(Input { fire: Some(26.0), aim: (1.0, 0.0), ..Input::default() });
        // Until the wave is there (a wavelength is read at that cell).
        for _ in 0..800 {
            a.step(Input::default());
            if a.local_wavelength(182, 99).is_some() {
                a.step(Input::default()); // the skin is set from it next tick
                break;
            }
        }
        let near_26 = a.structures()[1].absorption(26.0);
        let between = a.field.damping(182 + MARGIN, 99 + MARGIN);
        assert!(between > 0.5 * near_26, "the cell between them absorbs {between}, not as the color-26 skin");
    }

    #[test]
    fn targets_left_counts_standing_breakable_structures() {
        let layout = [Structure::scenery((100, 10, 110, 20)), Structure::breakable(TARGET, TARGET_COLOR)];
        let mut a = Arena::with_layout((60.0, 100.0), &layout);
        assert_eq!(a.targets_left(), (1, 1));
        for _ in 0..6000 {
            if !a.step(Input { fire: Some(TARGET_COLOR), aim: (1.0, 0.0), ..Input::default() }).broken.is_empty() {
                break;
            }
        }
        assert_eq!(a.targets_left(), (0, 1));
    }

    #[test]
    fn non_finite_movement_is_ignored() {
        let mut a = v1_arena();
        let start = *a.player();
        a.step(moving((f32::INFINITY, 1.0)));
        a.step(moving((f32::NAN, 0.0)));
        assert_eq!(*a.player(), start);
    }

    #[test]
    fn player_moves_at_the_same_speed_in_every_direction() {
        for dir in [(1.0, 0.0), (0.0, -3.0), (1.0, 1.0)] {
            let mut a = v1_arena();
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
        let mut a = Arena::with_layout(V1_START, &scenery(&[(wall_x, 0, wall_x + 1, SCREEN_HEIGHT)]));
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
        let (w, h) = (SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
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
            assert!(p.x + r < SCREEN_WIDTH as f32 && p.y + r < SCREEN_HEIGHT as f32, "{dir:?}: {p:?}");
        }
    }

    #[test]
    fn map_has_structures_and_a_free_start() {
        let a = v1_arena();
        assert_eq!(a.structures().len(), 3);
        let walls = (0..SCREEN_HEIGHT).flat_map(|y| (0..SCREEN_WIDTH).map(move |x| (x, y)));
        let area: usize = V1_RECTS.iter().map(|&(x0, y0, x1, y1)| (x1 - x0) * (y1 - y0)).sum();
        assert_eq!(walls.filter(|&(x, y)| a.is_wall(x, y)).count(), area);
        for s in a.structures() {
            let (x0, y0, x1, y1) = s.bounds();
            assert!(a.is_wall(x0, y0) && a.is_wall(x1 - 1, y1 - 1) && !a.is_wall(x1, y1));
        }
        let p = *a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn firing_waits_for_the_reload() {
        let mut a = v1_arena();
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
            let shot = v1_arena().step(firing(asked)).fired.unwrap();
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
        let mut a = v1_arena();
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
