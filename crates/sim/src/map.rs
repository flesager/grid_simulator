// SPDX-License-Identifier: GPL-3.0-or-later
//! Maps: what a game starts with. A map is data (its size, where the player
//! starts, its structures), so maps can be written by hand, loaded or
//! generated, and tests can use small ones.

use std::fmt;

use crate::arena::UNIT_RADIUS;
use crate::structure::{Motion, Rect, Structure};
use crate::tuning::SHOT_LEVELS;

/// Width of the view on screen, in cells: maps are measured in screens.
pub const SCREEN_WIDTH: usize = 320;
/// Height of the view on screen, in cells.
pub const SCREEN_HEIGHT: usize = 200;
/// Smallest map side, in cells.
const MIN_SIDE: usize = 8;

/// The view the player sees: one screen of a `map`-sized map (less if the
/// map is smaller), centered on `focus` (map cells) as far as the map's
/// edges allow. Returns the map cell at its top-left corner, and its size.
/// Waves only live around it (see `Arena`).
pub fn view(map: (usize, usize), focus: (f32, f32)) -> ((usize, usize), (usize, usize)) {
    let size = (SCREEN_WIDTH.min(map.0), SCREEN_HEIGHT.min(map.1));
    let start =
        |focus: f32, view: usize, map: usize| ((focus - view as f32 / 2.0).round().max(0.0) as usize).min(map - view);
    ((start(focus.0, size.0, map.0), start(focus.1, size.1, map.1)), size)
}

/// A map: its size in cells, where the player starts (map cells), and its
/// structures.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// Width of the map, in cells.
    pub width: usize,
    /// Height of the map, in cells.
    pub height: usize,
    /// Where the player starts: the center of their body, in map cells.
    pub start: (f32, f32),
    /// Structures, in the order the game numbers them.
    pub structures: Vec<Structure>,
}

/// What can be wrong with a map.
#[derive(Clone, Debug, PartialEq)]
pub enum MapError {
    /// Smaller than `MIN_SIDE` cells on a side.
    TooSmall { width: usize, height: usize },
    /// A structure that does not lie on the map, or has no cells.
    StructureOffMap(Rect),
    /// Two structures sharing cells.
    Overlap(Rect, Rect),
    /// A patrol that would take a structure off the map.
    PatrolOffMap(Rect),
    /// A start that is not a position on the map, or where the player's
    /// body would be in a structure.
    BadStart((f32, f32)),
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::TooSmall { width, height } => write!(f, "a {width}x{height} map is too small"),
            MapError::StructureOffMap(r) => write!(f, "structure {r:?} is off the map"),
            MapError::Overlap(a, b) => write!(f, "structures {a:?} and {b:?} overlap"),
            MapError::PatrolOffMap(r) => write!(f, "the patrol of structure {r:?} leaves the map"),
            MapError::BadStart(p) => write!(f, "the player cannot start at {p:?}"),
        }
    }
}

impl std::error::Error for MapError {}

/// Whether two rectangles share a cell.
pub(crate) fn overlap((x0, y0, x1, y1): Rect, (a0, b0, a1, b1): Rect) -> bool {
    x0 < a1 && a0 < x1 && y0 < b1 && b0 < y1
}

impl Map {
    /// Checks that the map can be played: see `MapError`.
    pub fn check(&self) -> Result<(), MapError> {
        let (w, h) = (self.width, self.height);
        if w < MIN_SIDE || h < MIN_SIDE {
            return Err(MapError::TooSmall { width: w, height: h });
        }
        for (i, s) in self.structures.iter().enumerate() {
            let rect = s.rect();
            let (x0, y0, x1, y1) = rect;
            if !(x0 < x1 && y0 < y1 && x1 <= w && y1 <= h) {
                return Err(MapError::StructureOffMap(rect));
            }
            if let Some(other) = self.structures[..i].iter().find(|o| overlap(rect, o.rect())) {
                return Err(MapError::Overlap(other.rect(), rect));
            }
            if let Motion::Patrol { offset: (dx, dy), .. } = s.motion() {
                let (left, top) = (x0 as i64 + dx as i64, y0 as i64 + dy as i64);
                let (right, bottom) = (x1 as i64 + dx as i64, y1 as i64 + dy as i64);
                if left < 0 || top < 0 || right > w as i64 || bottom > h as i64 {
                    return Err(MapError::PatrolOffMap(rect));
                }
            }
        }
        // The player's body, a square of side 2·UNIT_RADIUS, on the map and
        // clear of every structure.
        let (x, y) = self.start;
        let r = UNIT_RADIUS;
        let on_map = x.is_finite() && y.is_finite() && x - r >= 0.0 && y - r >= 0.0;
        let on_map = on_map && x + r < w as f32 && y + r < h as f32;
        let body = ((x - r).max(0.0) as usize, (y - r).max(0.0) as usize, (x + r) as usize + 1, (y + r) as usize + 1);
        if !on_map || self.structures.iter().any(|s| overlap(body, s.rect())) {
            return Err(MapError::BadStart(self.start));
        }
        Ok(())
    }

    /// A map the size of one screen.
    pub fn one_screen(start: (f32, f32), structures: Vec<Structure>) -> Self {
        Self { width: SCREEN_WIDTH, height: SCREEN_HEIGHT, start, structures }
    }

    /// The map the game starts on.
    pub fn game() -> Self {
        Self::two_by_two()
    }

    /// A map two screens wide and two tall, to scroll around: scenery as
    /// cover (a wall, two bars, rocks), two breakable structures of each
    /// level's color, and two patrolling ones.
    pub fn two_by_two() -> Self {
        let [blue, green, red] = SHOT_LEVELS;
        Self {
            width: 2 * SCREEN_WIDTH,
            height: 2 * SCREEN_HEIGHT,
            start: (60.0, 200.0),
            structures: vec![
                // Scenery.
                Structure::scenery((180, 150, 190, 250)),
                Structure::scenery((300, 60, 360, 70)),
                Structure::scenery((300, 330, 360, 340)),
                Structure::scenery((450, 180, 460, 220)),
                Structure::scenery((120, 60, 132, 72)),
                Structure::scenery((120, 328, 132, 340)),
                // Breakable, fixed.
                Structure::breakable((250, 40, 262, 70), blue),
                Structure::breakable((560, 300, 572, 330), blue),
                Structure::breakable((400, 188, 412, 212), green),
                Structure::breakable((580, 60, 592, 90), green),
                Structure::breakable((250, 330, 262, 360), red),
                Structure::breakable((520, 170, 532, 230), red),
                // Breakable, patrolling.
                Structure::breakable((340, 120, 348, 140), green).patrolling((120, 0)),
                Structure::breakable((480, 260, 488, 280), red).patrolling((0, 80)),
            ],
        }
    }

    /// The version 2 map, one screen: scenery as cover in the middle,
    /// breakable structures of the three levels' colors on the right, and
    /// a mobile one patrolling in between.
    pub fn v2() -> Self {
        Self::one_screen(
            (48.0, 100.0),
            vec![
                Structure::scenery((140, 60, 148, 85)),
                Structure::scenery((140, 115, 148, 140)),
                Structure::breakable((240, 30, 252, 60), SHOT_LEVELS[0]),
                Structure::breakable((262, 88, 274, 112), SHOT_LEVELS[1]),
                Structure::breakable((240, 140, 252, 170), SHOT_LEVELS[2]),
                Structure::breakable((200, 40, 208, 60), SHOT_LEVELS[1]).patrolling((0, 100)),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_follows_the_focus_and_stops_at_the_edges() {
        let map = (2 * SCREEN_WIDTH, 2 * SCREEN_HEIGHT);
        let size = (SCREEN_WIDTH, SCREEN_HEIGHT);
        // Centered on the focus in the middle of the map.
        assert_eq!(view(map, (320.0, 200.0)), ((160, 100), size));
        // Stopped by the map's corners.
        assert_eq!(view(map, (0.0, 0.0)), ((0, 0), size));
        assert_eq!(view(map, (640.0, 400.0)), ((320, 200), size));
        assert_eq!(view(map, (-50.0, 1e6)), ((0, 200), size));
    }

    #[test]
    fn a_map_smaller_than_the_screen_is_all_in_view() {
        assert_eq!(view((100, 60), (50.0, 30.0)), ((0, 0), (100, 60)));
        assert_eq!(view((SCREEN_WIDTH, SCREEN_HEIGHT), (10.0, 190.0)), ((0, 0), (SCREEN_WIDTH, SCREEN_HEIGHT)));
    }

    #[test]
    fn the_game_maps_are_valid() {
        for map in [Map::v2(), Map::two_by_two()] {
            assert_eq!(map.check(), Ok(()));
        }
    }

    #[test]
    fn invalid_maps_say_what_is_wrong() {
        let start = (20.0, 20.0);
        let with = |structures| Map { width: 100, height: 60, start, structures };
        let block = |r| Structure::scenery(r);
        assert_eq!(Map { width: 4, ..with(vec![]) }.check(), Err(MapError::TooSmall { width: 4, height: 60 }));
        assert_eq!(with(vec![block((90, 0, 110, 10))]).check(), Err(MapError::StructureOffMap((90, 0, 110, 10))));
        assert_eq!(
            with(vec![block((40, 0, 50, 10)), block((45, 5, 55, 15))]).check(),
            Err(MapError::Overlap((40, 0, 50, 10), (45, 5, 55, 15)))
        );
        let patrol = Structure::breakable((40, 0, 50, 10), 24.0).patrolling((0, 60));
        assert_eq!(with(vec![patrol]).check(), Err(MapError::PatrolOffMap((40, 0, 50, 10))));
        assert_eq!(with(vec![block((15, 15, 25, 25))]).check(), Err(MapError::BadStart(start)));
        assert!(matches!(Map { start: (f32::NAN, 1.0), ..with(vec![]) }.check(), Err(MapError::BadStart(_))));
    }
}
