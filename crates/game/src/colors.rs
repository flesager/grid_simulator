// SPDX-License-Identifier: GPL-3.0-or-later
//! Colors, shared by the game window and the `snapshot` tool so both show
//! exactly the same picture.
//!
//! Waves are colored by frequency: the hue says which wavelength passes
//! there. How a wave is drawn with it is in `waves`; where the graphics card
//! cannot, each cell takes its hue, as bright as the wave is high there
//! (`WavePainter::color`). By default the palette is
//! classic: blue, green and red at the three shot levels (high, middle and
//! low frequency, as in light), blended in between where waves overlap.
//!
//! A color-blind palette is kept for an option to come: it runs from blue
//! through gray to red-orange at a constant lightness, and stays readable
//! for protanopes, deuteranopes and tritanopes alike (checked by the tests
//! below).

use crate::lang::text;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

use sim::arena::Arena;
use sim::structure::Structure;
use sim::tuning::{SHOT_LEVELS, VIOLET, YELLOW};
use sim::weapon::{MAX_SHOT_WAVELENGTH, MIN_SHOT_WAVELENGTH};

/// Which colors waves and structures use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Palette {
    /// Blue, green, red at the three shot levels.
    Classic,
    /// Blue to red-orange through gray, readable with color blindness.
    ColorBlind,
}

/// Whether the color-blind palette is in use (a setting): classic colors
/// otherwise.
static COLOR_BLIND_ON: AtomicBool = AtomicBool::new(false);

/// The palette in use.
pub fn palette() -> Palette {
    if COLOR_BLIND_ON.load(Ordering::Relaxed) { Palette::ColorBlind } else { Palette::Classic }
}

/// The names of the three levels' colors in the palette in use, from high
/// to low frequency.
pub fn level_names() -> [&'static str; 3] {
    match palette() {
        Palette::Classic => [text("color.blue"), text("color.green"), text("color.red")],
        Palette::ColorBlind => [text("color.blue"), text("color.gray"), text("color.orange")],
    }
}

/// The name of a color of the game: one of the three levels, or violet.
pub fn color_name(wavelength: f32) -> Option<&'static str> {
    if wavelength == VIOLET {
        return Some(match palette() {
            Palette::Classic => text("color.violet"),
            Palette::ColorBlind => text("color.yellow"),
        });
    }
    SHOT_LEVELS.iter().position(|&l| l == wavelength).map(|k| level_names()[k])
}

/// Uses this palette from now on.
pub fn set_palette(palette: Palette) {
    COLOR_BLIND_ON.store(palette == Palette::ColorBlind, Ordering::Relaxed);
}

/// Classic colors of the three shot levels, from high to low frequency.
const CLASSIC: [[f32; 3]; 3] = [
    [40.0, 110.0, 255.0], // blue
    [40.0, 200.0, 70.0],  // green
    [235.0, 50.0, 40.0],  // red
];

/// Yellow, between green and red: what only a conch throws (see `tuning::YELLOW`).
const CLASSIC_YELLOW: [f32; 3] = [255.0, 205.0, 40.0];
/// Violet, past red: the color only exchangers send out (see
/// `tuning::VIOLET`).
const CLASSIC_VIOLET: [f32; 3] = [205.0, 80.0, 225.0];
/// The same at its brightest: nearer to blue, so that it does not turn pink.
const VIVID_VIOLET: [f32; 3] = [196.0, 64.0, 250.0];
/// The same with the color-blind palette: yellow, much lighter than the
/// other colors, no hue being left that every viewer tells from them.
const COLOR_BLIND_VIOLET: [f32; 3] = [250.0, 225.0, 70.0];

/// Color-blind palette: hues every 6 cells of wavelength, from
/// `MIN_SHOT_WAVELENGTH` to `MAX_SHOT_WAVELENGTH`, a path in CIELAB at constant
/// lightness L* = 62, from blue (hue angle 280°) through neutral to
/// red-orange (40°), the angles chosen to keep it distinct for color-blind
/// viewers.
const COLOR_BLIND: [[f32; 3]; 11] = [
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
/// The ground, where no wave passes.
pub(crate) const ZERO: [f32; 3] = [10.0, 10.0, 16.0];
/// Wave value shown at full brightness.
const FULL_BRIGHTNESS: f32 = 0.5;
/// Troughs are drawn at this fraction of a crest's brightness.
const TROUGH: f32 = 0.45;
/// Scenery: lighter than the color of any wave. Only their fronts, white, are lighter: thin lines that move,
/// where scenery has an outline.
pub const SCENERY: [u8; 4] = [228, 228, 234, 255];
/// The rock around the adventure's path, before `decor` paints it: it fills most of
/// the screen, so nearly as dark as the ground. Its edge is what tells it apart.
pub const BEDROCK: [u8; 4] = [30, 31, 43, 255];
/// The edge of the rock with the color-blind palette, whose waves take on every darker
/// shade a color-blind viewer can tell: lighter than all of them but their fronts, white.
pub const EDGE_COLOR_BLIND: [f32; 3] = [192.0, 192.0, 202.0];
/// Mirrors: scenery too, a pale cyan to tell them apart.
pub const MIRROR: [u8; 4] = [150, 215, 235, 255];

/// Hue of a wavelength (cells) in the palette in use.
fn hue(wavelength: f32) -> [f32; 3] {
    match palette() {
        Palette::Classic => classic_hue(wavelength),
        Palette::ColorBlind => color_blind_hue(wavelength),
    }
}

/// Blue, green or red at the three levels, yellow before red; in between (overlapping waves
/// of different levels), a blend of the two neighbors.
fn classic_hue(wavelength: f32) -> [f32; 3] {
    if wavelength > MAX_SHOT_WAVELENGTH {
        return toward_violet(wavelength, MAX_SHOT_WAVELENGTH, CLASSIC[2], CLASSIC_VIOLET);
    }
    let known = [
        (SHOT_LEVELS[0], CLASSIC[0]),
        (SHOT_LEVELS[1], CLASSIC[1]),
        (YELLOW, CLASSIC_YELLOW),
        (SHOT_LEVELS[2], CLASSIC[2]),
    ];
    let w = wavelength.clamp(known[0].0, known[3].0);
    let k = known[1..3].iter().filter(|(at, _)| w > *at).count();
    let ((from, a), (to, b)) = (known[k], known[k + 1]);
    [0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * (w - from) / (to - from))
}

/// Past the longest wave a cannon fires, `from` (its hue `hue`): a blend
/// with violet.
fn toward_violet(wavelength: f32, from: f32, hue: [f32; 3], violet: [f32; 3]) -> [f32; 3] {
    let f = ((wavelength - from) / (VIOLET - from)).clamp(0.0, 1.0);
    [0, 1, 2].map(|j| hue[j] + (violet[j] - hue[j]) * f)
}

/// The color-blind palette over the weapon's range, then toward violet's.
fn color_blind_hue(wavelength: f32) -> [f32; 3] {
    if wavelength > MAX_SHOT_WAVELENGTH {
        return toward_violet(wavelength, MAX_SHOT_WAVELENGTH, COLOR_BLIND[COLOR_BLIND.len() - 1], COLOR_BLIND_VIOLET);
    }
    let span = MAX_SHOT_WAVELENGTH - MIN_SHOT_WAVELENGTH;
    let t = ((wavelength - MIN_SHOT_WAVELENGTH) / span).clamp(0.0, 1.0) * (COLOR_BLIND.len() - 1) as f32;
    let k = (t as usize).min(COLOR_BLIND.len() - 2);
    let f = t - k as f32;
    [0, 1, 2].map(|j| COLOR_BLIND[k][j] + (COLOR_BLIND[k + 1][j] - COLOR_BLIND[k][j]) * f)
}

/// Color of the shots at a wavelength: for the HUD, structures and arrows.
pub fn shot_color(wavelength: f32) -> [u8; 4] {
    let [r, g, b] = hue(wavelength).map(|c| c.round() as u8);
    [r, g, b, 255]
}

/// Fill color of a structure: walls' color for scenery; for a breakable
/// one, the color of the wavelength it absorbs best (the shots that hurt
/// it); for an exchanger, the color it sends out; for
/// a trigger, the one that sets it off. Damage shows on its strength bar, not in its color, so the color
/// stays readable.
pub fn structure_color(s: &Structure) -> [u8; 4] {
    let color = s.color().or(s.exchange().map(|e| e.output)).or(s.as_trigger().map(|t| t.color));
    match color {
        Some(color) => shot_color(color),
        None if s.is_mirror() => MIRROR,
        None if s.is_bedrock() => BEDROCK,
        None => SCENERY,
    }
}

/// Brightness of a wave value, 0 to 1. The square root lifts faint waves
/// so they stay visible as they spread out.
fn brightness(v: f32) -> f32 {
    let s = (v.abs() / FULL_BRIGHTNESS).min(1.0).sqrt();
    if v < 0.0 { s * TROUGH } else { s }
}

/// How many hues a cell of wavelength has in the table of the palette in use.
const HUES_A_CELL: f32 = 8.0;

/// The hue of each wavelength, with a palette: looked up for each cell of each frame.
type Hues = Vec<[f32; 3]>;

fn hues_of(hue: fn(f32) -> [f32; 3]) -> Hues {
    (0..=(VIOLET * HUES_A_CELL) as usize).map(|k| hue(k as f32 / HUES_A_CELL)).collect()
}

/// A hue as bright and as pure as it can be: the brightest channel full and most of what is
/// common to all three gone, so that red stays red next to white.
fn vivid(hue: [f32; 3]) -> [f32; 3] {
    let (low, top) = (hue.into_iter().fold(255.0, f32::min), hue.into_iter().fold(1.0, f32::max));
    let common = 0.75 * low;
    hue.map(|c| ((c - common) * 255.0 / (top - common).max(60.0)).clamp(0.0, 255.0))
}

/// The classic hues at their brightest. Between red and violet, where both meet round an exchanger, it goes
/// through a dark plum: bright, that would be pink.
fn classic_vivid(wavelength: f32) -> [f32; 3] {
    if wavelength <= MAX_SHOT_WAVELENGTH {
        return vivid(classic_hue(wavelength));
    }
    let f = ((wavelength - MAX_SHOT_WAVELENGTH) / (VIOLET - MAX_SHOT_WAVELENGTH)).clamp(0.0, 1.0);
    let (red, dark) = (vivid(CLASSIC[2]), 1.0 - 2.7 * f * (1.0 - f));
    // Blue comes at once, where it is darkest: a little of it in a bright red is pink.
    let t = ((f - 0.35) / 0.3).clamp(0.0, 1.0);
    let blue = t * t * (3.0 - 2.0 * t);
    let by = [f, f, blue];
    [0, 1, 2].map(|k| dark * (red[k] + (VIVID_VIOLET[k] - red[k]) * by[k]))
}

fn color_blind_vivid(wavelength: f32) -> [f32; 3] {
    vivid(color_blind_hue(wavelength))
}

/// What paints the waves, with the palette in use.
pub struct WavePainter {
    hues: &'static Hues,
    vivid: &'static [[u8; 3]],
}

impl WavePainter {
    pub fn new() -> Self {
        type Both = (Hues, Vec<[u8; 3]>);
        fn both(hue: fn(f32) -> [f32; 3], vivid: fn(f32) -> [f32; 3]) -> Both {
            let hues = hues_of(hue);
            let vivid = hues_of(vivid).iter().map(|h| h.map(|c| c.round() as u8)).collect();
            (hues, vivid)
        }
        static HUES: [LazyLock<Both>; 2] = [
            LazyLock::new(|| both(classic_hue, classic_vivid)),
            LazyLock::new(|| both(color_blind_hue, color_blind_vivid)),
        ];
        let (hues, vivid) = &*HUES[usize::from(palette() == Palette::ColorBlind)];
        Self { hues, vivid }
    }

    /// The color of waves of this wavelength at their brightest (see `waves`).
    pub fn vivid(&self, wavelength: f32) -> [u8; 3] {
        self.vivid[Self::at(wavelength).min(self.vivid.len() - 1)]
    }

    fn at(wavelength: f32) -> usize {
        (wavelength * HUES_A_CELL + 0.5) as usize
    }

    /// Color of a cell where waves of this wavelength pass, at value `v`.
    pub fn color(&self, v: f32, wavelength: f32) -> [u8; 4] {
        let target = self.hues[Self::at(wavelength).min(self.hues.len() - 1)];
        let s = brightness(v);
        let mix = |k: usize| (ZERO[k] + (target[k] - ZERO[k]) * s) as u8;
        [mix(0), mix(1), mix(2), 255]
    }

    /// Colors the map cells of row `y` from column `left` on. Walls belong to structures, drawn over the grid:
    /// their cells are left dark, so that a shaking structure never shows a fringe of another color.
    pub fn row(&self, arena: &Arena, y: usize, left: usize, pixels: &mut [[u8; 4]]) {
        pixels.fill(ground_color());
        arena.waves_in_row(y, (left, left + pixels.len()), |x, wave| {
            pixels[x - left] = self.color(wave.value, wave.wavelength);
        });
    }
}

impl Default for WavePainter {
    fn default() -> Self {
        Self::new()
    }
}

/// Where no wave passes.
fn ground_color() -> [u8; 4] {
    let [r, g, b] = ZERO.map(|c| c as u8);
    [r, g, b, 255]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decor::Theme;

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
    fn color_blind_palette_keeps_wavelengths_12_cells_apart_distinct() {
        // ΔE 10 and more: an obvious difference at a glance (a sixth of the
        // weapon's range apart).
        for (name, vision) in VISIONS {
            for w in 12..=60 {
                let (a, b) = (color_blind_hue(w as f32), color_blind_hue(w as f32 + 12.0));
                let delta = delta_e(seen_with(a, vision), seen_with(b, vision));
                assert!(delta > 10.0, "{name}: λ {w} and λ {} look alike (ΔE {delta})", w + 12);
            }
        }
    }

    #[test]
    fn color_blind_palette_keeps_the_levels_distinct() {
        // The structures' colors, which the player must tell apart.
        let presets = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], VIOLET, YELLOW];
        for (name, vision) in VISIONS {
            for (i, &a) in presets.iter().enumerate() {
                for &b in &presets[i + 1..] {
                    let delta = delta_e(seen_with(color_blind_hue(a), vision), seen_with(color_blind_hue(b), vision));
                    assert!(delta > 10.0, "{name}: presets λ {a} and λ {b} look alike (ΔE {delta})");
                }
            }
        }
    }

    #[test]
    fn color_blind_hues_share_one_lightness() {
        // So that brightness only ever means wave strength.
        for w in 12..=72 {
            let l = lab(color_blind_hue(w as f32))[0];
            assert!((l - 62.0).abs() < 3.0, "λ {w}: L* {l}");
        }
    }

    #[test]
    fn scenery_stands_out_from_every_wave() {
        let wall = SCENERY.map(|c| c as f32);
        for w in 12..=VIOLET as u32 {
            for color in [hue(w as f32), classic_vivid(w as f32)] {
                let delta = delta_e(wall[..3].try_into().unwrap(), color);
                assert!(delta > 25.0, "λ {w} wave looks like scenery (ΔE {delta})");
            }
        }
    }

    #[test]
    fn the_edge_of_the_rock_stands_out_from_every_wave_and_the_ground() {
        // Waves of any strength, faint ones included: a crest against the
        // rock must not look like more rock.
        type Hue = fn(f32) -> [f32; 3];
        let apart = |rock: [f32; 3], [hue, vivid]: [Hue; 2], vision| {
            let rock = seen_with(rock, vision);
            let waves = (12..=VIOLET as u32).flat_map(|w| (0..=40).map(move |s| (w as f32, s as f32 / 40.0)));
            waves
                .flat_map(|(w, s)| [hue(w), vivid(w)].map(|c| [0, 1, 2].map(|k| ZERO[k] + (c[k] - ZERO[k]) * s)))
                .map(|wave| delta_e(rock, seen_with(wave, vision)))
                .fold(f32::MAX, f32::min)
        };
        for theme in Theme::ALL {
            let classic = apart(theme.edge(Palette::Classic), [classic_hue, classic_vivid], VISIONS[0].1);
            assert!(classic > 15.0, "{theme:?}: ΔE {classic}");
        }
        for (name, vision) in VISIONS {
            let delta = apart(EDGE_COLOR_BLIND, [color_blind_hue, color_blind_vivid], vision);
            assert!(delta > 10.0, "{name}: ΔE {delta}"); // an obvious difference at a glance
        }
    }

    #[test]
    fn the_three_levels_are_blue_green_red() {
        assert_eq!(palette(), Palette::Classic, "classic by default");
        assert_eq!(shot_color(SHOT_LEVELS[0]), [40, 110, 255, 255]);
        assert_eq!(shot_color(SHOT_LEVELS[1]), [40, 200, 70, 255]);
        assert_eq!(shot_color(SHOT_LEVELS[2]), [235, 50, 40, 255]);
        assert_eq!(shot_color(1.0), shot_color(SHOT_LEVELS[0]), "clamped");
        // Between two levels, a blend of both.
        let between = shot_color((SHOT_LEVELS[0] + SHOT_LEVELS[1]) / 2.0);
        assert_eq!(between, [40, 155, 163, 255]);
    }

    #[test]
    fn the_three_levels_look_different() {
        let normal = VISIONS[0].1;
        let colors = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], VIOLET, YELLOW];
        for (i, &a) in colors.iter().enumerate() {
            for &b in &colors[i + 1..] {
                let delta = delta_e(seen_with(hue(a), normal), seen_with(hue(b), normal));
                assert!(delta > 40.0, "levels {a} and {b}: ΔE {delta}");
            }
        }
    }

    #[test]
    fn waves_at_their_brightest_keep_the_levels_distinct() {
        let levels = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], VIOLET, YELLOW];
        type Hue = fn(f32) -> [f32; 3];
        let palettes: [(Hue, &[_], f32); 2] =
            [(classic_vivid, &VISIONS[..1], 40.0), (color_blind_vivid, &VISIONS, 10.0)];
        for (hue, visions, least) in palettes {
            for (name, vision) in visions {
                for (i, &a) in levels.iter().enumerate() {
                    for &b in &levels[i + 1..] {
                        let delta = delta_e(seen_with(hue(a), *vision), seen_with(hue(b), *vision));
                        assert!(delta > least, "{name}: λ {a} and λ {b} look alike (ΔE {delta})");
                    }
                }
            }
        }
    }

    #[test]
    fn cells_take_the_hue_of_their_wavelength() {
        let blue = |c: [u8; 4]| c[2] as i32 - c[0] as i32;
        let (short, long) = (WavePainter::new().color(0.3, 12.0), WavePainter::new().color(0.3, 72.0));
        assert!(blue(short) > 50 && blue(long) < -50, "short {short:?}, long {long:?}");
    }

    #[test]
    fn structures_show_the_color_of_the_shots_that_hurt_them() {
        let fresh = Structure::breakable((0, 0, 4, 4), 12.0);
        assert_eq!(structure_color(&fresh), shot_color(12.0), "the color of the shots that hurt it");
        assert_eq!(structure_color(&Structure::scenery((0, 0, 4, 4))), SCENERY);
    }

    #[test]
    fn troughs_are_dimmer_than_crests() {
        let sum = |c: [u8; 4]| c[..3].iter().map(|&x| x as u32).sum::<u32>();
        let (crest, trough) = (WavePainter::new().color(0.3, 16.0), WavePainter::new().color(-0.3, 16.0));
        assert!(sum(crest) > sum(trough) && sum(trough) > sum(WavePainter::new().color(0.0, 16.0)));
    }
}
