// SPDX-License-Identifier: GPL-3.0-or-later
//! What drives the wave field: steady emitters (the playground) and short
//! bursts, from a point or as an aimed beam (the game's shots).

use std::f64::consts::TAU;

use crate::wave::{MIN_PERIOD, MIN_WAVELENGTH, SPEED};

/// A point source oscillating sinusoidally. Each emitter has its own
/// frequency, phase and amplitude. Emitters with the same period are
/// coherent: they interfere in a stable pattern set by their phases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    /// Source cell.
    pub x: usize,
    pub y: usize,
    /// Oscillation period in ticks (clamped to `MIN_PERIOD` when simulated).
    pub period: f32,
    /// Phase offset in radians.
    pub phase: f32,
    pub amplitude: f32,
}

impl Emitter {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y, period: 20.0, phase: 0.0, amplitude: 1.0 }
    }

    /// Wavelength in cells.
    pub fn wavelength(&self) -> f32 {
        self.period.max(MIN_PERIOD) * SPEED
    }

    pub fn set_wavelength(&mut self, cells: f32) {
        self.period = cells.max(MIN_WAVELENGTH) / SPEED;
    }

    /// Source value at a given tick.
    pub fn signal(&self, tick: u64) -> f32 {
        let period = self.period.max(MIN_PERIOD) as f64;
        // fract() keeps precision for large tick counts.
        let angle = (tick as f64 / period).fract() * TAU + self.phase as f64;
        self.amplitude * angle.sin() as f32
    }
}

/// A short wave packet: a few oscillations under a smooth (Hann) envelope,
/// so it starts and stops without a jolt and its energy stays concentrated
/// around one frequency.
///
/// As a `Shape::Point`, it is a point source radiating all around. As a
/// `Shape::Beam`, the source is a line `2 · aperture` cells wide across the aim,
/// doubled by a second line one cell behind that cancels the backward wave.
/// A source of a given width spreads its wave over an angle proportional to
/// the wavelength (diffraction): long waves fan out, short ones go nearly
/// straight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// Column of the source cell.
    pub x: usize,
    /// Row of the source cell.
    pub y: usize,
    /// Oscillation period in ticks (clamped to `MIN_PERIOD` when simulated).
    pub period: f32,
    /// Peak value of the source signal.
    pub amplitude: f32,
    /// Number of oscillations in the packet. More cycles: a longer packet
    /// with a purer frequency.
    pub cycles: f32,
    /// Point or beam.
    pub shape: Shape,
}

/// Where a burst's wave comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// One cell, radiating all around. A hard source: it sets its cell.
    Point,
    /// A beam toward `aim` (any length; one that is zero or not finite
    /// emits nothing) from a source line whose half-width is `aperture`
    /// cells (1/e of its Gaussian taper; at least `MIN_APERTURE`). A soft
    /// source: it adds to the field. Wider source: narrower beam.
    Beam {
        /// Direction of the beam.
        aim: (f32, f32),
        /// Half-width of the source line, in cells.
        aperture: f32,
    },
}

impl Burst {
    /// A point burst of amplitude 1 and 3 cycles at cell (x, y);
    /// `wavelength` in cells, at least `MIN_WAVELENGTH`.
    pub fn point(x: usize, y: usize, wavelength: f32) -> Self {
        Self { x, y, period: wavelength.max(MIN_WAVELENGTH) / SPEED, amplitude: 1.0, cycles: 3.0, shape: Shape::Point }
    }

    /// A beam burst of amplitude 1 and 3 cycles from cell (x, y) toward
    /// `aim`, with a source line of half-width `aperture` (see `Shape`).
    pub fn beam(x: usize, y: usize, wavelength: f32, aim: (f32, f32), aperture: f32) -> Self {
        let aperture = aperture.max(MIN_APERTURE);
        Self { shape: Shape::Beam { aim, aperture }, ..Self::point(x, y, wavelength) }
    }

    /// Wavelength in cells.
    pub fn wavelength(&self) -> f32 {
        self.period.max(MIN_PERIOD) * SPEED
    }

    /// Length of the packet in ticks.
    pub fn duration(&self) -> u64 {
        (self.period.max(MIN_PERIOD) * self.cycles.max(0.0)).ceil() as u64
    }

    /// Source value `age` ticks after firing; zero outside the packet.
    pub fn signal(&self, age: u64) -> f32 {
        let duration = self.duration();
        if age >= duration {
            return 0.0;
        }
        let period = self.period.max(MIN_PERIOD) as f64;
        let carrier = (age as f64 / period * TAU).sin();
        let envelope = 0.5 * (1.0 - (age as f64 / duration as f64 * TAU).cos());
        self.amplitude * (carrier * envelope) as f32
    }

    /// How long the burst drives the field, in ticks: a beam's back line
    /// lags behind by `BEAM_LAG`.
    pub(crate) fn lifetime(&self) -> u64 {
        self.duration() + if matches!(self.shape, Shape::Beam { .. }) { BEAM_LAG } else { 0 }
    }

    /// Adds one tick of a beam's source to the field: a soft source (added
    /// to the field, so waves cross it freely) on two lines across the aim.
    /// The back line plays the front line's signal inverted and `BEAM_LAG`
    /// ticks late: behind the burst the two cancel, ahead they add up.
    ///
    /// Each half of the lines grows from the center and stops at the first
    /// wall, so a beam never starts on the far side of a wall.
    pub(crate) fn drive_beam(&self, u: &mut [f32], wall: &[bool], width: usize, age: u64) {
        let Shape::Beam { aim: (ax, ay), aperture } = self.shape else { return };
        let len = ax.hypot(ay);
        if !(len > 1e-6 && len.is_finite()) {
            return;
        }
        let (dx, dy) = (ax / len, ay / len);
        let (nx, ny) = (-dy, dx); // across the aim
        let front = self.signal(age);
        let back = if age >= BEAM_LAG { -self.signal(age - BEAM_LAG) } else { 0.0 };
        if front == 0.0 && back == 0.0 {
            return;
        }
        let aperture = aperture.max(MIN_APERTURE);
        let gain = self.beam_gain(aperture);
        let height = u.len() / width;
        let (cx, cy) = (self.x as f32 + 0.5, self.y as f32 + 0.5);
        let blocked = |x: f32, y: f32| {
            let (x, y) = (x.floor(), y.floor());
            x < 1.0 || y < 1.0 || x >= (width - 1) as f32 || y >= (height - 1) as f32 || {
                wall[y as usize * width + x as usize]
            }
        };
        // A source whose center is in a wall emits nothing, on either side.
        if blocked(cx, cy) || blocked(cx - BEAM_SPACING * dx, cy - BEAM_SPACING * dy) {
            return;
        }
        let reach = (BEAM_TAPER_REACH * aperture).ceil() as i32 * 2; // half-cell steps
        for side in [1.0f32, -1.0] {
            // The center point belongs to the first side only.
            let first = if side > 0.0 { 0 } else { 1 };
            for k in first..=reach {
                let t = side * k as f32 * 0.5;
                let (px, py) = (cx + t * nx, cy + t * ny);
                let (bx, by) = (px - BEAM_SPACING * dx, py - BEAM_SPACING * dy);
                if blocked(px, py) || blocked(bx, by) {
                    break;
                }
                let taper = (-(t / aperture).powi(2)).exp() * 0.5 * gain;
                splat(u, wall, width, height, px, py, taper * front);
                splat(u, wall, width, height, bx, by, taper * back);
            }
        }
    }

    /// Scales a beam so that its strength on the axis matches `amplitude`
    /// whatever the wavelength: the two lines reinforce each other less for
    /// long waves, and a soft source drives long waves harder.
    fn beam_gain(&self, aperture: f32) -> f32 {
        let wavelength = self.wavelength();
        let pair = 2.0 * (std::f32::consts::PI * BEAM_SPACING * 2.0 / wavelength).sin();
        // No `amplitude` here: `signal` already carries it, and the field
        // must stay linear in it (see `Spectrum`).
        BEAM_DRIVE / (pair * aperture) * (MIN_WAVELENGTH / wavelength).powf(BEAM_LONG_WAVE_EXP)
    }
}

/// Distance between a beam's two source lines, in cells, and the delay
/// that matches it (the time the wave takes to cross it).
const BEAM_SPACING: f32 = 1.0;
const BEAM_LAG: u64 = (BEAM_SPACING / SPEED) as u64;
/// The source line stops where its Gaussian taper is negligible.
const BEAM_TAPER_REACH: f32 = 2.5;
/// Narrowest source line, in cells: narrower adds nothing (the beam is
/// already as wide as the cardioid of the two lines) and 0 would divide by 0.
const MIN_APERTURE: f32 = 1.0;
/// Overall strength of beams: on the axis, 120 cells away, a beam peaks at
/// about `amplitude` / 5 (measured).
const BEAM_DRIVE: f32 = 1.5;
/// Evens out the beam's strength across wavelengths (measured: within ±6%
/// on the axis from λ = 8 to 48).
const BEAM_LONG_WAVE_EXP: f32 = 0.57;

/// Adds `value` at a continuous position, shared between the 4 nearest
/// cells (bilinear), so a line at any angle is smooth.
fn splat(u: &mut [f32], wall: &[bool], width: usize, height: usize, x: f32, y: f32, value: f32) {
    let (x, y) = (x - 0.5, y - 0.5); // cell centers at integer coordinates
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    for (ox, oy, weight) in
        [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)]
    {
        let (cx, cy) = (x0 as i64 + ox, y0 as i64 + oy);
        // Border cells belong to the boundary condition: leave them alone.
        if cx >= 1 && cy >= 1 && (cx as usize) < width - 1 && (cy as usize) < height - 1 {
            let i = cy as usize * width + cx as usize;
            if !wall[i] {
                u[i] += weight * value;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WaveField;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn wavelength_is_clamped_to_grid_resolution() {
        let mut e = Emitter::new(0, 0);
        e.set_wavelength(1.0);
        assert_eq!(e.wavelength(), MIN_WAVELENGTH);
        e.set_wavelength(30.0);
        assert_eq!(e.period, 30.0 / SPEED);
    }

    #[test]
    fn emitters_drive_their_cell_independently() {
        let mut f = WaveField::new(60, 40);
        let a = Emitter { period: 20.0, ..Emitter::new(10, 10) };
        let b = Emitter { period: 32.0, phase: FRAC_PI_2, amplitude: 0.5, ..Emitter::new(40, 30) };
        f.add_emitter(a);
        f.add_emitter(b);
        for _ in 0..37 {
            f.step();
        }
        assert_eq!(f.values()[10 * 60 + 10], a.signal(37));
        assert_eq!(f.values()[30 * 60 + 40], b.signal(37));
        assert_ne!(a.signal(37), b.signal(37));
    }

    #[test]
    fn burst_starts_and_ends_smoothly() {
        let b = Burst::point(0, 0, 16.0);
        assert_eq!(b.duration(), 96); // 3 cycles of 32 ticks
        assert_eq!(b.signal(0), 0.0);
        assert!(b.signal(1).abs() < 0.01);
        assert!(b.signal(95).abs() < 0.01);
        assert_eq!(b.signal(96), 0.0);
        let peak = (0..96).map(|t| b.signal(t).abs()).fold(0.0, f32::max);
        assert!(peak > 0.8, "peak {peak}");
    }

    #[test]
    fn burst_radiates_then_expires() {
        let mut f = WaveField::new(120, 120);
        let b = Burst::point(60, 60, 16.0);
        f.fire(b);
        for _ in 0..b.duration() {
            assert_eq!(f.bursts().count(), 1);
            f.step();
        }
        assert_eq!(f.bursts().count(), 0);
        // The packet left its source: there is a wave 20 cells away.
        for _ in 0..30 {
            f.step();
        }
        let ring = (0..120).map(|x| f.values()[60 * 120 + x].abs()).fold(0.0, f32::max);
        assert!(ring > 0.05, "ring {ring}");
    }

    /// Peak |u| on a circle of radius 80 around a beam fired at the center
    /// of an open field, every 5°, starting on the aim and going clockwise
    /// on screen.
    fn beam_pattern(wavelength: f32, aim_deg: f32, aperture: f32) -> Vec<f32> {
        let n = 360;
        let mut f = WaveField::new(n, n);
        let aim = aim_deg.to_radians();
        let aim_vec = (aim.cos(), aim.sin());
        f.fire(Burst::beam(180, 180, wavelength, aim_vec, aperture));
        let probes: Vec<usize> = (0..72)
            .map(|k| {
                let t = aim + (k as f32 * 5.0).to_radians();
                (180.5 + 80.0 * t.sin()) as usize * n + (180.5 + 80.0 * t.cos()) as usize
            })
            .collect();
        let mut peak = vec![0.0f32; 72];
        let ticks = 160 + f.bursts().next().unwrap().lifetime() + 60;
        for _ in 0..ticks {
            f.step();
            for (k, &i) in probes.iter().enumerate() {
                peak[k] = peak[k].max(f.values()[i].abs());
            }
        }
        peak
    }

    /// Number of 5° directions where the beam is at least half power.
    fn beam_width(pattern: &[f32]) -> usize {
        pattern.iter().filter(|&&p| p >= pattern[0] / 2f32.sqrt()).count()
    }

    #[test]
    fn beam_goes_forward_and_spreads_with_wavelength() {
        let short = beam_pattern(8.0, 0.0, 6.0);
        let long = beam_pattern(32.0, 0.0, 6.0);
        for (name, p) in [("short", &short), ("long", &long)] {
            assert!(p[0] > 0.05, "{name}: axis {}", p[0]);
            assert!(p[36] < 0.05 * p[0], "{name}: backward {} vs axis {}", p[36], p[0]);
        }
        assert!(beam_width(&long) >= 2 * beam_width(&short), "{} vs {}", beam_width(&long), beam_width(&short));
    }

    #[test]
    fn beam_never_starts_behind_a_wall() {
        // A full wall 3 cells to the right of the source, beam aimed up: the
        // source line would cross the wall. Nothing may appear beyond it.
        let n = 200;
        let mut f = WaveField::new(n, n);
        for y in 0..n {
            f.set_wall(103, y, true);
        }
        f.fire(Burst::beam(100, 150, 8.0, (0.0, -1.0), 15.0));
        let mut left = 0.0f32;
        for _ in 0..200 {
            f.step();
            for y in 0..n {
                assert_eq!(f.values()[y * n + 120], 0.0, "wave beyond the wall at y {y}");
                left = left.max(f.values()[y * n + 90].abs());
            }
        }
        assert!(left > 0.05, "the beam should still fire on the open side: {left}");
    }

    #[test]
    fn beam_whose_center_is_blocked_emits_nothing() {
        // Aimed diagonally from (50, 50), the source's back point falls in
        // cell (49, 51). With only that cell walled, the first points of one
        // half of the lines are free: without the check on the center, that
        // half alone would fire, a lopsided shot.
        let mut f = WaveField::new(100, 100);
        f.set_wall(49, 51, true);
        f.fire(Burst::beam(50, 50, 8.0, (1.0, -1.0), 10.0));
        for _ in 0..20 {
            f.step();
        }
        assert!(f.values().iter().all(|&v| v == 0.0));
    }

    #[test]
    fn beam_line_stops_where_its_back_line_meets_a_wall() {
        // Aim up from (50, 50): the back line runs along row 51. A wall on
        // that row from x = 56 on stops the right half of both lines there.
        let mut f = WaveField::new(100, 100);
        for x in 56..100 {
            f.set_wall(x, 51, true);
        }
        f.fire(Burst::beam(50, 50, 8.0, (0.0, -1.0), 10.0));
        for _ in 0..3 {
            f.step(); // too soon for the wave to spread 10 cells
        }
        assert_eq!(f.values()[50 * 100 + 66], 0.0, "front line emitted past the wall's start");
        assert_ne!(f.values()[50 * 100 + 44], 0.0, "left half should emit");
    }

    #[test]
    fn beam_is_linear_in_its_amplitude() {
        // Twice the amplitude, twice the wave, everywhere: the field must be
        // linear in its sources (`Spectrum` relies on it).
        let shot = |amplitude: f32| {
            let mut f = WaveField::new(120, 120);
            f.fire(Burst { amplitude, ..Burst::beam(60, 60, 16.0, (1.0, 0.4), 8.0) });
            for _ in 0..80 {
                f.step();
            }
            f.values().to_vec()
        };
        let (one, two) = (shot(1.0), shot(2.0));
        for (a, b) in one.iter().zip(&two) {
            assert!((b - 2.0 * a).abs() <= 1e-6 * (1.0 + b.abs()), "{a} doubled is not {b}");
        }
    }

    #[test]
    fn zero_aperture_beam_stays_finite() {
        let mut f = WaveField::new(100, 100);
        f.fire(Burst::beam(50, 50, 16.0, (1.0, 0.0), 0.0));
        for _ in 0..100 {
            f.step();
        }
        assert!(f.values().iter().all(|v| v.is_finite()));
    }

    #[test]
    fn beam_can_aim_anywhere() {
        let straight = beam_pattern(16.0, 0.0, 8.0);
        let oblique = beam_pattern(16.0, 37.0, 8.0);
        assert!((oblique[0] / straight[0] - 1.0).abs() < 0.1, "{} vs {}", oblique[0], straight[0]);
        assert!(oblique[36] < 0.05 * oblique[0]);
    }
}
