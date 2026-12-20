// SPDX-License-Identifier: GPL-3.0-or-later
//! The look of what is drawn over the map (aim guide, reload arc) and the
//! HUD's wording, shared by the game window and the `snapshot` tool.

use sim::structure::Structure;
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

/// How far a structure under fire shakes, in cells, at full stress.
const SHAKE: f32 = 0.6;

/// Where to draw a structure this tick, relative to its cells: it shakes
/// while it is being hit, the harder the more it absorbs. In cells.
pub fn structure_shake(s: &Structure, tick: u64) -> (f32, f32) {
    let amount = SHAKE * s.stress();
    let t = tick as f32;
    (amount * (t * 1.7).sin(), amount * (t * 2.3).cos())
}

/// The selected shot as the HUD describes it: wavelength, frequency, beam.
pub fn shot_summary(wavelength: f32) -> String {
    format!(
        "wavelength {:.0} cells ({:.1} Hz)  beam {:.0} deg",
        wavelength,
        frequency_hz(wavelength),
        beam_angle_deg(wavelength)
    )
}
