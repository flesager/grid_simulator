// SPDX-License-Identifier: GPL-3.0-or-later
//! Colors, shared by the game window and the `snapshot` tool so both show
//! exactly the same picture.
//!
//! In the game, waves are colored by frequency: the hue says which
//! wavelength passes there, the brightness how strong the wave is (crests
//! bright, troughs dimmer, so the wave's shape stays visible). The hues run
//! from blue (short waves, high frequency) through gray to red-orange (long
//! waves, low frequency), the way light goes from blue to red as its
//! frequency falls. They all have the same lightness, so brightness only
//! ever means strength, and the blue-to-orange axis is the one that stays
//! readable with every common kind of color blindness: hues 8 cells of
//! wavelength apart remain clearly distinct for protanopes, deuteranopes and
//! tritanopes alike (checked by the tests below).

use sim::MIN_WAVELENGTH;
use sim::weapon::MAX_SHOT_WAVELENGTH;

/// Hues every 4 cells of wavelength, from `MIN_WAVELENGTH` to
/// `MAX_SHOT_WAVELENGTH`: a path in CIELAB at constant lightness L* = 62,
/// from blue (hue angle 280°) through neutral to red-orange (40°), the
/// angles chosen to keep the palette distinct for color-blind viewers.
const HUES: [[f32; 3]; 11] = [
    [81.0, 150.0, 250.0],
    [106.0, 149.0, 230.0],
    [123.0, 149.0, 209.0],
    [134.0, 149.0, 189.0],
    [143.0, 150.0, 170.0],
    [150.0, 150.0, 150.0],
    [175.0, 143.0, 134.0],
    [197.0, 134.0, 118.0],
    [217.0, 125.0, 102.0],
    [235.0, 114.0, 86.0],
    [251.0, 102.0, 70.0],
];
const ZERO: [f32; 3] = [10.0, 10.0, 16.0];
/// Wave value shown at full brightness.
const FULL_BRIGHTNESS: f32 = 0.5;
/// Troughs are drawn at this fraction of a crest's brightness.
const TROUGH: f32 = 0.45;
/// Walls: much lighter than any wave, so the gray middle of the palette is
/// never mistaken for one.
pub const WALL: [u8; 4] = [228, 228, 234, 255];

/// Hue of a wavelength (cells), clamped to the weapon's range.
fn hue(wavelength: f32) -> [f32; 3] {
    let span = MAX_SHOT_WAVELENGTH - MIN_WAVELENGTH;
    let t = ((wavelength - MIN_WAVELENGTH) / span).clamp(0.0, 1.0) * (HUES.len() - 1) as f32;
    let k = (t as usize).min(HUES.len() - 2);
    let f = t - k as f32;
    [0, 1, 2].map(|j| HUES[k][j] + (HUES[k + 1][j] - HUES[k][j]) * f)
}

/// Color of the shots at a wavelength: for the aim lines and the HUD.
pub fn shot_color(wavelength: f32) -> [u8; 4] {
    let [r, g, b] = hue(wavelength).map(|c| c.round() as u8);
    [r, g, b, 255]
}

/// Brightness of a wave value, 0 to 1. The square root lifts faint waves
/// so they stay visible as they spread out.
fn brightness(v: f32) -> f32 {
    let s = (v.abs() / FULL_BRIGHTNESS).min(1.0).sqrt();
    if v < 0.0 { s * TROUGH } else { s }
}

/// Color of a game cell: wave value `v` with its local wavelength (`None`
/// where there is no wave), or a wall.
pub fn cell_color(v: f32, wavelength: Option<f32>, wall: bool) -> [u8; 4] {
    if wall {
        return WALL;
    }
    let target = wavelength.map_or(HUES[HUES.len() / 2], hue);
    let s = brightness(v);
    let mix = |k: usize| (ZERO[k] + (target[k] - ZERO[k]) * s) as u8;
    [mix(0), mix(1), mix(2), 255]
}

/// Playground colors: blue for negative, dark for zero, orange for positive
/// (the playground does not track frequencies).
pub fn signed_color(v: f32, wall: bool) -> [u8; 4] {
    const POSITIVE: [f32; 3] = [255.0, 150.0, 40.0];
    const NEGATIVE: [f32; 3] = [40.0, 140.0, 255.0];
    if wall {
        return WALL;
    }
    let target = if v >= 0.0 { POSITIVE } else { NEGATIVE };
    let s = v.abs().min(1.0).sqrt();
    let mix = |k: usize| (ZERO[k] + (target[k] - ZERO[k]) * s) as u8;
    [mix(0), mix(1), mix(2), 255]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_linear(c: f32) -> f32 {
        let c = c / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    }

    fn from_linear(c: f32) -> f32 {
        let c = c.clamp(0.0, 1.0);
        255.0 * if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
    }

    /// CIE L*a*b* of an sRGB color.
    fn lab(rgb: [f32; 3]) -> [f32; 3] {
        let [r, g, b] = rgb.map(to_linear);
        let (x, y, z) = (
            0.4124 * r + 0.3576 * g + 0.1805 * b,
            0.2126 * r + 0.7152 * g + 0.0722 * b,
            0.0193 * r + 0.1192 * g + 0.9505 * b,
        );
        let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        let (fx, fy, fz) = (f(x / 0.9505), f(y), f(z / 1.089));
        [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
    }

    /// An sRGB color as seen with a color-vision matrix (Machado, Oliveira
    /// & Fernandes 2009, full severity), applied in linear RGB.
    fn seen_with(rgb: [f32; 3], vision: [[f32; 3]; 3]) -> [f32; 3] {
        let l = rgb.map(to_linear);
        [0, 1, 2].map(|i| from_linear((0..3).map(|j| vision[i][j] * l[j]).sum()))
    }

    fn delta_e(a: [f32; 3], b: [f32; 3]) -> f32 {
        let (a, b) = (lab(a), lab(b));
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
    }

    const VISIONS: [(&str, [[f32; 3]; 3]); 4] = [
        ("normal", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        (
            "protanopia",
            [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        ),
        (
            "deuteranopia",
            [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        ),
        (
            "tritanopia",
            [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
        ),
    ];

    #[test]
    fn wavelengths_8_cells_apart_look_different_to_everyone() {
        // ΔE 10 and more: an obvious difference at a glance.
        for (name, vision) in VISIONS {
            for w in 8..=40 {
                let (a, b) = (hue(w as f32), hue(w as f32 + 8.0));
                let delta = delta_e(seen_with(a, vision), seen_with(b, vision));
                assert!(delta > 10.0, "{name}: λ {w} and λ {} look alike (ΔE {delta})", w + 8);
            }
        }
    }

    #[test]
    fn wavelength_presets_look_different_to_everyone() {
        let presets = [10.0, 16.0, 24.0, 36.0, MAX_SHOT_WAVELENGTH];
        for (name, vision) in VISIONS {
            for (i, &a) in presets.iter().enumerate() {
                for &b in &presets[i + 1..] {
                    let delta = delta_e(seen_with(hue(a), vision), seen_with(hue(b), vision));
                    assert!(delta > 10.0, "{name}: presets λ {a} and λ {b} look alike (ΔE {delta})");
                }
            }
        }
    }

    #[test]
    fn hues_share_one_lightness() {
        // So that brightness only ever means wave strength.
        for w in 8..=48 {
            let l = lab(hue(w as f32))[0];
            assert!((l - 62.0).abs() < 3.0, "λ {w}: L* {l}");
        }
    }

    #[test]
    fn walls_stand_out_from_every_wave() {
        let wall = WALL.map(|c| c as f32);
        for w in 8..=48 {
            let delta = delta_e(wall[..3].try_into().unwrap(), hue(w as f32));
            assert!(delta > 25.0, "λ {w} wave looks like a wall (ΔE {delta})");
        }
    }

    #[test]
    fn hue_runs_from_blue_to_red_orange() {
        assert_eq!(shot_color(MIN_WAVELENGTH), [81, 150, 250, 255]);
        assert_eq!(shot_color(MAX_SHOT_WAVELENGTH), [251, 102, 70, 255]);
        assert_eq!(shot_color(1.0), shot_color(MIN_WAVELENGTH));
    }

    #[test]
    fn cells_take_the_hue_of_their_wavelength() {
        let blue = |c: [u8; 4]| c[2] as i32 - c[0] as i32;
        let (short, long) = (cell_color(0.3, Some(8.0), false), cell_color(0.3, Some(48.0), false));
        assert!(blue(short) > 50 && blue(long) < -50, "short {short:?}, long {long:?}");
        assert_eq!(cell_color(0.3, Some(30.0), true), WALL);
    }

    #[test]
    fn troughs_are_dimmer_than_crests() {
        let sum = |c: [u8; 4]| c[..3].iter().map(|&x| x as u32).sum::<u32>();
        let (crest, trough) = (cell_color(0.3, Some(16.0), false), cell_color(-0.3, Some(16.0), false));
        assert!(sum(crest) > sum(trough) && sum(trough) > sum(cell_color(0.0, Some(16.0), false)));
    }
}
