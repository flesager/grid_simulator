// SPDX-License-Identifier: GPL-3.0-or-later
//! The look of what is drawn over the map (aim guide, reload arc) and the
//! HUD's wording, shared by the game window and the `snapshot` tool.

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

/// The selected shot as the HUD describes it: wavelength, frequency, beam.
pub fn shot_summary(wavelength: f32) -> String {
    format!(
        "wavelength {:.0} cells ({:.1} Hz)  beam {:.0} deg",
        wavelength,
        frequency_hz(wavelength),
        beam_angle_deg(wavelength)
    )
}
