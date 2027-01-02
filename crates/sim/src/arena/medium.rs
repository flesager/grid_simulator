// SPDX-License-Identifier: GPL-3.0-or-later
//! The waves of the arena, in map cells: the field and its spectrum, always
//! changed together so that colors stay exact.
//!
//! Waves only live around the player's view (see `follow`), and only that
//! part of the map is kept in memory, plus some slack to move in: neither
//! the cost of a tick nor the memory depend on the map's size. When the
//! view leaves the part kept, the part moves: what it still covers is
//! carried over, and the arena puts the walls back (see `follow`).
//!
//! The map is surrounded by a hidden absorbing margin of `MARGIN` cells.
//! "Full" cells count from the margin's corner, as if the whole map were
//! kept; the part kept starts at full cell `origin`.

use super::leaves::Heard;
use crate::map::{SCREEN_HEIGHT, SCREEN_WIDTH, view};
use crate::path_gen::BLOCK;
use crate::spectrum::Spectrum;
use crate::structure::{Rect, Structure};
use crate::tuning::{GLOW_FADES, GLOW_REACH, GLOW_SEEN, GLOWS, WAVE_REACH, WAVE_REACH_DAMPING, WAVE_STEPS_PER_TICK};
use crate::wave::{SurfaceCell, Window};
use crate::weapon::{LONGEST_WAVELENGTH, MAX_SHOT_WAVELENGTH, MIN_SHOT_WAVELENGTH};
use crate::{Burst, WaveField};
use std::sync::Arc;

/// Hidden absorbing layer around the map, in cells. Thick and gentle so even
/// the longest wavelength leaves with little echo (about 10% at λ = 72, under 20% at 96).
pub(super) const MARGIN: usize = 72;
const MARGIN_DAMPING: f32 = 0.04;

// Where the part kept reaches into the margin but not to its outer edge,
// the margin's own damping is left out (see `relocate`): the ramp around
// the view must be the stronger one there, or the waves would depend on
// what is kept.
const _: () = assert!(WAVE_REACH_DAMPING >= MARGIN_DAMPING);
const _: () = assert!(WAVE_REACH * SCREEN_WIDTH as f32 >= MARGIN as f32);
const _: () = assert!(WAVE_REACH * SCREEN_HEIGHT as f32 >= MARGIN as f32);

/// How much more than the waves need is kept on each axis, in cells: the
/// part kept moves once in about that many cells of flight.
const SLACK: usize = 128;
/// Cells between the waves and the edge of the part kept, where that edge
/// is not the map's own: the field's border must not see them.
const CLEARANCE: usize = 2;

/// What passes in a cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passing {
    /// How high the cell is, and by how much it rose in the last solver step.
    pub value: f32,
    pub speed: f32,
    /// How high the waves that pass there are, whatever their step.
    pub height: f32,
    pub wavelength: f32,
}

pub(super) struct Medium {
    field: WaveField,
    spectrum: Spectrum,
    /// Size of the map, in cells.
    map: (usize, usize),
    /// Where the part kept starts, in full cells.
    origin: (usize, usize),
    /// Where waves live, in full cells; `None`: everywhere.
    window: Option<Window>,
    /// The lights that change the color of what crosses them.
    glows: Vec<Glow>,
}

/// Thickness of the ramp past the view's edges where waves fade out.
fn ramps() -> (usize, usize) {
    let reach = |screen: usize| (WAVE_REACH * screen as f32).round() as usize;
    (reach(SCREEN_WIDTH), reach(SCREEN_HEIGHT))
}

/// A light over some ground: no wave, it only draws the color of those that cross it toward its
/// own, as a steady wave as high as `GLOWS` would.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Glow {
    pub(super) at: (f32, f32),
    pub(super) color: f32,
    /// The ground it shines on, block by block: where that starts, in map cells, how many
    /// blocks across, and how much farther it goes to each than straight there, in cells, round
    /// what stands between: without end where it never gets.
    pub(super) from: (usize, usize),
    pub(super) across: usize,
    pub(super) detours: Arc<[f32]>,
}

impl Glow {
    /// How strong it is at a map cell, as the height of a wave.
    pub(super) fn at_cell(&self, x: usize, y: usize) -> f32 {
        let (Some(column), Some(row)) = (x.checked_sub(self.from.0), y.checked_sub(self.from.1)) else { return 0.0 };
        let (column, row) = (column / BLOCK, row / BLOCK);
        if column >= self.across {
            return 0.0;
        }
        let Some(detour) = self.detours.get(row * self.across + column) else { return 0.0 };
        let far = (x as f32 + 0.5 - self.at.0).hypot(y as f32 + 0.5 - self.at.1) + detour;
        let strength = GLOWS / far.max(8.0).sqrt() * ((GLOW_REACH - far) / GLOW_FADES).clamp(0.0, 1.0);
        // Too faint to be seen, it turns nothing: a wave too would be faint there.
        strength * (strength / GLOW_SEEN - 1.0).clamp(0.0, 1.0)
    }
}

impl Medium {
    /// Shines these lights from now on, and no others.
    pub(super) fn shine(&mut self, glows: Vec<Glow>) {
        self.glows = glows;
    }

    /// Still waves on a `map`-sized map, around the view of `focus`.
    pub(super) fn new(map: (usize, usize), focus: (f32, f32)) -> Self {
        let (rx, ry) = ramps();
        Self::keeping(map, focus, (SCREEN_WIDTH + 2 * rx + SLACK, SCREEN_HEIGHT + 2 * ry + SLACK))
    }

    /// The same, keeping up to `kept` cells in memory (tests: the whole
    /// map).
    pub(super) fn keeping(map: (usize, usize), focus: (f32, f32), kept: (usize, usize)) -> Self {
        let full = (map.0 + 2 * MARGIN, map.1 + 2 * MARGIN);
        let mut field = WaveField::new(full.0.min(kept.0), full.1.min(kept.1));
        field.set_absorbing_edges(true);
        field.set_sponge(MARGIN, MARGIN_DAMPING);
        let spectrum = Spectrum::new(&field, (MIN_SHOT_WAVELENGTH, MAX_SHOT_WAVELENGTH), LONGEST_WAVELENGTH);
        let mut medium = Self { field, spectrum, map, origin: (0, 0), window: None, glows: Vec::new() };
        medium.relocate((0, 0), None);
        // Nothing is on the map yet: no walls to put back.
        let _ = medium.follow(focus);
        medium
    }

    /// Size of the map and its margin, in cells.
    fn full(&self) -> (usize, usize) {
        (self.map.0 + 2 * MARGIN, self.map.1 + 2 * MARGIN)
    }

    /// The kept field's cell for a map cell, if it is kept.
    fn cell(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let (x, y) = ((x + MARGIN).checked_sub(self.origin.0)?, (y + MARGIN).checked_sub(self.origin.1)?);
        (x < self.field.width() && y < self.field.height()).then_some((x, y))
    }

    /// The map cells kept (left, top, right, bottom, exclusive).
    pub(super) fn kept(&self) -> Rect {
        let clip = |full: usize, map: usize| full.saturating_sub(MARGIN).min(map);
        let (ox, oy) = self.origin;
        let (right, bottom) = (ox + self.field.width(), oy + self.field.height());
        (clip(ox, self.map.0), clip(oy, self.map.1), clip(right, self.map.0), clip(bottom, self.map.1))
    }

    /// The map cells where waves can be (left, top, right, bottom,
    /// exclusive).
    pub(super) fn live(&self) -> Rect {
        let (x0, y0, x1, y1) = self.field.live_cells();
        let (ox, oy) = self.origin;
        let clip = |v: usize, o: usize, map: usize| (v + o).saturating_sub(MARGIN).min(map);
        (clip(x0, ox, self.map.0), clip(y0, oy, self.map.1), clip(x1, ox, self.map.0), clip(y1, oy, self.map.1))
    }

    /// The part of `live` where a wave may pass within so many steps.
    pub(super) fn live_in(&self, steps: u64) -> Rect {
        let (x0, y0, x1, y1) = self.live();
        let on_the_map = |y: usize| (y + self.origin.1).saturating_sub(MARGIN);
        let (from, to) = self.spectrum.stirred_in(&self.field, steps as usize).within(0, self.field.height());
        let (from, to) = (on_the_map(from).max(y0), on_the_map(to).min(y1));
        if from < to { (x0, from, x1, to) } else { (x0, y0, x0, y0) }
    }

    pub(super) fn field(&self) -> &WaveField {
        &self.field
    }

    /// The field on its own, to drive by hand.
    #[cfg(test)]
    pub(super) fn into_field(self) -> WaveField {
        self.field
    }

    /// Wave value at a map cell; 0 where no wave can be.
    pub(super) fn value(&self, x: usize, y: usize) -> f32 {
        self.cell(x, y).map_or(0.0, |(x, y)| self.field.values()[y * self.field.width() + x])
    }

    /// How fast a map cell moves.
    pub(super) fn velocity(&self, x: usize, y: usize) -> f32 {
        self.cell(x, y).map_or(0.0, |(x, y)| self.field.velocity(x, y))
    }

    /// How much the wave rises along an axis at a map cell (see
    /// `WaveField::slope`).
    pub(super) fn slope(&self, x: usize, y: usize, along: (usize, usize)) -> f32 {
        self.cell(x, y).map_or(0.0, |(x, y)| self.field.slope(x, y, along))
    }

    /// Wavelength of the waves at a map cell (see `Spectrum`), as the lights there have it: they
    /// draw it toward theirs, halfway at most.
    pub(super) fn wavelength(&self, x: usize, y: usize) -> Option<f32> {
        self.waves(x, y).map(|waves| self.lit((x, y), waves))
    }

    /// The same, for waves of this wavelength and height there.
    fn lit(&self, (x, y): (usize, usize), (wavelength, height): (f32, f32)) -> f32 {
        if self.glows.is_empty() {
            return wavelength;
        }
        let lights = self.glows.iter().map(|g| (g.at_cell(x, y), g.color));
        let (light, sum) = lights.fold((0.0, 0.0), |(light, sum), (h, c)| (light + h, sum + h * c));
        if light == 0.0 {
            return wavelength;
        }
        let color = sum / light;
        // Violet draws a little further: blue in it is red, not something short of it.
        let most = if color > MAX_SHOT_WAVELENGTH { 0.6 } else { 0.5 };
        wavelength + (color - wavelength) * (light / (light + height)).min(most)
    }

    /// Goes through the waves of the map cells `xs` of row `y`, off the walls: where, and what passes there,
    /// in the color the lights give it.
    pub(super) fn waves_in_row(&self, y: usize, xs: (usize, usize), mut each: impl FnMut(usize, Passing)) {
        let Some((row, kept)) = self.kept_run(y, xs) else { return };
        let (start, left) = (row * self.field.width(), self.origin.0);
        for (from, to) in self.spectrum.open_runs(row, kept) {
            let ([now, was], walls) = (self.field.row(row, (from, to)), &self.field.walls()[start + from..start + to]);
            for (k, ((&value, &before), _)) in
                now.iter().zip(was).zip(walls).enumerate().filter(|(_, (_, is_wall))| !**is_wall)
            {
                let x = from + k;
                if let Some(waves) = self.spectrum.waves(x, row) {
                    let on_the_map = x + left - MARGIN;
                    let wavelength = self.lit((on_the_map, y), waves);
                    each(on_the_map, Passing { value, speed: value - before, height: waves.1, wavelength });
                }
            }
        }
    }

    /// The same in the dark.
    pub(super) fn own_wavelength(&self, x: usize, y: usize) -> Option<f32> {
        self.waves(x, y).map(|w| w.0)
    }

    pub(super) fn is_lit(&self) -> bool {
        !self.glows.is_empty()
    }

    fn waves(&self, x: usize, y: usize) -> Option<(f32, f32)> {
        self.cell(x, y).and_then(|(x, y)| self.spectrum.waves(x, y))
    }

    /// Whether a map cell is a wall, or `None` if it is not kept.
    pub(super) fn wall(&self, x: usize, y: usize) -> Option<bool> {
        self.cell(x, y).map(|(x, y)| self.field.is_wall(x, y))
    }

    /// Makes what is kept of a structure's cells walls, or frees it. Waves
    /// there are gone.
    pub(super) fn set_walls(&mut self, structure: &Structure, wall: bool) {
        debug_assert!(wall || structure.surface().is_empty(), "absorbing walls stay");
        for (y, xs) in self.kept_rows(structure) {
            self.field.set_wall_row(y, xs, wall);
            self.spectrum.set_wall_row(y, xs, wall);
        }
        self.add_surface(structure);
    }

    /// The cells of a wall that was there are walls again, as they were: its surface never left.
    pub(super) fn mark_walls(&mut self, structure: &Structure) {
        for (y, xs) in self.kept_rows(structure) {
            self.field.mark_wall_row(y, xs, true);
            self.spectrum.mark_wall_row(y, xs, true);
        }
    }

    /// Whether the last shot left a while ago.
    pub(super) fn is_long_after_shots(&self) -> bool {
        self.field.is_long_after_shots()
    }

    /// For how many ticks nobody sent a wave.
    pub(super) fn quiet_for(&self) -> u64 {
        self.field.quiet_for() / WAVE_STEPS_PER_TICK
    }

    /// The highest wave in the map cells `x0..x1` of row `y`, those that are kept.
    pub(super) fn highest(&self, y: usize, xs: (usize, usize)) -> f32 {
        self.kept_run(y, xs).map_or(0.0, |(y, xs)| self.field.highest_in_row(y, xs))
    }

    /// Takes the waves down to this share of their height in the map cells
    /// `x0..x1` of row `y`, those that are kept.
    pub(super) fn calm(&mut self, y: usize, xs: (usize, usize), share: f32) {
        if let Some((y, xs)) = self.kept_run(y, xs) {
            self.field.calm_row(y, xs, share);
            self.spectrum.calm_row(y, xs, share);
        }
    }

    /// The map cells `x0..x1` of row `y` that are kept, in the kept field.
    fn kept_run(&self, y: usize, (x0, x1): (usize, usize)) -> Option<(usize, (usize, usize))> {
        let (left, top, right, bottom) = self.kept();
        let (x0, x1) = (x0.max(left), x1.min(right));
        let (ox, oy) = self.origin;
        (x0 < x1 && (top..bottom).contains(&y)).then(|| (y + MARGIN - oy, (x0 + MARGIN - ox, x1 + MARGIN - ox)))
    }

    /// Puts a structure's walls back after the part kept moved (see
    /// `follow`), as they were: walls that absorb hold a value, carried over
    /// like the waves.
    pub(super) fn restore_walls(&mut self, structure: &Structure) {
        for (y, xs) in self.kept_rows(structure) {
            self.field.mark_wall_row(y, xs, true);
            self.spectrum.mark_wall_row(y, xs, true);
        }
        self.add_surface(structure);
    }

    /// The cells of a structure that are kept, as runs along the kept
    /// field's rows: (row, (left, right)), right exclusive.
    fn kept_rows<'a>(&self, structure: &'a Structure) -> impl Iterator<Item = (usize, (usize, usize))> + use<'a> {
        let (ox, oy) = self.origin;
        structure.spans_in(self.kept()).map(move |(y, x0, x1)| (y + MARGIN - oy, (x0 + MARGIN - ox, x1 + MARGIN - ox)))
    }

    /// Has the kept cells of a structure that absorb do so.
    fn add_surface(&mut self, structure: &Structure) {
        let kept = |s: &SurfaceCell| {
            Some(SurfaceCell { at: self.cell(s.at.0, s.at.1)?, open: self.cell(s.open.0, s.open.1)?, ..*s })
        };
        let cells: Vec<SurfaceCell> = structure.surface().iter().filter_map(kept).collect();
        if !cells.is_empty() {
            self.field.add_surface(cells.iter().copied());
            self.spectrum.add_surface(&cells);
        }
    }

    /// Sets a map cell's damping, if it is kept.
    pub(super) fn set_damping(&mut self, x: usize, y: usize, damping: f32) {
        if let Some((x, y)) = self.cell(x, y) {
            self.field.set_damping(x, y, damping);
            self.spectrum.set_damping(x, y, damping);
        }
    }

    /// Has waves go at this share of their speed in these map cells, those that are kept.
    pub(super) fn slow(&mut self, (x0, y0, x1, y1): Rect, speed: f32) {
        for y in y0..y1 {
            if let Some((y, xs)) = self.kept_run(y, (x0, x1)) {
                self.field.slow_row(y, xs, speed);
                self.spectrum.slow_row(y, xs, speed);
            }
        }
    }

    /// Takes a share of the blue out of the waves in these map cells, or else of all that is
    /// longer (see `Spectrum::tint_row`).
    pub(super) fn tint(&mut self, (x0, y0, x1, y1): Rect, blue: bool, share: f32) {
        for y in y0..y1 {
            if let Some((y, xs)) = self.kept_run(y, (x0, x1)) {
                self.spectrum.tint_row(&mut self.field, y, xs, blue, share);
            }
        }
    }

    /// The waves in these map cells take this color, by a share, and keep their step (see
    /// `Spectrum::dress_row`).
    pub(super) fn dress(&mut self, (x0, y0, x1, y1): Rect, color: f32, share: f32) {
        for y in y0..y1 {
            if let Some((y, xs)) = self.kept_run(y, (x0, x1)) {
                self.spectrum.dress_row(&mut self.field, y, xs, color, share);
            }
        }
    }

    /// The waves in these map cells, a cell on average.
    pub(super) fn heard(&self, (x0, y0, x1, y1): Rect) -> Heard {
        let mut all = Heard::default();
        for y in y0..y1 {
            if let Some((y, xs)) = self.kept_run(y, (x0, x1)) {
                let [height, color, speed] = self.spectrum.heard_in_row(&self.field, y, xs);
                (all.height, all.color, all.speed) = (all.height + height, all.color + color, all.speed + speed);
            }
        }
        let cells = ((x1 - x0) * (y1 - y0)) as f32;
        Heard { height: all.height / cells, color: all.color / cells, speed: all.speed / cells }
    }

    /// Fires a burst whose source is at a map cell. The only way waves
    /// enter the game. Fired where no wave can be, it is lost.
    pub(super) fn emit(&mut self, burst: Burst) {
        self.emit_in(burst, burst.wavelength());
    }

    /// The same, in a borrowed coat (see `Spectrum::fire_in`).
    pub(super) fn emit_in(&mut self, burst: Burst, color: f32) {
        let (x0, y0, x1, y1) = self.live();
        if !(x0..x1).contains(&burst.x) || !(y0..y1).contains(&burst.y) {
            return;
        }
        if let Some((x, y)) = self.cell(burst.x, burst.y) {
            self.field.fire(Burst { x, y, ..burst });
            self.spectrum.fire_in(Burst { x, y, ..burst }, color);
        }
    }

    /// Advances the waves by one solver step.
    pub(super) fn step(&mut self) {
        self.field.step();
        self.spectrum.step(&self.field);
    }

    /// Keeps the waves around the view of `focus` (see `map::view` and
    /// `WAVE_REACH`): undamped in the view, fading out in a ramp past its
    /// edges, not computed beyond. On a map no larger than the view, waves
    /// live everywhere. True if the part kept moved: its walls are then all
    /// gone, and so is any damping but the margin's; the caller puts them
    /// back.
    #[must_use]
    pub(super) fn follow(&mut self, focus: (f32, f32)) -> bool {
        let ((vx, vy), (vw, vh)) = view(self.map, focus);
        let (ramp_x, ramp_y) = ramps();
        // A side where the view reaches the map's edge gets no ramp: the
        // map's margin absorbs there.
        let full = self.full();
        let (left, ramp_left) = if vx == 0 { (0, 0) } else { (vx + MARGIN, ramp_x) };
        let (top, ramp_top) = if vy == 0 { (0, 0) } else { (vy + MARGIN, ramp_y) };
        let (right, ramp_right) = if vx + vw == self.map.0 { (full.0, 0) } else { (vx + vw + MARGIN, ramp_x) };
        let (bottom, ramp_bottom) = if vy + vh == self.map.1 { (full.1, 0) } else { (vy + vh + MARGIN, ramp_y) };
        let ramp = [ramp_left, ramp_top, ramp_right, ramp_bottom];
        let window = (ramp != [0; 4]).then_some(Window {
            inner: (left, top, right, bottom),
            ramp,
            edge_damping: WAVE_REACH_DAMPING,
        });
        if window == self.window {
            return false;
        }
        self.window = window;
        // What the waves need on each axis, ramps included (full cells).
        let need_x = (left.saturating_sub(ramp_left), (right + ramp_right).min(full.0));
        let need_y = (top.saturating_sub(ramp_top), (bottom + ramp_bottom).min(full.1));
        let origin = (
            keep_around(self.origin.0, need_x, self.field.width(), full.0),
            keep_around(self.origin.1, need_y, self.field.height(), full.1),
        );
        // The window, in the kept field's cells.
        let (ox, oy) = origin;
        let local = window.map(|w| Window { inner: (left - ox, top - oy, right - ox, bottom - oy), ..w });
        if origin == self.origin {
            self.field.set_window(local);
            self.spectrum.set_window(local);
            return false;
        }
        self.relocate(origin, local);
        true
    }

    /// Moves the part kept to `origin`, waves living in `window` (in the
    /// moved field's cells) from now on.
    fn relocate(&mut self, origin: (usize, usize), window: Option<Window>) {
        let by = (origin.0 as i64 - self.origin.0 as i64, origin.1 as i64 - self.origin.1 as i64);
        let full = self.full();
        // Which edges of the part kept are the margin's own.
        let edges = [
            origin.0 == 0,
            origin.1 == 0,
            origin.0 + self.field.width() == full.0,
            origin.1 + self.field.height() == full.1,
        ];
        self.origin = origin;
        self.field.relocate(by, edges, window);
        self.spectrum.relocate(by, edges, window);
    }
}

/// The cells of a patch by rings two cells wide, from its edge in: row by row, and how many rings deep they are,
/// the last one being all that is deeper.
pub(super) fn ringed((x0, y0, x1, y1): Rect, rings: usize) -> impl Iterator<Item = (Rect, usize)> {
    (y0..y1).flat_map(move |y| {
        let deep = ((y - y0).min(y1 - 1 - y) / 2).min(rings - 1).min((x1 - x0) / 4);
        let sides = (0..deep).flat_map(move |d| {
            [((x0 + 2 * d, y, x0 + 2 * d + 2, y + 1), d), ((x1 - 2 * d - 2, y, x1 - 2 * d, y + 1), d)]
        });
        sides.chain([((x0 + 2 * deep, y, x1 - 2 * deep, y + 1), deep)])
    })
}

/// Where the part kept (`kept` cells of `full`) should start on one axis
/// for the waves to have cells `need` (from, to): where it is if they fit,
/// else moved so that most of the slack is ahead of the move.
fn keep_around(origin: usize, need: (usize, usize), kept: usize, full: usize) -> usize {
    let (from, to) = need;
    let fits_before = origin == 0 || from >= origin + CLEARANCE;
    let fits_after = origin + kept == full || to + CLEARANCE <= origin + kept;
    if fits_before && fits_after {
        return origin;
    }
    let slack = kept.saturating_sub(to - from + 2 * CLEARANCE);
    let behind = if fits_before { slack / 4 } else { slack - slack / 4 };
    from.saturating_sub(CLEARANCE + behind).min(full - kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_kept_always_holds_the_waves() {
        // The need slides along the whole axis and back, then jumps.
        let (kept, full, len) = (1000, 5000, 880);
        let mut origin = 0;
        let mut moves = 0;
        let path = (0..=full - len).chain((0..=full - len).rev()).chain([4000, 10, 2500]);
        for from in path {
            let to = from + len;
            let next = keep_around(origin, (from, to), kept, full);
            moves += (next != origin) as usize;
            origin = next;
            assert!(origin + kept <= full);
            assert!(origin == 0 || origin + CLEARANCE <= from, "{from}: starts at {origin}");
            assert!(origin + kept == full || to + CLEARANCE <= origin + kept, "{to}: starts at {origin}");
        }
        assert!(moves < 120, "moved {moves} times over 8000 cells");
    }

    #[test]
    fn no_wave_goes_where_none_may_pass() {
        use crate::tuning::{SHOT_LEVELS, VIOLET};
        let mut m = Medium::new((1200, 900), (600.0, 450.0));
        let none = m.live_in(3);
        assert!(none.1 == none.3, "still water: {none:?}");
        let (live, mut left_out) = (m.live(), 0);
        for step in 0..400 {
            match step {
                0 => m.emit(Burst::point(600, 450, SHOT_LEVELS[2])),
                60 => m.emit(Burst::point(500, 380, VIOLET)),
                _ => {}
            }
            let (x0, y0, x1, y1) = m.live_in(3);
            assert!(x0 >= live.0 && y0 >= live.1 && x1 <= live.2 && y1 <= live.3);
            let out: Vec<_> = (live.1..live.3).filter(|y| !(y0..y1).contains(y)).collect();
            left_out += out.len();
            for _ in 0..3 {
                m.step();
                assert!(out.iter().all(|&y| (live.0..live.2).all(|x| m.own_wavelength(x, y).is_none())), "{step}");
            }
        }
        assert!(left_out > 1000, "it leaves out {left_out} rows");
    }

    #[test]
    fn memory_does_not_grow_with_the_map() {
        let cells = |screens: usize| {
            let map = (screens * SCREEN_WIDTH, screens * SCREEN_HEIGHT);
            let m = Medium::new(map, (map.0 as f32 / 2.0, map.1 as f32 / 2.0));
            m.field.width() * m.field.height()
        };
        assert_eq!(cells(4), cells(20));
        assert!(cells(1) < cells(4), "a small map keeps no more than itself");
    }
}
