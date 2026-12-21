// SPDX-License-Identifier: GPL-3.0-or-later
//! The look of what is drawn over the map (aim guide, reload arc) and the
//! HUD's wording, shared by the game window and the `snapshot` tool.

use sim::footprint::Footprint;
use sim::structure::Structure;
use sim::tuning::SHOT_LEVELS;
use sim::weapon::{beam_angle_deg, frequency_hz};

/// Length of the aim guide, in cells.
pub const AIM_LENGTH: f32 = 30.0;
/// Opacity of the aim guide, drawn in the selected shot's color.
pub const AIM_ALPHA: f32 = 0.6;
/// The player's cross and the reload arc: white.
pub const PLAYER: [u8; 4] = [255, 255, 255, 255];
pub const RELOAD: [u8; 4] = [255, 255, 255, 255];
/// Dark outline under the aim guide and the reload arc, at this opacity:
/// readable over any wave.
pub const OUTLINE: [u8; 4] = [0, 0, 0, 255];
pub const OUTLINE_ALPHA: f32 = 0.7;
/// Radius of the reload arc around the player, in player radii.
pub const RELOAD_RADIUS: f32 = 1.6;

/// Dark outline around structures.
pub const STRUCTURE_OUTLINE: [u8; 4] = [20, 20, 28, 255];
/// Strength bar over breakable structures: what is left, light on dark,
/// so breakable ones stand apart from scenery at a glance. Height and gap
/// above the structure, in cells.
pub const STRENGTH_BAR: [u8; 4] = [235, 235, 240, 255];
pub const STRENGTH_BAR_BACK: [u8; 4] = [20, 20, 28, 255];
pub const STRENGTH_BAR_HEIGHT: f32 = 1.5;
pub const STRENGTH_BAR_GAP: f32 = 1.5;

/// A structure as drawn, in map cells: what every renderer paints.
pub struct StructureLook<'a> {
    /// Its shape (its rows for the body, its outline in
    /// `STRUCTURE_OUTLINE`), drawn with its box starting at `origin`.
    pub shape: &'a Footprint,
    /// Where its shape's box is drawn: shaken while hit.
    pub origin: (f32, f32),
    /// Fill color (see `colors::structure_color`); the outline is
    /// `STRUCTURE_OUTLINE`.
    pub fill: [u8; 4],
    /// For a breakable structure, its strength bar (left, top, width,
    /// height) and the share of it still filled.
    pub bar: Option<((f32, f32, f32, f32), f32)>,
}

/// How a structure looks at `tick`, or `None` once it broke.
/// Its strength bar spans its box's width, above it.
pub fn structure_look(s: &Structure, tick: u64) -> Option<StructureLook<'_>> {
    if s.is_broken() {
        return None;
    }
    let (x0, y0, x1, _) = s.bounds();
    let (dx, dy) = structure_shake(s, tick);
    let origin = (x0 as f32 + dx, y0 as f32 + dy);
    let bar = s.is_breakable().then(|| {
        let top = origin.1 - STRENGTH_BAR_GAP - STRENGTH_BAR_HEIGHT;
        ((origin.0, top, (x1 - x0) as f32, STRENGTH_BAR_HEIGHT), 1.0 - s.damage())
    });
    Some(StructureLook { shape: s.shape(), origin, fill: crate::colors::structure_color(s), bar })
}

/// How far a structure under fire shakes, in cells, at full stress.
const SHAKE: f32 = 0.6;

/// Where to draw a structure this tick, relative to its cells: it shakes
/// while it is being hit, the harder the more it absorbs. In cells.
pub fn structure_shake(s: &Structure, tick: u64) -> (f32, f32) {
    let amount = SHAKE * s.stress();
    let t = tick as f32;
    (amount * (t * 1.7).sin(), amount * (t * 2.3).cos())
}

/// The selected shot as the HUD describes it: its level (high, middle or
/// low frequency, if it is one of the three), wavelength, frequency, beam.
pub fn shot_summary(wavelength: f32) -> String {
    let level = SHOT_LEVELS
        .iter()
        .position(|&l| l == wavelength)
        .map_or("", |k| ["high frequency (blue): ", "middle frequency (green): ", "low frequency (red): "][k]);
    format!(
        "{level}wavelength {:.0} cells ({:.1} Hz)  beam {:.0} deg",
        wavelength,
        frequency_hz(wavelength),
        beam_angle_deg(wavelength)
    )
}

/// Color of the aim lines for a wavelength: the shot's color, lightened so
/// that the lines stand out over waves of their own color.
pub fn aim_color(wavelength: f32) -> [u8; 4] {
    let [r, g, b, a] = crate::colors::shot_color(wavelength);
    let lighten = |c: u8| (c as f32 + (255.0 - c as f32) * AIM_LIGHTEN) as u8;
    [lighten(r), lighten(g), lighten(b), a]
}

/// How far aim lines are lightened toward white.
const AIM_LIGHTEN: f32 = 0.45;
