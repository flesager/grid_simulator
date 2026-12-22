// SPDX-License-Identifier: GPL-3.0-or-later
//! The weapon's rules: the range of wavelengths a unit can fire, how wide
//! the beam is at each, and what a frequency is in hertz. Game rules,
//! shared by the simulation and every display.

use crate::tuning::{LOW_FREQUENCY_STRENGTH, VIOLET};

/// The weapon's range of wavelengths, in cells: 12 to 72 (the grid is 1.5
/// times finer than when the beams were calibrated, 8 to 48 cells, so the
/// same shots span 1.5 times as many cells). The shortest is above
/// `MIN_WAVELENGTH`, the finest the grid resolves.
pub const MIN_SHOT_WAVELENGTH: f32 = 12.0;
pub const MAX_SHOT_WAVELENGTH: f32 = 72.0;
/// The longest wave there is in the game, fired or not (see
/// `tuning::VIOLET`): colors are read from `MIN_SHOT_WAVELENGTH` to this.
pub const LONGEST_WAVELENGTH: f32 = VIOLET;
const _: () = assert!(LONGEST_WAVELENGTH > MAX_SHOT_WAVELENGTH, "a cannon could fire violet");

/// Width of the beam at both ends of the weapon's range, in degrees:
/// `MIN_SHOT_WAVELENGTH` and `MAX_SHOT_WAVELENGTH`. Measured 180 cells away, as
/// the angle where the wave keeps at least half its strength on the axis.
/// About 22° is the narrowest a source of any width gets at that distance.
const NARROWEST_BEAM_DEG: f32 = 22.0;
const WIDEST_BEAM_DEG: f32 = 120.0;
/// Wavelength / source half-width ratio, by wavelength. A source spreads
/// its wave over an angle that grows with this ratio, so the source narrows
/// as the wavelength grows. Tuned by measuring the beam's width so that it
/// follows `beam_angle_deg`.
const BEAM_RATIOS: [(f32, f32); 5] = [(12.0, 0.534), (24.0, 1.347), (36.0, 1.988), (54.0, 3.079), (72.0, 4.376)];

/// The wavelength actually fired when `wavelength` is asked for: within
/// the weapon's range.
pub fn shot_wavelength(wavelength: f32) -> f32 {
    wavelength.clamp(MIN_SHOT_WAVELENGTH, MAX_SHOT_WAVELENGTH)
}

/// Where along the weapon's range a wavelength is: 0 at
/// `MIN_SHOT_WAVELENGTH`, 1 at `MAX_SHOT_WAVELENGTH`.
fn range_position(wavelength: f32) -> f32 {
    (shot_wavelength(wavelength) - MIN_SHOT_WAVELENGTH) / (MAX_SHOT_WAVELENGTH - MIN_SHOT_WAVELENGTH)
}

/// Strength of a shot at this wavelength, relative to the shortest: from 1
/// down to `LOW_FREQUENCY_STRENGTH` at the longest (a gameplay choice: wide
/// shots are weaker).
pub fn shot_strength(wavelength: f32) -> f32 {
    1.0 - (1.0 - LOW_FREQUENCY_STRENGTH) * range_position(wavelength)
}

/// Approximate width of a shot's beam, in degrees (where it keeps at least
/// half its strength, measured): from 22° at the shortest wavelength to
/// 120° at the longest.
pub fn beam_angle_deg(wavelength: f32) -> f32 {
    NARROWEST_BEAM_DEG + (WIDEST_BEAM_DEG - NARROWEST_BEAM_DEG) * range_position(wavelength)
}

/// Half-width of the source line (`Shape::Beam::aperture`) that gives a
/// shot of this wavelength the beam width of `beam_angle_deg`.
pub fn beam_aperture(wavelength: f32) -> f32 {
    let w = shot_wavelength(wavelength);
    let k = BEAM_RATIOS.iter().position(|&(l, _)| l >= w).unwrap_or(BEAM_RATIOS.len() - 1).max(1);
    let ((l0, r0), (l1, r1)) = (BEAM_RATIOS[k - 1], BEAM_RATIOS[k]);
    w / (r0 + (r1 - r0) * (w - l0) / (l1 - l0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::BURST_AMPLITUDE;
    use crate::{Burst, WaveField};

    #[test]
    fn beam_widens_with_wavelength() {
        assert_eq!(beam_angle_deg(MIN_SHOT_WAVELENGTH), 22.0);
        assert_eq!(beam_angle_deg(MAX_SHOT_WAVELENGTH), 120.0);
        assert!(beam_angle_deg(24.0) < beam_angle_deg(54.0));
        assert!(beam_aperture(12.0) > beam_aperture(72.0), "high frequencies need a wider source");
    }

    #[test]
    fn low_frequencies_are_weaker() {
        use crate::tuning::LOW_FREQUENCY_STRENGTH;
        assert_eq!(shot_strength(MIN_SHOT_WAVELENGTH), 1.0);
        assert_eq!(shot_strength(MAX_SHOT_WAVELENGTH), LOW_FREQUENCY_STRENGTH);
        assert!(shot_strength(24.0) > shot_strength(54.0));
    }

    #[test]
    fn shots_stay_within_the_weapons_range() {
        assert_eq!(shot_wavelength(1.0), MIN_SHOT_WAVELENGTH);
        assert_eq!(shot_wavelength(1000.0), MAX_SHOT_WAVELENGTH);
    }

    #[test]
    fn measured_beam_matches_the_announced_width_and_strength() {
        // Fire on open ground and find where the peak falls below half the
        // axis value, on a circle 180 cells away, in 2.5° steps.
        let mut axes = Vec::new();
        for wavelength in [12.0, 24.0, 36.0, 54.0, 72.0] {
            let n = 560;
            let mut f = WaveField::new(n, n);
            let burst = Burst {
                amplitude: BURST_AMPLITUDE,
                ..Burst::beam(60, 280, wavelength, (1.0, 0.0), beam_aperture(wavelength))
            };
            f.fire(burst);
            let directions: Vec<f32> = (-36..=36).map(|k| (k as f32 * 2.5).to_radians()).collect();
            let probes: Vec<usize> = directions
                .iter()
                .map(|t| (280.5 + 180.0 * t.sin()) as usize * n + (60.5 + 180.0 * t.cos()) as usize)
                .collect();
            let mut peak = vec![0.0f32; probes.len()];
            for _ in 0..(360 + burst.duration() + 90) {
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
        // The same strength on the axis whatever the wavelength, and the
        // strength the game is tuned for: about 0.28 at 180 cells.
        let (lo, hi) = axes.iter().fold((f32::MAX, 0.0f32), |(lo, hi), &a| (lo.min(a), hi.max(a)));
        assert!(hi / lo < 1.2, "axis strengths {axes:?}");
        assert!(lo > 0.25 && hi < 0.33, "axis strengths {axes:?}");
    }
}
