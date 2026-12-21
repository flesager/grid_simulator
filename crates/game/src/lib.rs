// SPDX-License-Identifier: GPL-3.0-or-later
//! What the game window and the `snapshot` tool share, so both show exactly
//! the same picture: colors, the HUD's look and wording.

pub mod colors;
pub mod hud;

use sim::map::Map;

/// The map in this file, drawn as text (see `sim::map_text`), or the
/// game's own map if there is no file. Errors name the file.
pub fn load_map(path: Option<&str>) -> Result<Map, String> {
    let Some(path) = path else { return Ok(Map::game()) };
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Map::from_text(&text).map_err(|e| format!("{path}: {e}"))
}
