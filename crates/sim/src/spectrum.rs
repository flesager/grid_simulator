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
//! It is a game rule, not only a display: structures absorb according to
//! the wavelength read here. Where shots of different wavelengths overlap,
//! a structure sees their blend: a short and a long wave together can hurt
//! a structure of a color in between that neither hurts alone. The user
//! accepted that as a mechanic (docs/ROADMAP.md, open question 5).

use rayon::prelude::*;

use crate::wave::{ROWS_PER_TASK, SurfaceCell, Window, carry_over};
use crate::{Burst, MIN_WAVELENGTH, WaveField};

/// How fast the per-cell strength envelopes fade, per solver step. They hold each
/// channel's recent peak so the ratio stays steady through zero crossings.
const ENVELOPE_DECAY: f32 = 0.966;
/// Below this envelope, a cell has no wave worth coloring.
const QUIET: f32 = 1e-4;

/// The high channel of a field, and the per-cell envelopes.
pub(crate) struct Spectrum {
    high: WaveField,
    /// Wavelengths with all (shortest) and none (longest) of their shot in
    /// the high channel.
    shortest: f32,
    longest: f32,
    envelope_high: Vec<f32>,
    envelope_low: Vec<f32>,
}

impl Spectrum {
    /// A spectrum for `field` (same size, borders and walls as it has now)
    /// for shots from `shortest` to `longest` wavelength.
    pub(crate) fn new(field: &WaveField, (shortest, longest): (f32, f32)) -> Self {
        assert!(MIN_WAVELENGTH <= shortest && shortest < longest, "bad wavelength range");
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
        Self { high, shortest, longest, envelope_high: vec![0.0; cells], envelope_low: vec![0.0; cells] }
    }

    /// Share of a shot that goes to the high channel: 1 at the shortest
    /// wavelength, 0 at the longest.
    fn high_share(&self, wavelength: f32) -> f32 {
        ((self.longest - wavelength) / (self.longest - self.shortest)).clamp(0.0, 1.0)
    }

    /// Mirrors the absorbing walls of the real field (see
    /// `WaveField::add_surface`).
    pub(crate) fn add_surface(&mut self, cells: impl IntoIterator<Item = SurfaceCell>) {
        self.high.add_surface(cells);
    }

    /// Mirrors `WaveField::mark_wall_row`.
    pub(crate) fn mark_wall_row(&mut self, y: usize, xs: (usize, usize), wall: bool) {
        self.high.mark_wall_row(y, xs, wall);
    }

    /// Mirrors a wall change made to the real field (see
    /// `WaveField::set_wall_row`).
    pub(crate) fn set_wall_row(&mut self, y: usize, xs: (usize, usize), wall: bool) {
        self.high.set_wall_row(y, xs, wall);
    }

    /// Mirrors the real field's window: same damping, same cells computed.
    /// Where the window leaves, the envelopes are set to rest too.
    pub(crate) fn set_window(&mut self, window: Option<Window>) {
        let old = self.high.live_cells();
        self.high.set_window(window);
        let new = self.high.live_cells();
        let w = self.high.width();
        let (high, low) = (&mut self.envelope_high, &mut self.envelope_low);
        crate::wave::left_behind(old, new, |x, y| {
            high[y * w + x] = 0.0;
            low[y * w + x] = 0.0;
        });
    }

    /// Mirrors the real field's move to another part of a larger one (see
    /// `WaveField::relocate`), envelopes included.
    pub(crate) fn relocate(&mut self, by: (i64, i64), layers: [bool; 4], window: Option<Window>) {
        let old = self.high.live_cells();
        self.high.relocate(by, layers, window);
        let new = self.high.live_cells();
        let size = (self.high.width(), self.high.height());
        for envelope in [&mut self.envelope_high, &mut self.envelope_low] {
            carry_over(envelope, size, by, old, new);
        }
    }

    /// Mirrors a damping change made to the real field: same coefficients,
    /// so the channels stay proportional (the field stays linear).
    pub(crate) fn set_damping(&mut self, x: usize, y: usize, damping: f32) {
        self.high.set_damping(x, y, damping);
    }

    /// Mirrors a burst fired into the real field.
    pub(crate) fn fire(&mut self, burst: Burst) {
        let share = self.high_share(burst.wavelength());
        self.high.fire(Burst { amplitude: burst.amplitude * share, ..burst });
    }

    /// Advances the high channel by one tick, in step with `field` (call
    /// right after `field.step()`), and updates the envelopes.
    pub(crate) fn step(&mut self, field: &WaveField) {
        self.high.step();
        debug_assert_eq!(self.high.steps(), field.steps(), "spectrum out of step with its field");
        // Only where waves are computed: elsewhere they are at rest, and so
        // are the envelopes (see `set_window`).
        let width = field.width();
        let (left, top, right, bottom) = self.high.live_cells();
        let (real, high) = (field.values(), self.high.values());
        let update_row = |row: usize, eh: &mut [f32], el: &mut [f32]| {
            let start = row * width;
            let waves = real[start + left..start + right].iter().zip(&high[start + left..start + right]);
            let envelopes = eh[left..right].iter_mut().zip(&mut el[left..right]);
            for ((eh, el), (&r, &h)) in envelopes.zip(waves) {
                *eh = (*eh * ENVELOPE_DECAY).max(h.abs());
                *el = (*el * ENVELOPE_DECAY).max((r - h).abs());
            }
        };
        let rows_high = &mut self.envelope_high[top * width..bottom * width];
        let rows_low = &mut self.envelope_low[top * width..bottom * width];
        // Each cell on its own: the same result on any number of threads.
        match crate::wave::solver_pool() {
            Some(pool) => pool.install(|| {
                rows_high
                    .par_chunks_mut(width)
                    .zip(rows_low.par_chunks_mut(width))
                    .with_min_len(ROWS_PER_TASK)
                    .enumerate()
                    .for_each(|(k, (eh, el))| update_row(k + top, eh, el))
            }),
            None => rows_high
                .chunks_mut(width)
                .zip(rows_low.chunks_mut(width))
                .enumerate()
                .for_each(|(k, (eh, el))| update_row(k + top, eh, el)),
        }
    }

    /// Wavelength of the waves at a cell: exact
    /// where one shot passes, a strength-weighted blend where several
    /// overlap. `None` where there is no wave.
    pub(crate) fn wavelength(&self, x: usize, y: usize) -> Option<f32> {
        let i = y * self.high.width() + x;
        let (h, l) = (self.envelope_high[i], self.envelope_low[i]);
        let total = h + l;
        (total > QUIET).then(|| self.longest - (h / total) * (self.longest - self.shortest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beam(wavelength: f32, aim: (f32, f32)) -> Burst {
        Burst::beam(100, 100, wavelength, aim, 10.0)
    }

    #[test]
    fn a_single_shot_reads_its_exact_wavelength_everywhere() {
        for wavelength in [8.0, 20.0, 48.0] {
            let mut field = WaveField::new(200, 200);
            let mut spectrum = Spectrum::new(&field, (8.0, 48.0));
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
        let mut spectrum = Spectrum::new(&field, (8.0, 48.0));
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
    fn quiet_cells_have_no_wavelength() {
        let field = WaveField::new(50, 50);
        let spectrum = Spectrum::new(&field, (8.0, 48.0));
        assert_eq!(spectrum.wavelength(25, 25), None);
    }
}
