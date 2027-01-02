// SPDX-License-Identifier: GPL-3.0-or-later
//! What the game window and the `snapshot` tool share, so both show exactly
//! the same picture: colors, the HUD's look and wording.

pub mod audio;
pub mod bomb;
pub mod colors;
pub mod crash;
pub mod decor;
pub mod echo;
pub mod frame_rate;
pub mod hud;
pub mod keys;
pub mod lang;
pub mod night;
pub mod pad;
pub mod picture;
pub mod play;
pub mod returns;
pub mod settings;
pub mod shapes;
pub mod soundtrack;
pub mod waves;

use sim::adventure::{self, Adventure, LEVELS};
use sim::arena::Arena;
use sim::map::Map;
use sim::rng::Rng;
use sim::survival::Survival;

use play::Play;

/// The map in this file, drawn as text (see `sim::map_text`), or the
/// game's own map if there is no file. Errors name the file.
pub fn load_map(path: Option<&str>) -> Result<Map, String> {
    let Some(path) = path else { return Ok(Map::game()) };
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Map::from_text(&text).map_err(|e| format!("{path}: {e}"))
}

/// Where a game's map comes from, and the seed its enemy waves are drawn
/// from: a random map (from a seed, a new one at each restart), or a fixed
/// one (a map file, with new waves at each restart). Or a level of the
/// adventure, whose path is drawn from the seed; or the field of a land, where the bosses beaten by
/// who reached that level of the adventure come back.
#[derive(Clone, Debug)]
pub enum MapSource {
    Random(u64),
    Fixed(Box<Map>, u64),
    Adventure { seed: u64, level: u32 },
    Survival { seed: u64, land: u32, reached: u32 },
}

impl MapSource {
    /// A fixed map, with waves from a seed taken from the clock.
    pub fn fixed(map: Map) -> Self {
        MapSource::Fixed(Box::new(map), clock_seed())
    }

    /// A level of the adventure, from a seed taken from the clock.
    pub fn adventure(level: u32) -> Self {
        MapSource::Adventure { seed: clock_seed(), level }
    }

    /// The field of a land, from a seed taken from the clock.
    pub fn survival(land: u32, reached: u32) -> Self {
        MapSource::Survival { seed: clock_seed(), land, reached }
    }

    /// A new game: in waves of enemies, or the adventure's level.
    pub fn start(&self) -> Play {
        match *self {
            MapSource::Adventure { seed, level } => return Play::Adventure(Box::new(Adventure::new(seed, level))),
            MapSource::Survival { seed, land, reached } => {
                let game = Survival::new(land, seed, reached).expect("only lands there are, are offered");
                return Play::Survival(Box::new(game));
            }
            MapSource::Random(_) | MapSource::Fixed(..) => {}
        }
        let mut arena = Arena::from_map(&self.map());
        arena.start_waves(self.wave_seed());
        Play::OpenMap(Box::new(arena))
    }

    /// The map to play.
    pub fn map(&self) -> Map {
        match self {
            MapSource::Random(seed) => Map::random(*seed),
            MapSource::Fixed(map, _) => (**map).clone(),
            MapSource::Adventure { seed, level } => adventure::path_of(*seed, *level).map,
            MapSource::Survival { seed, land, .. } => Survival::field_of(*land, *seed).expect("a land there is"),
        }
    }

    /// The seed: of the map and its waves (random), or of the waves
    /// (fixed). Shown to the player, to play the same game again.
    pub fn seed(&self) -> u64 {
        match self {
            MapSource::Random(seed)
            | MapSource::Fixed(_, seed)
            | MapSource::Adventure { seed, .. }
            | MapSource::Survival { seed, .. } => *seed,
        }
    }

    /// The seed the enemy waves are drawn from.
    pub fn wave_seed(&self) -> u64 {
        match self {
            MapSource::Random(seed) => Rng::new(*seed).next_u64(),
            MapSource::Fixed(_, seed) | MapSource::Adventure { seed, .. } | MapSource::Survival { seed, .. } => *seed,
        }
    }

    /// Where the next game's map comes from: a new random map, the same
    /// fixed one with new waves, or the adventure's next level.
    pub fn next(&self) -> Self {
        let next = Rng::new(self.seed()).next_u64();
        match self {
            MapSource::Random(_) => MapSource::Random(next),
            MapSource::Fixed(map, _) => MapSource::Fixed(map.clone(), next),
            MapSource::Adventure { level, .. } => MapSource::Adventure { seed: next, level: (level + 1).min(LEVELS) },
            MapSource::Survival { land, reached, .. } => {
                MapSource::Survival { seed: next, land: *land, reached: *reached }
            }
        }
    }
}

/// A seed from the clock: a different game each time.
pub(crate) fn clock_seed() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_nanos() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_adventure_goes_on_to_the_next_level_up_to_the_last() {
        let mut source = MapSource::Adventure { seed: 5, level: 1 };
        for level in 2..=LEVELS + 2 {
            let next = source.next();
            assert_ne!(next.seed(), source.seed(), "a new path");
            source = next;
            assert!(matches!(source, MapSource::Adventure { level: l, .. } if l == level.min(LEVELS)), "{source:?}");
        }
    }

    #[test]
    fn each_source_starts_its_mode() {
        let open = MapSource::Random(3).start();
        assert!(open.arena().waves().is_some() && open.adventure().is_none() && open.level().is_none());
        let source = MapSource::Survival { seed: 3, land: 4, reached: 1 };
        let survival = source.start();
        assert!(survival.adventure().is_none() && survival.arena().is_a_field() && survival.level() == Some(40));
        let map = source.map();
        assert_eq!((map.width, map.height), (survival.arena().width(), survival.arena().height()));
        let adventure = MapSource::Adventure { seed: 3, level: 2 }.start();
        assert!(adventure.arena().waves().is_none());
        assert_eq!(adventure.adventure().map(|a| (a.level(), a.seed())), Some((2, 3)));
    }
}
