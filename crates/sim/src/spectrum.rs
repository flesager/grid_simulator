// SPDX-License-Identifier: GPL-3.0-or-later
//! Which frequencies pass where, exactly, by superposition.
//!
//! The wave equation is linear: a field driven by several sources is the
//! sum of the fields each source would make alone. So besides the real
//! field, a second field (the "high" channel) receives only a share of each
//! shot: all of a shot at the shortest wavelength, none of one at the
//! longest, in proportion in between. Wherever a single shot passes, the
//! high channel is that exact share of the real wave, so the ratio between
//! the two gives the shot's wavelength at every cell, from the first tick,
//! echoes included. Where shots of different wavelengths overlap, it gives
//! the proportion of each.
//!
//! The cost is a second field to simulate. The real field is unchanged.
//!
//! Waves longer than the longest shot (violet, which only exchangers send
//! out) go in a third field, the "beyond" channel, on the same principle:
//! all of a wave at the furthest wavelength, none at the longest shot's. It
//! only exists while such waves are there: the rest of the time, nothing it
//! could change or cost. The cannons' shots never enter it, so no blend of them
//! ever reads as longer than their longest.
//!
//! It is a game rule, not only a display: structures absorb according to
//! the wavelength read here. Where shots of different wavelengths overlap,
//! a structure sees their blend: a short and a long wave together can hurt
//! a structure of a color in between that neither hurts alone. The user
//! accepted that as a mechanic (docs/ROADMAP.md, open question 5).

use crate::tuning::SHOT_LEVELS;
use crate::wave::{CALMS_EVERY, Open, Stirred, SurfaceCell, Window, carry_over, share_rows};
use crate::{Burst, MIN_WAVELENGTH, WaveField};

/// How fast the per-cell strength envelopes fade, per solver step. They hold each
/// channel's recent peak so the ratio stays steady through zero crossings.
const ENVELOPE_DECAY: f32 = 0.966;
/// Below this envelope, a cell has no wave worth coloring.
const QUIET: f32 = 1e-4;
/// How often the beyond channel is checked for waves left, in solver steps.
const CHECK_EVERY: u64 = 90;

/// The high channel of a field, and the per-cell envelopes.
pub(crate) struct Spectrum {
    high: WaveField,
    /// Wavelengths with all (shortest) and none (longest) of their shot in
    /// the high channel.
    shortest: f32,
    longest: f32,
    envelope_high: Vec<f32>,
    envelope_low: Vec<f32>,
    /// Where the envelopes may move: where the field is open, and one cell into the walls around.
    open: Open,
    /// The rows where the envelopes may not be at rest.
    stirred: Stirred,
    /// The longest wave of all, whole in the beyond channel.
    furthest: f32,
    beyond: Option<Beyond>,
}

/// The channel of the waves longer than the longest shot, and its
/// envelopes.
struct Beyond {
    field: WaveField,
    envelope: Vec<f32>,
}

impl Spectrum {
    /// A spectrum for `field` (same size, borders and walls as it has now)
    /// for shots from `shortest` to `longest` wavelength, and other waves up
    /// to `furthest`.
    pub(crate) fn new(field: &WaveField, (shortest, longest): (f32, f32), furthest: f32) -> Self {
        assert!(MIN_WAVELENGTH <= shortest && shortest < longest && longest < furthest, "bad wavelength range");
        let mut high = WaveField::new(field.width(), field.height());
        high.set_absorbing_edges(field.absorbing_edges());
        high.set_sponge(field.sponge_width(), field.sponge_damping());
        for y in 0..field.height() {
            for x in 0..field.width() {
                if field.is_wall(x, y) {
                    high.set_wall(x, y, true);
                }
            }
        }
        let cells = field.width() * field.height();
        let (envelope_high, envelope_low) = (vec![0.0; cells], vec![0.0; cells]);
        Self {
            high,
            shortest,
            longest,
            envelope_high,
            envelope_low,
            open: Open::new(field.width(), field.height()),
            stirred: Stirred::NONE,
            furthest,
            beyond: None,
        }
    }

    /// Share of a shot that goes to the high channel: 1 at the shortest
    /// wavelength, 0 at the longest.
    fn high_share(&self, wavelength: f32) -> f32 {
        ((self.longest - wavelength) / (self.longest - self.shortest)).clamp(0.0, 1.0)
    }

    /// Share of a wave that goes to the beyond channel: 0 up to the longest
    /// shot, 1 at the furthest wavelength.
    fn beyond_share(&self, wavelength: f32) -> f32 {
        ((wavelength - self.longest) / (self.furthest - self.longest)).clamp(0.0, 1.0)
    }

    /// The channels' fields: all follow the real one.
    fn channels(&mut self) -> impl Iterator<Item = &mut WaveField> {
        std::iter::once(&mut self.high).chain(self.beyond.as_mut().map(|b| &mut b.field))
    }

    /// The channels' envelopes.
    fn envelopes(&mut self) -> impl Iterator<Item = &mut Vec<f32>> {
        [&mut self.envelope_high, &mut self.envelope_low]
            .into_iter()
            .chain(self.beyond.as_mut().map(|b| &mut b.envelope))
    }

    /// Mirrors the absorbing walls of the real field (see
    /// `WaveField::add_surface`).
    pub(crate) fn add_surface(&mut self, cells: &[SurfaceCell]) {
        self.channels().for_each(|c| c.add_surface(cells.iter().copied()));
    }

    /// Mirrors `WaveField::mark_wall_row`.
    pub(crate) fn mark_wall_row(&mut self, y: usize, xs: (usize, usize), wall: bool) {
        self.channels().for_each(|c| c.mark_wall_row(y, xs, wall));
        self.open_up(y, xs, wall);
    }

    /// Mirrors a wall change made to the real field (see
    /// `WaveField::set_wall_row`).
    pub(crate) fn set_wall_row(&mut self, y: usize, xs: (usize, usize), wall: bool) {
        self.channels().for_each(|c| c.set_wall_row(y, xs, wall));
        self.open_up(y, xs, wall);
    }

    /// The envelopes move again where a wall goes, and one cell around.
    fn open_up(&mut self, y: usize, (x0, x1): (usize, usize), wall: bool) {
        if !wall && x0 < x1 {
            let (width, height) = (self.high.width(), self.high.height());
            let xs = (x0.saturating_sub(1), (x1 + 1).min(width));
            (y.saturating_sub(1)..(y + 2).min(height)).for_each(|y| self.open.opened(y, xs));
        }
    }

    /// Looks again at where the envelopes may move. Not in the walls, but at their face, that may hold a value
    /// (see `SurfaceCell`), and where a wave had been before they came.
    fn find_open(&mut self) {
        let (width, height, walls) = (self.high.width(), self.high.height(), self.high.walls());
        let (high, low) = (&self.envelope_high, &self.envelope_low);
        let beyond = self.beyond.as_ref().map(|b| &b.envelope);
        let is_wall = |x: usize, y: usize| walls[y * width + x];
        self.open.refresh(width, |x, y| {
            let i = y * width + x;
            walls[i]
                && high[i] == 0.0
                && low[i] == 0.0
                && beyond.is_none_or(|b| b[i] == 0.0)
                && (x == 0 || is_wall(x - 1, y))
                && (x + 1 == width || is_wall(x + 1, y))
                && (y == 0 || is_wall(x, y - 1))
                && (y + 1 == height || is_wall(x, y + 1))
        });
    }

    /// Mirrors `WaveField::slow_row`.
    pub(crate) fn slow_row(&mut self, y: usize, xs: (usize, usize), speed: f32) {
        self.channels().for_each(|f| f.slow_row(y, xs, speed));
    }

    /// Mirrors `WaveField::calm_row`.
    pub(crate) fn calm_row(&mut self, y: usize, xs: (usize, usize), share: f32) {
        self.channels().for_each(|c| c.calm_row(y, xs, share));
    }

    /// Slows the blue of the waves in the cells `x0..x1` of row `y` of the real field, or else the red
    /// and the violet, by this share of how much they just moved: each cell is a sum of the three, that
    /// the channels tell apart, and each goes as if it were alone. A rub, that only takes energy.
    pub(crate) fn tint_row(&mut self, field: &mut WaveField, y: usize, xs: (usize, usize), blue: bool, share: f32) {
        let (of_blue, of_red) = (self.high_share(SHOT_LEVELS[0]), self.high_share(SHOT_LEVELS[2]));
        // Where one of them is still water, it is not computed: what one would write there would never go
        // out. It has none of its color there, then.
        if !field.stirred().has(y) {
            return;
        }
        let has_high = self.high.stirred().has(y);
        let violets = self.beyond.as_mut().filter(|b| b.field.stirred().has(y));
        let mut beyond = violets.map(|b| b.field.states_of_row(y, xs));
        let ([real, real_was], [high, high_was]) = (field.states_of_row(y, xs), self.high.states_of_row(y, xs));
        for k in 0..real.len() {
            // How much each moved in this step.
            let moved = |now: &[f32], was: &[f32]| now[k] - was[k];
            let violet = beyond.as_ref().map_or(0.0, |[now, was]| moved(now, was));
            let (all, of_high) = (moved(real, real_was) - violet, moved(high, high_was));
            let cold = if has_high { (of_high - of_red * all) / (of_blue - of_red) } else { 0.0 };
            let hot = if has_high { all - cold } else { 0.0 };
            if blue {
                (real[k], high[k]) = (real[k] - share * cold, high[k] - share * of_blue * cold);
            } else {
                (real[k], high[k]) = (real[k] - share * (hot + violet), high[k] - share * of_red * hot);
                if let Some([now, _]) = &mut beyond {
                    now[k] -= share * violet;
                }
            }
        }
    }

    /// What goes through the cells `x0..x1` of row `y` of the real field takes this color, by this share,
    /// and goes on as it was: what each cell has too much or too little of in the high channel, for how
    /// it just moved, is rubbed out there. Violet goes through as it is.
    pub(crate) fn dress_row(&mut self, field: &mut WaveField, y: usize, xs: (usize, usize), color: f32, share: f32) {
        let of_color = self.high_share(color);
        // Where a channel is still water, it is not computed (see `tint_row`).
        if !field.stirred().has(y) || !self.high.stirred().has(y) {
            return;
        }
        let violets = self.beyond.as_mut().filter(|b| b.field.stirred().has(y));
        let beyond = violets.map(|b| b.field.states_of_row(y, xs));
        let ([real, real_was], [high, high_was]) = (field.states_of_row(y, xs), self.high.states_of_row(y, xs));
        for k in 0..real.len() {
            let violet = beyond.as_ref().map_or(0.0, |[now, was]| now[k] - was[k]);
            let all = real[k] - real_was[k] - violet;
            high[k] -= share * (high[k] - high_was[k] - of_color * all);
        }
    }

    /// Over the cells `x0..x1` of row `y`: how high the waves are, squared; that times their color; how
    /// fast they move, squared.
    pub(crate) fn heard_in_row(&self, field: &WaveField, y: usize, xs: (usize, usize)) -> [f32; 3] {
        if !field.stirred().has(y) || !self.high.stirred().has(y) {
            return [0.0; 3];
        }
        let ([real, was], [high, _]) = (field.row(y, xs), self.high.row(y, xs));
        let wide = self.longest - self.shortest;
        (0..real.len()).fold([0.0; 3], |[height, by_color, speed], k| {
            let moved = real[k] - was[k];
            let colored = (self.longest * real[k] - wide * high[k]) * real[k];
            [height + real[k] * real[k], by_color + colored, speed + moved * moved]
        })
    }

    /// Mirrors the real field's window: same damping, same cells computed.
    /// Where the window leaves, the envelopes are set to rest too.
    pub(crate) fn set_window(&mut self, window: Option<Window>) {
        let old = self.high.live_cells();
        self.channels().for_each(|c| c.set_window(window));
        let new = self.high.live_cells();
        let w = self.high.width();
        for envelope in self.envelopes() {
            crate::wave::left_behind(old, new, |x, y| envelope[y * w + x] = 0.0);
        }
    }

    /// Mirrors the real field's move to another part of a larger one (see
    /// `WaveField::relocate`), envelopes included.
    pub(crate) fn relocate(&mut self, by: (i64, i64), layers: [bool; 4], window: Option<Window>) {
        let old = self.high.live_cells();
        self.channels().for_each(|c| c.relocate(by, layers, window));
        let new = self.high.live_cells();
        let size = (self.high.width(), self.high.height());
        self.stirred = self.stirred.moved(by.1, size.1);
        self.open.forget(size.0);
        for envelope in self.envelopes() {
            carry_over(envelope, size, by, old, new);
        }
    }

    /// Mirrors a damping change made to the real field: same coefficients,
    /// so the channels stay proportional (the field stays linear).
    pub(crate) fn set_damping(&mut self, x: usize, y: usize, damping: f32) {
        self.channels().for_each(|c| c.set_damping(x, y, damping));
    }

    /// Mirrors a burst fired into the real field.
    #[cfg(test)]
    pub(crate) fn fire(&mut self, burst: Burst) {
        self.fire_in(burst, burst.wavelength());
    }

    /// The same, in a borrowed coat: it reads as this color, whatever its step.
    pub(crate) fn fire_in(&mut self, burst: Burst, color: f32) {
        let share = self.high_share(color);
        self.high.fire(Burst { amplitude: burst.amplitude * share, ..burst });
        // A point source sets its cell: once the beyond channel exists, it
        // must do so there too, even with nothing to send.
        let share = self.beyond_share(color);
        if share > 0.0 || self.beyond.is_some() {
            let high = &self.high;
            let still = || Beyond { field: high.at_rest(), envelope: vec![0.0; high.values().len()] };
            let beyond = self.beyond.get_or_insert_with(still);
            beyond.field.fire(Burst { amplitude: burst.amplitude * share, ..burst });
        }
    }

    /// The rows out of which there is no wave to color, nor will be for so many steps of `field` and its
    /// channels.
    pub(crate) fn stirred_in(&self, field: &WaveField, steps: usize) -> Stirred {
        let beyond = self.beyond.as_ref().map_or(Stirred::NONE, |b| b.field.stirred_in(steps));
        self.stirred.with(field.stirred_in(steps)).with(self.high.stirred_in(steps)).with(beyond)
    }

    /// The runs of row `y`, among these cells, out of which there is no wave to color.
    pub(crate) fn open_runs(&self, y: usize, xs: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
        self.open.runs(y, xs).filter(move |_| self.stirred.has(y))
    }

    /// Advances the channels by one tick, in step with `field` (call
    /// right after `field.step()`), and updates the envelopes.
    pub(crate) fn step(&mut self, field: &WaveField) {
        self.channels().for_each(WaveField::step);
        debug_assert_eq!(self.high.steps(), field.steps(), "spectrum out of step with its field");
        // Only where waves are computed: elsewhere they are at rest, and so
        // are the envelopes (see `set_window`).
        let width = field.width();
        let (left, top, right, bottom) = self.high.live_cells();
        // Nor where neither the waves nor the envelopes are more than still water.
        let waves = field.stirred().with(self.high.stirred());
        self.stirred = self.stirred.with(waves).with(self.beyond.as_ref().map_or(Stirred::NONE, |b| b.field.stirred()));
        if field.steps().is_multiple_of(CALMS_EVERY) {
            self.settle(waves);
        }
        let (top, bottom) = self.stirred.within(top, bottom);
        if top == bottom && self.beyond.is_none() {
            return;
        }
        if self.open.is_stale() {
            self.find_open();
        }
        let open = &self.open;
        let (real, high) = (field.values(), self.high.values());
        let beyond = self.beyond.as_ref().map(|b| b.field.values());
        let update_run = |row: usize, eh: &mut [f32], el: &mut [f32], (left, right): (usize, usize)| {
            let cells = row * width + left..row * width + right;
            let waves = real[cells.clone()].iter().zip(&high[cells.clone()]);
            let envelopes = eh[left..right].iter_mut().zip(&mut el[left..right]);
            if let Some(beyond) = beyond {
                for (((eh, el), (&r, &h)), &b) in envelopes.zip(waves).zip(&beyond[cells]) {
                    *eh = (*eh * ENVELOPE_DECAY).max(h.abs());
                    *el = (*el * ENVELOPE_DECAY).max((r - h - b).abs());
                }
                return;
            }
            for ((eh, el), (&r, &h)) in envelopes.zip(waves) {
                *eh = (*eh * ENVELOPE_DECAY).max(h.abs());
                *el = (*el * ENVELOPE_DECAY).max((r - h).abs());
            }
        };
        let update_row = |row: usize, eh: &mut [f32], el: &mut [f32]| {
            open.runs(row, (left, right)).for_each(|run| update_run(row, eh, el, run));
        };
        let rows_high = &mut self.envelope_high[top * width..bottom * width];
        let rows_low = &mut self.envelope_low[top * width..bottom * width];
        // Each cell on its own: the same result on any number of threads.
        let pool = crate::wave::solver_pool();
        share_rows(pool, [rows_high, rows_low], width, |k, [eh, el]| update_row(k + top, eh, el));
        let Some(Beyond { field, envelope }) = &mut self.beyond else { return };
        let values = field.values();
        let update_row = |(k, row): (usize, &mut [f32])| {
            let start = (k + top) * width;
            for (from, to) in open.runs(k + top, (left, right)) {
                for (e, b) in row[from..to].iter_mut().zip(&values[start + from..start + to]) {
                    *e = (*e * ENVELOPE_DECAY).max(b.abs());
                }
            }
        };
        let rows = &mut envelope[top * width..bottom * width];
        share_rows(pool, [&mut *rows], width, |k, [row]| update_row((k, row)));
        // Nothing worth coloring left in it: done with, until the next
        // such wave.
        let checked = field.steps().is_multiple_of(CHECK_EVERY) && field.bursts().all(|b| b.amplitude == 0.0);
        if checked && rows.iter().all(|&e| e < QUIET / 10.0) {
            self.beyond = None;
        }
    }

    /// Forgets the rows, from the first and from the last, where nothing is left of
    /// waves gone by: far less than what shows.
    fn settle(&mut self, waves: Stirred) {
        const NOTHING: f32 = 1e-30;
        let w = self.high.width();
        let (from, to) = waves.within(0, self.high.height());
        let (high, low) = (&self.envelope_high, &self.envelope_low);
        let beyond = self.beyond.as_ref().map(|b| &b.envelope);
        let faint = |row: &[f32]| row.iter().all(|&e| e < NOTHING);
        let still = |y: usize| {
            let row = y * w..(y + 1) * w;
            let there = (from..to).contains(&y);
            !there && faint(&high[row.clone()]) && faint(&low[row.clone()]) && beyond.is_none_or(|b| faint(&b[row]))
        };
        let left = self.stirred.without(still);
        let calmed: Vec<usize> = (0..self.high.height()).filter(|&y| self.stirred.has(y) && !left.has(y)).collect();
        for y in calmed {
            self.envelopes().for_each(|e| e[y * w..(y + 1) * w].fill(0.0));
        }
        self.stirred = left;
    }

    /// Wavelength of the waves at a cell: exact
    /// where one shot passes, a strength-weighted blend where several
    /// overlap. `None` where there is no wave.
    #[cfg(test)]
    pub(crate) fn wavelength(&self, x: usize, y: usize) -> Option<f32> {
        self.waves(x, y).map(|w| w.0)
    }

    /// The same, and how high they are there.
    pub(crate) fn waves(&self, x: usize, y: usize) -> Option<(f32, f32)> {
        let i = y * self.high.width() + x;
        let (h, l) = (self.envelope_high[i], self.envelope_low[i]);
        let b = self.beyond.as_ref().map_or(0.0, |b| b.envelope[i]);
        let total = h + l + b;
        (total > QUIET).then(|| {
            let wavelength = self.longest - (h / total) * (self.longest - self.shortest)
                + (b / total) * (self.furthest - self.longest);
            (wavelength, total)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skipping still water and the inside of the rock changes nothing, bit for bit: the same shots, walls that
    /// come and go, absorbing walls, window and moves, once with every cell computed.
    #[test]
    fn still_water_skipped_changes_nothing() {
        let (w, h) = (260, 220);
        let run = |all: bool| {
            let mut field = WaveField::new(w, h);
            let mut spectrum = Spectrum::new(&field, (15.0, 66.0), 96.0);
            let walls = |f: &mut WaveField, s: &mut Spectrum| {
                for y in 60..120 {
                    f.set_wall_row(y, (150, 230), true);
                    s.set_wall_row(y, (150, 230), true);
                }
                let absorbs = (60..120)
                    .map(|y| SurfaceCell {
                        at: (150, y),
                        open: (149, y),
                        share: 1.0,
                        factor: crate::wave::surface_factor(0.4),
                    })
                    .collect::<Vec<_>>();
                f.add_surface(absorbs.iter().copied());
                s.add_surface(&absorbs);
            };
            walls(&mut field, &mut spectrum);
            field.keep_faint();
            spectrum.high.keep_faint();
            let mut seen = Vec::new();
            for t in 0..2600u64 {
                match t {
                    200 | 900 | 980 | 1120 | 1580 => {
                        let b = Burst::beam(
                            100,
                            90,
                            if t == 900 { 66.0 } else { 15.0 },
                            (1.0, if t < 950 { 0.2 } else { 0.0 }),
                            8.0,
                        );
                        field.fire(b);
                        spectrum.fire(b);
                    }
                    500 => {
                        field.fire(Burst::point(60, 170, 96.0));
                        spectrum.fire(Burst::point(60, 170, 96.0));
                    }
                    700 => {
                        let win = Window { inner: (30, 30, 230, 190), ramp: [20, 20, 20, 20], edge_damping: 0.08 };
                        field.set_window(Some(win));
                        spectrum.set_window(Some(win));
                    }
                    1300 => {
                        let win = Window { inner: (30, 30, 230, 190), ramp: [20, 20, 20, 20], edge_damping: 0.08 };
                        field.relocate((0, 25), [true, false, true, false], Some(win));
                        spectrum.relocate((0, 25), [true, false, true, false], Some(win));
                        walls(&mut field, &mut spectrum);
                    }
                    // A door in the rock, that blue goes through: it shuts over it, once just before the move.
                    1000 | 1290 | 1600 | 1750 => {
                        for y in 80..100 {
                            field.set_wall_row(y, (150, 200), t == 1290 || t == 1750);
                            spectrum.set_wall_row(y, (150, 200), t == 1290 || t == 1750);
                        }
                    }
                    _ => {}
                }
                // A row of the rock where no wave ever was, neither before the move nor after.
                if [300, 1400].contains(&t) && !all {
                    let inside = spectrum.open.runs(85, (0, w)).all(|(from, to)| to <= 190 || from >= 190);
                    assert!(inside, "the inside of the rock is skipped");
                }
                if all {
                    field.compute_all();
                    spectrum.channels().for_each(WaveField::compute_all);
                    spectrum.open = Open::all(w, h);
                    field.stir_all();
                    spectrum.channels().for_each(WaveField::stir_all);
                    spectrum.stirred = Stirred::rows(0, h);
                }
                field.step();
                spectrum.step(&field);
                if t % 37 == 0 {
                    let values = field.values().iter().chain(spectrum.high.values()).map(|v| v.to_bits());
                    let read = (0..w * h).map(|i| spectrum.wavelength(i % w, i / w).map_or(0, f32::to_bits));
                    seen.push(values.chain(read).collect::<Vec<u32>>());
                }
            }
            seen
        };
        let (skipped, whole) = (run(false), run(true));
        for (k, (a, b)) in skipped.iter().zip(&whole).enumerate() {
            // Both zeros are still water.
            let same = a.iter().zip(b).all(|(&x, &y)| x == y || f32::from_bits(x) == f32::from_bits(y));
            assert!(same, "step {}", k * 37);
        }
    }

    fn beam(wavelength: f32, aim: (f32, f32)) -> Burst {
        Burst::beam(100, 100, wavelength, aim, 10.0)
    }

    #[test]
    fn a_single_shot_reads_its_exact_wavelength_everywhere() {
        for wavelength in [8.0, 20.0, 48.0, 56.0, 64.0] {
            let mut field = WaveField::new(200, 200);
            let mut spectrum = Spectrum::new(&field, (8.0, 48.0), 64.0);
            field.fire(beam(wavelength, (1.0, 0.3)));
            spectrum.fire(beam(wavelength, (1.0, 0.3)));
            for t in 0..300 {
                field.step();
                spectrum.step(&field);
                if t % 50 != 49 {
                    continue;
                }
                for y in 0..200 {
                    for x in 0..200 {
                        if field.values()[y * 200 + x].abs() > 0.01 {
                            let w = spectrum.wavelength(x, y).unwrap();
                            assert!((w - wavelength).abs() < 0.01, "λ {wavelength}, tick {t}: ({x}, {y}) reads {w}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_later_shot_does_not_recolor_an_earlier_one() {
        // λ 48 aimed down, then λ 8 aimed up: the long wave's cells below
        // the shooter keep reading 48.
        let mut field = WaveField::new(200, 200);
        let mut spectrum = Spectrum::new(&field, (8.0, 48.0), 64.0);
        field.fire(beam(48.0, (0.0, 1.0)));
        spectrum.fire(beam(48.0, (0.0, 1.0)));
        for t in 0..260 {
            if t == 120 {
                field.fire(beam(8.0, (0.0, -1.0)));
                spectrum.fire(beam(8.0, (0.0, -1.0)));
            }
            field.step();
            spectrum.step(&field);
        }
        let probe = 160 * 200 + 100; // 60 cells below the source
        assert!(field.values()[probe].abs() > 0.01);
        let w = spectrum.wavelength(100, 160).unwrap();
        assert!(w > 46.0, "long wave below the shooter reads {w}");
    }

    #[test]
    fn longer_waves_leave_the_reading_of_shots_alone() {
        // A field that knows of no wave past the shots', and one where a
        // longer wave was sent and has died out: the same reading of two
        // overlapping shots.
        let read = |longer_first: bool| {
            let mut field = WaveField::new(200, 200);
            let mut spectrum = Spectrum::new(&field, (8.0, 48.0), 64.0);
            if longer_first {
                field.fire(beam(64.0, (1.0, 0.0)));
                spectrum.fire(beam(64.0, (1.0, 0.0)));
                for _ in 0..4000 {
                    field.step();
                    spectrum.step(&field);
                }
            }
            for wavelength in [8.0, 48.0] {
                field.fire(beam(wavelength, (1.0, 0.0)));
                spectrum.fire(beam(wavelength, (1.0, 0.0)));
            }
            for _ in 0..150 {
                field.step();
                spectrum.step(&field);
            }
            assert!(spectrum.beyond.is_none(), "the longer wave's channel outlived it");
            (110..160).map(|x| spectrum.wavelength(x, 100).unwrap()).collect::<Vec<_>>()
        };
        for (a, b) in read(false).iter().zip(read(true)) {
            assert!((a - b).abs() < 0.5, "{a} and {b}");
        }
    }

    #[test]
    fn a_point_source_leaves_longer_waves_exact() {
        // A silent point source (it still holds its cell) in the way of a
        // longer wave, fired before or after it: the wave reads the same.
        for before in [true, false] {
            let mut field = WaveField::new(200, 200);
            let mut spectrum = Spectrum::new(&field, (8.0, 48.0), 64.0);
            let silent = Burst { amplitude: 0.0, cycles: 20.0, ..Burst::point(130, 100, 20.0) };
            let mut bursts = [silent, beam(64.0, (1.0, 0.0))];
            if !before {
                bursts.reverse();
            }
            for burst in bursts {
                field.fire(burst);
                spectrum.fire(burst);
            }
            for _ in 0..200 {
                field.step();
                spectrum.step(&field);
            }
            for i in (0..200 * 200).filter(|&i| field.values()[i].abs() > 0.01) {
                let w = spectrum.wavelength(i % 200, i / 200).unwrap();
                assert!((w - 64.0).abs() < 0.1, "source first: {before}, cell {i} reads {w}");
            }
        }
    }

    #[test]
    fn quiet_cells_have_no_wavelength() {
        let field = WaveField::new(50, 50);
        let spectrum = Spectrum::new(&field, (8.0, 48.0), 64.0);
        assert_eq!(spectrum.wavelength(25, 25), None);
    }
}
