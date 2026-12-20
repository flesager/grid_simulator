// SPDX-License-Identifier: GPL-3.0-or-later
//! Field color map, shared by the game window and the `snapshot` tool so
//! both show exactly the same picture.

/// Field value mapped to full color intensity.
const DISPLAY_SCALE: f32 = 1.0;
const ZERO: [f32; 3] = [10.0, 10.0, 16.0];
const POSITIVE: [f32; 3] = [255.0, 150.0, 40.0];
const NEGATIVE: [f32; 3] = [40.0, 140.0, 255.0];
pub const WALL: [u8; 4] = [150, 150, 160, 255];

/// Diverging color map: blue for negative, dark for zero, orange for
/// positive. The square root lifts faint waves so they stay visible as
/// they spread out and weaken.
pub fn wave_color(v: f32) -> [u8; 4] {
    let t = (v / DISPLAY_SCALE).clamp(-1.0, 1.0);
    let target = if t >= 0.0 { POSITIVE } else { NEGATIVE };
    let s = t.abs().sqrt();
    let mix = |k: usize| (ZERO[k] + (target[k] - ZERO[k]) * s) as u8;
    [mix(0), mix(1), mix(2), 255]
}

/// Color of one cell.
pub fn cell_color(value: f32, wall: bool) -> [u8; 4] {
    if wall { WALL } else { wave_color(value) }
}
