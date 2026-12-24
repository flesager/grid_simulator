// SPDX-License-Identifier: GPL-3.0-or-later
//! Exchangers: mirrors that change the color of the waves on one of their
//! sides.

use super::{Charge, Kind, Rect, Structure, absorbed, outward, placed};
use crate::footprint::Side;
use crate::tuning::{
    ABSORPTION_BAND, BURST_AMPLITUDE, BURST_CYCLES, EXCHANGER_APERTURE, EXCHANGER_GAIN, WAVE_STEPS_PER_TICK,
};
use crate::weapon::{LONGEST_WAVELENGTH, MIN_SHOT_WAVELENGTH, shot_strength};
use crate::{Burst, SPEED};

/// How far ahead of an exchanger its burst starts, in cells: clear of its
/// face, the source of a beam being two lines.
const EXCHANGER_MUZZLE: f32 = 4.0;
/// How much farther ahead it starts for a slanted beam, in half-widths of
/// its source times the slant's sine.
const EXCHANGER_CLEAR: f32 = 1.5;
/// The most slanted beam it sends, as the sine of its angle to the face's
/// normal (60°).
const EXCHANGER_MAX_SIN: f32 = 0.866;
/// Open ground a map must leave in front of its face, in cells.
const EXCHANGER_ROOM: usize = 12;

/// What an exchanger does: hit long enough on its `face` by waves near its
/// `input` color, it sends a burst of its `output` color back, as a mirror
/// would: at the same angle as the waves came in, on the other side of the
/// face's normal. Never breaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchanger {
    /// The wavelength it takes in, in cells.
    pub input: f32,
    /// The wavelength it sends out, in cells.
    pub output: f32,
    /// The side it works on; the others only reflect, like scenery.
    pub face: Side,
}

impl Exchanger {
    /// The axis along its face: a step of one cell, right or down.
    pub(crate) fn along(&self) -> (usize, usize) {
        match self.face {
            Side::Top | Side::Bottom => (1, 0),
            Side::Left | Side::Right => (0, 1),
        }
    }
}

impl Structure {
    /// A rectangular exchanger (see `Exchanger`), turning `input` into
    /// `output` on its side `face`.
    pub fn exchanger(rect: Rect, input: f32, output: f32, face: Side) -> Self {
        for color in [input, output] {
            assert!((MIN_SHOT_WAVELENGTH..=LONGEST_WAVELENGTH).contains(&color), "no wave has the color {color}");
        }
        assert!((input - output).abs() > ABSORPTION_BAND, "an exchanger from {input} to {output} would feed itself");
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Exchanger(Exchanger { input, output, face }))
    }

    /// What it exchanges, if it is an exchanger.
    pub fn exchange(&self) -> Option<Exchanger> {
        match self.kind {
            Kind::Exchanger(e) => Some(e),
            _ => None,
        }
    }

    /// For an exchanger: the cells in front of its face that must be open
    /// for waves to come and go, or `None` if they are not all on the map.
    pub(crate) fn face_room(&self) -> Option<Rect> {
        let (x0, y0, x1, y1) = self.bounds();
        match self.exchange()?.face {
            Side::Right => Some((x1, y0, x1 + EXCHANGER_ROOM, y1)),
            Side::Left => Some((x0.checked_sub(EXCHANGER_ROOM)?, y0, x0, y1)),
            Side::Bottom => Some((x0, y1, x1, y1 + EXCHANGER_ROOM)),
            Side::Top => Some((x0, y0.checked_sub(EXCHANGER_ROOM)?, x1, y0)),
        }
    }

    /// For an exchanger: sends its burst if it took in enough and the last
    /// one is over. A strong wave held on it makes it fire again and again.
    /// The burst leaves from its whole face; its source is in map cells.
    pub(crate) fn discharge(&mut self) -> Option<Burst> {
        let Kind::Exchanger(Exchanger { output, face, .. }) = self.kind else { return None };
        self.busy = self.busy.saturating_sub(1);
        if self.charge.level < 1.0 || self.busy > 0 {
            return None;
        }
        // Mirror's law: as much along the face as the waves that came, and
        // back out along its normal.
        let sin = self.charge.sine().clamp(-EXCHANGER_MAX_SIN, EXCHANGER_MAX_SIN);
        let cos = (1.0 - sin * sin).sqrt();
        self.charge = Charge::default();
        let (out_x, out_y) = outward(face);
        let (along_x, along_y) = if out_x != 0.0 { (0.0, 1.0) } else { (1.0, 0.0) };
        let aim = (cos * out_x + sin * along_x, cos * out_y + sin * along_y);
        let (w, h) = self.shape.size();
        let (thick, wide) = if out_x != 0.0 { (w, h) } else { (h, w) };
        let aperture = EXCHANGER_APERTURE * wide as f32 / 2.0;
        // The source is a line across the aim: far enough ahead for its end
        // not to meet the face.
        let ahead = thick as f32 / 2.0 + EXCHANGER_MUZZLE + EXCHANGER_CLEAR * aperture * sin.abs();
        let (cx, cy) = self.center();
        let (x, y) = ((cx + out_x * ahead).max(0.0) as usize, (cy + out_y * ahead).max(0.0) as usize);
        let burst = Burst {
            amplitude: BURST_AMPLITUDE * EXCHANGER_GAIN * shot_strength(output),
            cycles: BURST_CYCLES,
            ..Burst::beam(x, y, output, aim, aperture)
        };
        self.busy = burst.duration().div_ceil(WAVE_STEPS_PER_TICK) as u32;
        Some(burst)
    }
}

/// What a skin cell absorbs (see `absorbed`) times the sine of the angle at
/// which the waves arrive on the face it is in front of, from how much the
/// wave rises along that face there: a wave that runs along it at `SPEED` /
/// sine moves by -`slope` · `SPEED` / sine. Exact for a plane wave, its echo
/// off the face included: both run along the face at the same speed.
pub(crate) fn sideways(velocity: f32, slope: f32, wavelength: f32, damping: f32) -> f32 {
    // `absorbed` grows as velocity²: one of the two is replaced.
    let per_square = absorbed(1.0, wavelength, damping);
    -per_square * velocity * SPEED * slope
}

#[cfg(test)]
mod tests {
    use super::super::Absorbed;
    use super::*;
    use crate::tuning::{DAMAGE_PER_ENERGY, EXCHANGER_CHARGE, RECEIVER_MEMORY, VIOLET};

    fn energy(energy: f32) -> Absorbed {
        Absorbed { energy, ..Absorbed::default() }
    }

    #[test]
    fn an_exchanger_that_is_not_there_takes_nothing_in() {
        let mut e = Structure::exchanger((20, 20, 38, 60), 15.0, VIOLET, Side::Right);
        assert!(e.absorbs() && e.absorption(15.0) > 0.0);
        e.fall();
        assert!(!e.absorbs() && e.absorption(15.0) == 0.0);
        e.absorb(energy(10.0 * EXCHANGER_CHARGE / DAMAGE_PER_ENERGY));
        assert!(e.discharge().is_none());
    }

    #[test]
    fn an_exchanger_forgets_faint_waves_and_waits_for_its_burst_to_end() {
        let mut e = Structure::exchanger((20, 20, 38, 60), 15.0, VIOLET, Side::Right);
        let whole = EXCHANGER_CHARGE / DAMAGE_PER_ENERGY;
        // Fed for ever, but a little less than it forgets.
        for _ in 0..5000 {
            e.absorb(energy(whole * (1.0 - RECEIVER_MEMORY) * 0.9));
            assert!(e.discharge().is_none());
        }
        assert!(e.charge() > 0.8);
        // Left alone, it loses its charge.
        for _ in 0..2000 {
            e.absorb(Absorbed::default());
        }
        assert!(e.charge() < 0.01);
        // Fed all it wants, it sends bursts end to end, never two at once.
        let mut sent = Vec::new();
        for t in 0..3000u64 {
            e.absorb(energy(whole));
            sent.extend(e.discharge().map(|burst| (t, burst.duration())));
        }
        assert!(sent.len() > 3);
        for pair in sent.windows(2) {
            let ((from, steps), (to, _)) = (pair[0], pair[1]);
            assert!((to - from) * WAVE_STEPS_PER_TICK >= steps, "{pair:?}");
        }
    }
}
