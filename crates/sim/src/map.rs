// SPDX-License-Identifier: GPL-3.0-or-later
//! Maps: what a game starts with. A map is data (its size, where the player
//! starts, its structures), so maps can be written by hand, loaded or
//! generated, and tests can use small ones.

use std::fmt;

use crate::arena::{
    Chimes, Conch, Crane, Cricket, Current, Den, Ember, Eye, Flock, Forgotten, Furnace, Glass, Hammers, HandLamp,
    Hollow, Hush, Jaws, Knocker, Lantern, Leaves, Moth, Post, Rings, Sand, Step, Stone, Storm, Train, UNIT_RADIUS,
    Vane, Vat, Vine, Water, Well,
};
use crate::structure::{Motion, Rect, Structure};

/// Width of the view on screen, in cells: maps are measured in screens.
pub const SCREEN_WIDTH: usize = 480;
/// Height of the view on screen, in cells.
pub const SCREEN_HEIGHT: usize = 300;
/// Smallest map side, in cells.
const MIN_SIDE: usize = 8;
/// Largest map, in screens on each side. Waves are computed and kept in
/// memory around the view only, so a large map costs little: the same time
/// per tick as a small one, and about 64 MB in all at this size (more when
/// it is mostly walls: a shape keeps a byte per cell of its box).
pub const MAX_SCREENS: usize = 24;

/// The view the player sees: one screen of a `map`-sized map (less if the
/// map is smaller), centered on `focus` (map cells) as far as the map's
/// edges allow. Returns the map cell at its top-left corner, and its size.
/// Waves only live around it (see `Arena`).
pub fn view(map: (usize, usize), focus: (f32, f32)) -> ((usize, usize), (usize, usize)) {
    let ((x, y), size) = camera(map, focus);
    ((x.round() as usize, y.round() as usize), size)
}

/// The same view as `view`, its corner not rounded to a cell: for a camera
/// that glides rather than steps from cell to cell. The waves live around
/// `view`, at most half a cell away. A focus that is not a finite number
/// counts as 0.
pub fn camera(map: (usize, usize), focus: (f32, f32)) -> ((f32, f32), (usize, usize)) {
    let size = (SCREEN_WIDTH.min(map.0), SCREEN_HEIGHT.min(map.1));
    let start = |focus: f32, view: usize, map: usize| {
        let f = if focus.is_finite() { focus } else { 0.0 };
        (f - view as f32 / 2.0).clamp(0.0, (map - view) as f32)
    };
    ((start(focus.0, size.0, map.0), start(focus.1, size.1, map.1)), size)
}

/// A map: its size in cells, where the player starts (map cells), and its
/// structures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    /// Width of the map, in cells.
    pub width: usize,
    /// Height of the map, in cells.
    pub height: usize,
    /// Where the player starts: the center of their body, in map cells.
    pub start: (f32, f32),
    /// Structures, in the order the game numbers them.
    pub structures: Vec<Structure>,
    /// The enemies that live in its rooms.
    pub dens: Vec<Den>,
    /// Its wells.
    pub wells: Vec<Well>,
    /// Its weathervanes, whose parts are among its structures.
    pub vanes: Vec<Vane>,
    /// Its moths, that are among its structures too.
    pub moths: Vec<Moth>,
    /// Its eyes, whose irises are among its structures.
    pub eyes: Vec<Eye>,
    /// Its furnaces, whose bodies are among its structures.
    pub furnaces: Vec<Furnace>,
    /// Its small trains, whose parts are among its structures.
    pub trains: Vec<Train>,
    /// Its vats, that are among its structures.
    pub vats: Vec<Vat>,
    /// Its vines and its jaws, whose parts are among its structures.
    pub vines: Vec<Vine>,
    pub jaws: Vec<Jaws>,
    /// Its cranes, whose stones are among its structures.
    pub cranes: Vec<Crane>,
    /// Its triggers that light up in turn, by room.
    pub chimes: Vec<Chimes>,
    /// Its hammers, whose heads are among its structures.
    pub hammers: Vec<Hammers>,
    /// Its stones, that are among its structures.
    pub stones: Vec<Stone>,
    /// Its listening posts and its flocks, that are among its structures too.
    pub posts: Vec<Post>,
    pub flocks: Vec<Flock>,
    /// Its lanterns, and its conches, that are among its structures.
    pub lanterns: Vec<Lantern>,
    pub conches: Vec<Conch>,
    /// Its lamps and its irons, that are among its structures too.
    pub embers: Vec<Ember>,
    /// Its water that can freeze.
    pub waters: Vec<Water>,
    /// Its sand, and the windows of the city under it.
    pub sands: Vec<Sand>,
    /// Its hollow ground, its wires and its rods.
    pub storms: Vec<Storm>,
    /// Its currents.
    pub currents: Vec<Current>,
    /// Its rooms where the lamps of the fair burn, and its steps.
    pub fairs: Vec<Rect>,
    pub steps: Vec<Step>,
    /// What is only there when it is called, whose bodies are among its structures, and the lanterns.
    pub forgotten: Vec<Forgotten>,
    pub hand_lamps: Vec<HandLamp>,
    /// Its rooms where it is night: only drawn so, nothing is hidden there that matters.
    pub nights: Vec<Rect>,
    /// Its hollow trees and those that knock, whose bodies are among its structures.
    pub hollows: Vec<Hollow>,
    /// The leaves of the garden and its crickets; whether it is that land: waves borrow coats there, and
    /// what they do is counted by how high they are.
    pub leaves: Vec<Leaves>,
    /// What is left of the Silence, by patches.
    pub hushes: Vec<Hush>,
    pub crickets: Vec<Cricket>,
    pub is_a_garden: bool,
    pub knockers: Vec<Knocker>,
    /// The great glasses that lie across some rooms.
    pub glasses: Vec<Glass>,
    /// Its locks in rings, that are among its structures.
    pub rings: Vec<Rings>,
}

/// What keeps a door shut: a trigger, by the number of its structure, or something else, by
/// its place in its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keeper {
    Trigger(usize),
    Den(usize),
    Eye(usize),
    Furnace(usize),
    Vat(usize),
    Ember(usize),
    /// A stone, by the number of its structure.
    Stone(usize),
    Flock(usize),
    /// A pad, by its place among those of its crane.
    Pad(usize, usize),
    Step(usize),
    Knocker(usize),
}

/// What can be wrong with a map.
#[derive(Clone, Debug, PartialEq)]
pub enum MapError {
    /// Smaller than `MIN_SIDE` cells on a side.
    TooSmall { width: usize, height: usize },
    /// More than `MAX_SCREENS` screens on a side.
    TooLarge { width: usize, height: usize },
    /// A structure (by its number) that does not lie on the map.
    StructureOffMap(usize),
    /// Two structures (by number) sharing cells.
    Overlap(usize, usize),
    /// A patrol that would take a structure (by its number) off the map.
    PatrolOffMap(usize),
    /// A structure (by its number) that cannot break, set to patrol: only
    /// breakable ones move.
    SceneryMoves(usize),
    /// An exchanger (by its number) with no open ground in front of its
    /// face: no wave could reach it nor leave.
    FaceBlocked(usize),
    /// A door (by its number) whose lock has no trigger: it would never
    /// open.
    NoTrigger(usize),
    /// A start that is not a position on the map, or where the player's
    /// body would be in a structure.
    BadStart((f32, f32)),
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::TooSmall { width, height } => write!(f, "a {width}x{height} map is too small"),
            MapError::TooLarge { width, height } => {
                let (most_w, most_h) = (MAX_SCREENS * SCREEN_WIDTH, MAX_SCREENS * SCREEN_HEIGHT);
                write!(
                    f,
                    "a {width}x{height} map is too large (at most {most_w}x{most_h} cells, {MAX_SCREENS} screens a side)"
                )
            }
            MapError::StructureOffMap(i) => write!(f, "structure #{i} is off the map"),
            MapError::Overlap(a, b) => write!(f, "structures #{a} and #{b} overlap"),
            MapError::PatrolOffMap(i) => write!(f, "the patrol of structure #{i} leaves the map"),
            MapError::SceneryMoves(i) => write!(f, "structure #{i} cannot patrol: only breakable ones do"),
            MapError::NoTrigger(i) => write!(f, "door #{i} has no trigger: it would never open"),
            MapError::FaceBlocked(i) => write!(f, "exchanger #{i} has no open ground in front of its face"),
            MapError::BadStart(p) => write!(f, "the player cannot start at {p:?}"),
        }
    }
}

impl std::error::Error for MapError {}

/// Whether a map of `width` × `height` cells is neither too small nor too
/// large: see `MapError`.
pub(crate) fn check_size(width: usize, height: usize) -> Result<(), MapError> {
    if width < MIN_SIDE || height < MIN_SIDE {
        return Err(MapError::TooSmall { width, height });
    }
    if width > MAX_SCREENS * SCREEN_WIDTH || height > MAX_SCREENS * SCREEN_HEIGHT {
        return Err(MapError::TooLarge { width, height });
    }
    Ok(())
}

impl Map {
    /// All that keeps doors shut until it is done with, and the lock each is for. The only
    /// place that says so: `Arena::lock` tells how far each is.
    pub(crate) fn keepers(&self) -> Vec<(usize, Keeper)> {
        let triggers = self.structures.iter().enumerate();
        let triggers = triggers.filter_map(|(i, s)| Some((s.as_trigger()?.lock, Keeper::Trigger(i))));
        let dens = self.dens.iter().enumerate().map(|(k, d)| (d.lock, Keeper::Den(k)));
        let eyes = self.eyes.iter().enumerate().map(|(k, e)| (e.lock, Keeper::Eye(k)));
        let furnaces = self.furnaces.iter().enumerate().map(|(k, f)| (f.lock, Keeper::Furnace(k)));
        // One without marks only spills.
        let vats = self.vats.iter().enumerate().filter(|(_, v)| v.marks.is_some());
        let vats = vats.map(|(k, v)| (v.lock, Keeper::Vat(k)));
        let embers = self.embers.iter().enumerate().map(|(k, e)| (e.lock, Keeper::Ember(k)));
        let cranes = self.cranes.iter().enumerate();
        let pads = cranes.flat_map(|(k, c)| c.pads.iter().enumerate().map(move |(p, pad)| (pad.1, Keeper::Pad(k, p))));
        let flocks = self.flocks.iter().enumerate().map(|(k, f)| (f.lock, Keeper::Flock(k)));
        let stones = self.stones.iter().map(|s| (s.lock, Keeper::Stone(s.body)));
        let steps = self.steps.iter().enumerate().map(|(k, s)| (s.lock, Keeper::Step(k)));
        let knockers = self.knockers.iter().enumerate().map(|(k, n)| (n.lock, Keeper::Knocker(k)));
        triggers
            .chain(dens)
            .chain(eyes)
            .chain(furnaces)
            .chain(vats)
            .chain(embers)
            .chain(pads)
            .chain(stones)
            .chain(flocks)
            .chain(steps)
            .chain(knockers)
            .collect()
    }

    /// Checks that the map can be played: see `MapError`.
    pub fn check(&self) -> Result<(), MapError> {
        let (w, h) = (self.width, self.height);
        check_size(w, h)?;
        for (i, s) in self.structures.iter().enumerate() {
            let (x0, y0, x1, y1) = s.bounds();
            if !(x1 <= w && y1 <= h) {
                return Err(MapError::StructureOffMap(i));
            }
            if let Some(j) = self.structures[..i].iter().position(|o| s.overlaps(o)) {
                return Err(MapError::Overlap(j, i));
            }
            if let Motion::Patrol { offset: (dx, dy), .. } = s.motion() {
                if !s.is_breakable() {
                    return Err(MapError::SceneryMoves(i));
                }
                let (left, top) = (x0 as i64 + dx as i64, y0 as i64 + dy as i64);
                let (right, bottom) = (x1 as i64 + dx as i64, y1 as i64 + dy as i64);
                if left < 0 || top < 0 || right > w as i64 || bottom > h as i64 {
                    return Err(MapError::PatrolOffMap(i));
                }
            }
        }
        for (i, s) in self.structures.iter().enumerate().filter(|(_, s)| s.exchange().is_some()) {
            let open = |room: Rect| room.2 <= w && room.3 <= h && !self.structures.iter().any(|o| o.covers_any(room));
            if !s.face_room().is_some_and(open) {
                return Err(MapError::FaceBlocked(i));
            }
        }
        let keepers = self.keepers();
        for (i, s) in self.structures.iter().enumerate() {
            if !s.is_open() && s.door_lock().is_some_and(|lock| !keepers.iter().any(|k| k.0 == lock)) {
                return Err(MapError::NoTrigger(i));
            }
        }
        // The player's body, a square of side 2·UNIT_RADIUS, on the map and
        // clear of every structure.
        let (x, y) = self.start;
        let r = UNIT_RADIUS;
        let on_map = x.is_finite() && y.is_finite() && x - r >= 0.0 && y - r >= 0.0;
        let on_map = on_map && x + r < w as f32 && y + r < h as f32;
        let body = ((x - r).max(0.0) as usize, (y - r).max(0.0) as usize, (x + r) as usize + 1, (y + r) as usize + 1);
        if !on_map || self.structures.iter().any(|s| s.covers_any(body)) {
            return Err(MapError::BadStart(self.start));
        }
        Ok(())
    }

    /// A map the size of one screen.
    pub fn one_screen(start: (f32, f32), structures: Vec<Structure>) -> Self {
        Self { width: SCREEN_WIDTH, height: SCREEN_HEIGHT, start, structures, ..Self::default() }
    }

    /// The map the game starts on: maps/first.map, drawn by hand (see
    /// `map_text`).
    pub fn game() -> Self {
        Self::from_text(GAME_MAP).unwrap_or_else(|e| panic!("maps/first.map: {e}"))
    }
}

/// The game's map, as text.
const GAME_MAP: &str = include_str!("../../../maps/first.map");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_follows_the_focus_and_stops_at_the_edges() {
        let map = (2 * SCREEN_WIDTH, 2 * SCREEN_HEIGHT);
        let size = (SCREEN_WIDTH, SCREEN_HEIGHT);
        let (w, h) = (SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
        // Centered on the focus in the middle of the map.
        assert_eq!(view(map, (w, h)), ((SCREEN_WIDTH / 2, SCREEN_HEIGHT / 2), size));
        // Stopped by the map's corners.
        assert_eq!(view(map, (0.0, 0.0)), ((0, 0), size));
        assert_eq!(view(map, (2.0 * w, 2.0 * h)), ((SCREEN_WIDTH, SCREEN_HEIGHT), size));
        assert_eq!(view(map, (-50.0, 1e6)), ((0, SCREEN_HEIGHT), size));
    }

    #[test]
    fn the_camera_glides_between_cells_and_stops_at_the_edges() {
        let map = (2 * SCREEN_WIDTH, 2 * SCREEN_HEIGHT);
        let size = (SCREEN_WIDTH, SCREEN_HEIGHT);
        let (w, h) = (SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
        let ((x, y), s) = camera(map, (w + 0.3, h + 0.6));
        assert!((x - w / 2.0 - 0.3).abs() < 1e-3 && (y - h / 2.0 - 0.6).abs() < 1e-3 && s == size, "({x}, {y})");
        let rounded = ((SCREEN_WIDTH / 2, SCREEN_HEIGHT / 2 + 1), size);
        assert_eq!(view(map, (w + 0.3, h + 0.6)), rounded, "the waves' view: rounded");
        assert_eq!(camera(map, (-5.0, 1e9)), ((0.0, h), size));
        // Not a finite number: the top-left corner.
        assert_eq!(camera(map, (f32::NAN, f32::INFINITY)), ((0.0, 0.0), size));
    }

    #[test]
    fn a_map_smaller_than_the_screen_is_all_in_view() {
        assert_eq!(view((100, 60), (50.0, 30.0)), ((0, 0), (100, 60)));
        assert_eq!(view((SCREEN_WIDTH, SCREEN_HEIGHT), (10.0, 190.0)), ((0, 0), (SCREEN_WIDTH, SCREEN_HEIGHT)));
    }

    #[test]
    fn the_game_maps_are_valid() {
        let map = Map::game();
        assert_eq!(map.check(), Ok(()));
        assert_eq!((map.width, map.height), (2 * SCREEN_WIDTH, 2 * SCREEN_HEIGHT));
        assert!(map.structures.iter().any(|s| s.is_breakable()), "nothing to break");
    }

    #[test]
    fn invalid_maps_say_what_is_wrong() {
        let start = (20.0, 20.0);
        let with = |structures| Map { width: 100, height: 60, start, structures, ..Map::default() };
        let block = |r| Structure::scenery(r);
        assert_eq!(Map { width: 4, ..with(vec![]) }.check(), Err(MapError::TooSmall { width: 4, height: 60 }));
        assert_eq!(with(vec![block((90, 0, 110, 10))]).check(), Err(MapError::StructureOffMap(0)));
        assert_eq!(with(vec![block((40, 0, 50, 10)), block((45, 5, 55, 15))]).check(), Err(MapError::Overlap(0, 1)));
        let patrol = Structure::breakable((40, 0, 50, 10), 24.0).patrolling((0, 60));
        assert_eq!(with(vec![patrol]).check(), Err(MapError::PatrolOffMap(0)));
        let moving_rock = block((40, 0, 50, 10)).patrolling((10, 0));
        assert_eq!(with(vec![moving_rock]).check(), Err(MapError::SceneryMoves(0)));
        let huge = Map { width: 100_000, height: 100_000, ..with(vec![]) };
        assert_eq!(huge.check(), Err(MapError::TooLarge { width: 100_000, height: 100_000 }));
        assert_eq!(with(vec![block((15, 15, 25, 25))]).check(), Err(MapError::BadStart(start)));
        assert!(matches!(Map { start: (f32::NAN, 1.0), ..with(vec![]) }.check(), Err(MapError::BadStart(_))));
    }
}
