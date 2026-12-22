// SPDX-License-Identifier: GPL-3.0-or-later
//! What the game window and the `snapshot` tool share, so both show exactly
//! the same picture: colors, the HUD's look and wording.

pub mod colors;
pub mod echo;
pub mod hud;
pub mod keys;
pub mod settings;

use sim::map::Map;
use sim::rng::Rng;

/// The map in this file, drawn as text (see `sim::map_text`), or the
/// game's own map if there is no file. Errors name the file.
pub fn load_map(path: Option<&str>) -> Result<Map, String> {
    let Some(path) = path else { return Ok(Map::game()) };
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Map::from_text(&text).map_err(|e| format!("{path}: {e}"))
}

/// Where a game's map comes from, and the seed its enemy waves are drawn
/// from: a random map (from a seed, a new one at each restart), or a fixed
/// one (a map file, with new waves at each restart).
#[derive(Clone, Debug)]
pub enum MapSource {
    Random(u64),
    Fixed(Map, u64),
}

impl MapSource {
    /// A random map from a seed taken from the clock.
    pub fn random() -> Self {
        MapSource::Random(clock_seed())
    }

    /// A fixed map, with waves from a seed taken from the clock.
    pub fn fixed(map: Map) -> Self {
        MapSource::Fixed(map, clock_seed())
    }

    /// The map to play.
    pub fn map(&self) -> Map {
        match self {
            MapSource::Random(seed) => Map::random(*seed),
            MapSource::Fixed(map, _) => map.clone(),
        }
    }

    /// The seed: of the map and its waves (random), or of the waves
    /// (fixed). Shown to the player, to play the same game again.
    pub fn seed(&self) -> u64 {
        match self {
            MapSource::Random(seed) | MapSource::Fixed(_, seed) => *seed,
        }
    }

    /// The seed the enemy waves are drawn from.
    pub fn wave_seed(&self) -> u64 {
        match self {
            MapSource::Random(seed) => Rng::new(*seed).next_u64(),
            MapSource::Fixed(_, seed) => *seed,
        }
    }

    /// Where the next game's map comes from: a new random map, or the same
    /// fixed one with new waves.
    pub fn next(&self) -> Self {
        let next = Rng::new(self.seed()).next_u64();
        match self {
            MapSource::Random(_) => MapSource::Random(next),
            MapSource::Fixed(map, _) => MapSource::Fixed(map.clone(), next),
        }
    }
}

/// A seed from the clock: a different game each time.
fn clock_seed() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_nanos() as u64)
}
