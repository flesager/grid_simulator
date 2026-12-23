// SPDX-License-Identifier: GPL-3.0-or-later
//! The adventure mode: a level is a path to follow (see `path_gen`), from
//! its start to its last room, through doors to open. Dying is not the end:
//! the player comes back at the last checkpoint passed, the doors it opened
//! staying open.

use crate::arena::{Arena, Events, Input};
use crate::boss::{BossKind, Role};
use crate::footprint::Side;
use crate::path_gen::{self, MAX_LEVEL, PathMap, Room, RoomKind};
use crate::structure::{Rect, Structure, outward};
use crate::tuning::{CHECKPOINT_EVERY, END_RADIUS, RESPAWN_PAUSE, SHOT_LEVELS, VIOLET};

/// Levels of the adventure: two for each difficulty of the paths, the second
/// one with a boss at its end.
pub const LEVELS: u32 = 2 * MAX_LEVEL;

/// How hard the path of a level is (see `path_gen::generate`).
pub fn difficulty(level: u32) -> u32 {
    level.div_ceil(2)
}

/// The boss at the end of a level, if it has one. (Drawn in art/monsters:
/// more to come.)
pub fn boss_of(level: u32) -> Option<BossKind> {
    match level {
        2 => Some(BossKind::Carcinos),
        4 => Some(BossKind::Bonnacon),
        6 => Some(BossKind::Ammout),
        8 => Some(BossKind::GhostNet),
        10 => Some(BossKind::Eagle),
        12 => Some(BossKind::Sampo),
        14 => Some(BossKind::GreatEar),
        16 => Some(BossKind::Bakunawa),
        18 => Some(BossKind::Humbaba),
        20 => Some(BossKind::Ullikummi),
        _ => None,
    }
}

/// A level of the adventure being played.
pub struct Adventure {
    seed: u64,
    level: u32,
    path: PathMap,
    arena: Arena,
    /// The rooms that are checkpoints, in the order of the way: the start
    /// first. Passed as soon as the player is in the room.
    checkpoints: Vec<usize>,
    /// The last one passed.
    reached: usize,
    /// The tick the player died at, until it comes back.
    died_at: Option<u64>,
    completed: bool,
    /// Hull points added to the full hull (the Konami code): kept when the
    /// player comes back.
    extra_hull: u32,
}

/// What happened in a tick, besides the arena's events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// A checkpoint was passed: its number.
    pub checkpoint: Option<usize>,
    /// The player came back at the last checkpoint.
    pub came_back: bool,
    /// The end of the path was reached, or its boss beaten.
    pub completed: bool,
}

impl Adventure {
    /// Level `level` (from 1, up to `LEVELS`) drawn from `seed`.
    pub fn new(seed: u64, level: u32) -> Self {
        let level = level.clamp(1, LEVELS);
        let path = path_gen::generate(seed, difficulty(level));
        let mut arena = Arena::from_map(&path.map);
        if let Some(kind) = boss_of(level) {
            // Without room for it (never seen), the level ends like one that
            // has no boss.
            put_boss(&mut arena, &path, kind);
        }
        let checkpoints = checkpoints(&path);
        Self { seed, level, path, arena, checkpoints, reached: 0, died_at: None, completed: false, extra_hull: 0 }
    }

    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn path(&self) -> &PathMap {
        &self.path
    }

    /// Where the checkpoints are (map cells), and whether each was passed.
    pub fn checkpoints(&self) -> impl Iterator<Item = ((f32, f32), bool)> + '_ {
        let center = |room: usize| self.path.rooms[room].center;
        self.checkpoints.iter().enumerate().map(move |(k, &room)| (center(room), k <= self.reached))
    }

    /// Whether the end of the path was reached.
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Doors open, and how many there are.
    pub fn doors(&self) -> (usize, usize) {
        let open = |door: usize| self.arena.structures()[door].is_broken();
        (self.path.locks.iter().filter(|l| open(l.door)).count(), self.path.locks.len())
    }

    /// Adds points to the hull (see `Arena::add_hull`).
    pub fn add_hull(&mut self, points: u32) {
        self.arena.add_hull(points);
        self.extra_hull += points;
    }

    /// Gives the player that many bombs (see `Arena::set_bombs`).
    pub fn set_bombs(&mut self, bombs: u32) {
        self.arena.set_bombs(bombs);
    }

    /// Puts the player back at the last checkpoint passed, hull full, the
    /// waves gone. Also for a player who wants to: a way out, whatever
    /// happens.
    pub fn come_back(&mut self) {
        self.died_at = None;
        self.arena.put_player(self.path.rooms[self.checkpoints[self.reached]].center);
        self.arena.add_hull(self.extra_hull);
    }

    /// Puts the player in front of the boss at once, every door open (to try
    /// the fight without the way there): false if there is none.
    pub fn go_to_boss(&mut self) -> bool {
        let Some(boss) = self.arena.boss() else { return false };
        let core = boss.parts(Role::Core).next().expect("a boss has a core");
        let (x, y) = self.arena.structures()[core].center();
        let (out_x, out_y) = outward(boss.facing());
        // The farthest free place in front of it, in its room.
        let places = (20..200).rev().map(|far| (x + out_x * far as f32, y + out_y * far as f32));
        let end = self.path.rooms.iter().find(|r| r.kind == RoomKind::End).expect("a path has an end").bounds;
        let inside =
            |p: &(f32, f32)| p.0 > end.0 as f32 && p.0 < end.2 as f32 && p.1 > end.1 as f32 && p.1 < end.3 as f32;
        let Some(at) = places.into_iter().find(|p| inside(p) && self.arena.fits(p.0, p.1)) else { return false };
        self.arena.open_every_door();
        self.arena.put_player(at);
        // Not far away after a death.
        self.reached = self.checkpoints.len() - 1;
        true
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> (Events, Progress) {
        let events = self.arena.step(input);
        let mut progress = Progress::default();
        let tick = self.arena.tick();
        if self.arena.is_over() {
            let at = *self.died_at.get_or_insert(tick);
            if tick >= at + RESPAWN_PAUSE {
                self.come_back();
                progress.came_back = true;
            }
            return (events, progress);
        }
        let (x, y) = (self.arena.player().x, self.arena.player().y);
        let inside = |room: usize| {
            let (left, top, right, bottom) = self.path.rooms[room].bounds;
            (left as f32..right as f32).contains(&x) && (top as f32..bottom as f32).contains(&y)
        };
        // Any one further on: going back never moves it back.
        let passed = (self.reached + 1..self.checkpoints.len()).rev().find(|&k| inside(self.checkpoints[k]));
        if let Some(k) = passed {
            self.reached = k;
            progress.checkpoint = Some(k);
        }
        let end = self.path.rooms.iter().find(|r| r.kind == RoomKind::End).expect("a path has an end");
        let near = (x - end.center.0).hypot(y - end.center.1) < END_RADIUS;
        // The boss beaten, or the end reached when there is none.
        let done = self.arena.boss().map_or(near, |b| b.is_beaten());
        if !self.completed && done {
            self.completed = true;
            progress.completed = true;
        }
        (events, progress)
    }
}

/// Puts a boss in the last room, its back to the wall opposite to the way
/// in, facing it; one that never moves, in the middle.
fn put_boss(arena: &mut Arena, path: &PathMap, kind: BossKind) -> bool {
    let (number, room) = path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).expect("an end");
    let gate = path.passages.iter().find(|p| p.to == number).expect("a way in").gate;
    let facing = way_in(room, gate);
    let (w, h) = kind.size(facing);
    let (left, top, right, bottom) = room.bounds;
    if right - left < w || bottom - top < h {
        return false;
    }
    let (out_x, out_y) = outward(facing);
    let (cx, cy) = room.center;
    // Places in the room, the farthest from the way in first, then the
    // nearest to its middle.
    let columns = (left..=right - w).step_by(PLACES);
    let mut places: Vec<(usize, usize)> =
        columns.flat_map(|x| (top..=bottom - h).step_by(PLACES).map(move |y| (x, y))).collect();
    places.sort_by(|a, b| {
        let key = |&(x, y): &(usize, usize)| {
            let (x, y) = (x as f32 + w as f32 / 2.0 - cx, y as f32 + h as f32 / 2.0 - cy);
            match kind {
                // In the middle, room to fly all around it.
                _ if kind.is_planted() => {
                    let back = kind.stands_back();
                    ((x + back * out_x).hypot(y + back * out_y), 0.0)
                }
                _ => (x * out_x + y * out_y, (x * out_y).abs() + (y * out_x).abs()),
            }
        };
        let ((da, sa), (db, sb)) = (key(a), key(b));
        da.total_cmp(&db).then(sa.total_cmp(&sb))
    });
    if !arena.add_boss(kind, places, facing, room.bounds) {
        return false;
    }
    if kind == BossKind::GreatEar {
        furnish(arena, room.bounds, facing);
    }
    true
}

/// Puts exchangers that make violet out of red along the walls of a boss's
/// room, turned to its middle: two, on the long way of the room first, never on
/// the side of the way in.
fn furnish(arena: &mut Arena, room: Rect, way_in: Side) {
    let (left, top, right, bottom) = room;
    let (cx, cy) = ((left + right) / 2, (top + bottom) / 2);
    let half = EXCHANGER_LONG / 2;
    // Each on its wall, its face away from it.
    let walls =
        [(Side::Left, Side::Right), (Side::Right, Side::Left), (Side::Top, Side::Bottom), (Side::Bottom, Side::Top)];
    let mut put = 0;
    for (wall, face) in walls.into_iter().filter(|w| w.0 != way_in) {
        // As near the wall as the rock lets it, then as near the middle.
        let places = (0..EXCHANGER_IN).step_by(2).flat_map(|deep| {
            [0isize, 12, -12, 24, -24].map(|aside| {
                let (x, y) = (cx.saturating_add_signed(aside), cy.saturating_add_signed(aside));
                match wall {
                    Side::Left => (left + deep, y - half, left + deep + EXCHANGER_THICK, y + half),
                    Side::Right => (right - deep - EXCHANGER_THICK, y - half, right - deep, y + half),
                    Side::Top => (x - half, top + deep, x + half, top + deep + EXCHANGER_THICK),
                    Side::Bottom => (x - half, bottom - deep - EXCHANGER_THICK, x + half, bottom - deep),
                }
            })
        });
        let mut exchangers = places.map(|rect| Structure::exchanger(rect, SHOT_LEVELS[2], VIOLET, face));
        put += exchangers.any(|e| arena.add_furniture(e)) as usize;
        if put == 2 {
            return;
        }
    }
}

/// An exchanger of a boss's room: along its face, across it, and how far from
/// the wall it can be, in cells.
const EXCHANGER_LONG: usize = 72;
const EXCHANGER_THICK: usize = 12;
const EXCHANGER_IN: usize = 24;

/// Cells between two places tried for a boss.
const PLACES: usize = 6;

/// The side of a room its way in comes from.
fn way_in(room: &Room, gate: Rect) -> Side {
    let (left, top, right, bottom) = room.bounds;
    let (x, y) = ((gate.0 + gate.2) as f32 / 2.0, (gate.1 + gate.3) as f32 / 2.0);
    let beyond = [
        (Side::Left, left as f32 - x),
        (Side::Right, x - right as f32),
        (Side::Top, top as f32 - y),
        (Side::Bottom, y - bottom as f32),
    ];
    beyond.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("four sides").0
}

/// The rooms that are checkpoints on a path: its start, the rooms right after a
/// door, and others so that there is one every `CHECKPOINT_EVERY` rooms at
/// least. None in the last room: the boss's.
fn checkpoints(path: &PathMap) -> Vec<usize> {
    let after_a_door = |room: usize| path.locks.iter().any(|l| path.passages[l.passage].to == room);
    let mut since = 0;
    let way = path.rooms.iter().enumerate().take_while(|(_, r)| r.kind != RoomKind::End);
    way.filter(|&(k, _)| {
        since += 1;
        let here = k == 0 || after_a_door(k) || since >= CHECKPOINT_EVERY;
        if here {
            since = 0;
        }
        here
    })
    .map(|(k, _)| k)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::{self, Mood, ammout, bakunawa, eagle, great_ear, humbaba, sampo, ullikummi};
    use crate::rng::Rng;
    use crate::tuning::{BONNACON_SPEED, BOSS_HURRY, BOSS_SPEED, NET_RING, PLAYER_HULL};

    /// Puts the player there, as if it had flown.
    fn go(a: &mut Adventure, at: (f32, f32)) -> Progress {
        a.arena.put_player(at);
        a.step(Input::default()).1
    }

    #[test]
    fn a_checkpoint_after_every_door_and_never_far_apart() {
        for level in 1..=LEVELS {
            for seed in 0..5 {
                let a = Adventure::new(seed, level);
                let rooms = &a.path.rooms;
                let marked = |room: usize| a.checkpoints.contains(&room);
                assert_eq!(rooms[a.checkpoints[0]].center, a.path.map.start);
                for l in &a.path.locks {
                    let after = a.path.passages[l.passage].to;
                    assert_eq!(marked(after), rooms[after].kind != RoomKind::End, "seed {seed}, level {level}");
                }
                let way = rooms.iter().filter(|r| r.kind != RoomKind::Side).count() - 1;
                for k in 0..way.saturating_sub(CHECKPOINT_EVERY - 1) {
                    assert!((k..k + CHECKPOINT_EVERY).any(marked), "seed {seed}, level {level}: none from {k}");
                }
            }
        }
    }

    #[test]
    fn the_player_comes_back_at_the_last_checkpoint_and_doors_stay_open() {
        let mut a = Adventure::new(3, 7);
        let [first, second] = [1, 2].map(|k| a.path.rooms[a.checkpoints[k]].center);
        assert_eq!(go(&mut a, second).checkpoint, Some(2));
        // Going back to an earlier one changes nothing.
        assert_eq!(go(&mut a, first).checkpoint, None);
        // The first door opens, by its triggers.
        let lock = a.path.locks[0].clone();
        for t in &lock.triggers {
            a.arena.put_player(t.from);
            let color = |k: usize| (t.color - a.arena.player().cannons()[k].wavelength()).abs() < 0.1;
            let both = !color(0) && !color(1);
            let input = Input {
                fire: [both || color(0), both || color(1)],
                aim: (t.at.0 - t.from.0, t.at.1 - t.from.1),
                ..Input::default()
            };
            assert!((0..1000).any(|_| !a.step(input).0.triggered.is_empty()), "{t:?}");
        }
        assert_eq!(a.doors().0, 1);
        a.arena.wound_player(PLAYER_HULL);
        let back = (0..RESPAWN_PAUSE + 1).filter(|_| a.step(Input::default()).1.came_back).count();
        assert_eq!(back, 1);
        let p = a.arena.player();
        assert_eq!(((p.x, p.y), p.hull(), a.doors().0), (second, PLAYER_HULL, 1));
        let gate = a.path.passages[lock.passage].gate;
        assert!(!a.arena.is_wall((gate.0 + gate.2) / 2, (gate.1 + gate.3) / 2), "the door closed again");
        // It can still fly and fire.
        let events = a.step(Input { fire: [true, true], move_dir: (1.0, 0.0), ..Input::default() }).0;
        assert_eq!(events.fired.len(), 2);
    }

    #[test]
    fn the_last_room_completes_the_level_once() {
        let mut a = Adventure::new(1, 1);
        assert!(!a.is_completed());
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
        assert!(go(&mut a, end).completed && a.is_completed());
        assert!(!a.step(Input::default()).1.completed);
    }

    #[test]
    fn coming_back_never_costs_hull_points() {
        let mut a = Adventure::new(1, 1);
        a.add_hull(5);
        a.come_back();
        assert_eq!(a.arena.player().hull(), PLAYER_HULL + 5);
    }

    #[test]
    fn a_checkpoint_cannot_be_flown_past() {
        // From the way in to the way out of its room, cutting the corner: it
        // counts from anywhere in the room.
        let mut a = Adventure::new(3, 15);
        for k in 1..a.checkpoints.len() {
            let room = a.path.rooms[a.checkpoints[k]];
            let (x0, y0, x1, y1) = room.bounds;
            let far = |p: (f32, f32)| (p.0 - room.center.0).hypot(p.1 - room.center.1);
            // The free place of the room farthest from its center.
            let places = (x0 + 4..x1 - 4).step_by(6).flat_map(|x| (y0 + 4..y1 - 4).step_by(6).map(move |y| (x, y)));
            let places = places.map(|(x, y)| (x as f32, y as f32)).filter(|&p| a.arena.fits(p.0, p.1));
            let edge = places.max_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap();
            assert!(far(edge) > 60.0, "{room:?}");
            assert_eq!(go(&mut a, edge).checkpoint, Some(k), "{edge:?} in {room:?}");
        }
    }

    #[test]
    fn a_boss_waits_at_the_end_of_its_level_facing_the_way_in() {
        for (level, kind) in (1..=LEVELS).filter_map(|l| boss_of(l).map(|k| (l, k))) {
            for seed in 0..60 {
                let a = Adventure::new(seed, level);
                let boss = a.arena.boss().unwrap_or_else(|| panic!("seed {seed}, level {level}: no room for {kind:?}"));
                assert!(!boss.is_awake());
                // In front of it, room to fly.
                let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap();
                let there = boss.every_part().map(|i| &a.arena.structures()[i]).filter(|s| !s.is_broken());
                let boxes = there.map(|s| s.bounds());
                let b = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap();
                let front = match boss.facing() {
                    Side::Left => b.0 - end.bounds.0,
                    Side::Right => end.bounds.2 - b.2,
                    Side::Top => b.1 - end.bounds.1,
                    Side::Bottom => end.bounds.3 - b.3,
                };
                // Planted in the middle: room all around it.
                let enough = if kind.is_planted() { 20 } else { 70 };
                assert!(front >= enough, "seed {seed}, level {level}: {front} cells in front");
            }
        }
    }

    /// The level with Carcinos, the player in front of it.
    fn facing_carcinos(seed: u64) -> (Adventure, (f32, f32)) {
        facing_boss(seed, 2)
    }

    /// The levels that have a boss.
    fn levels_with_a_boss() -> impl Iterator<Item = u32> {
        (1..=LEVELS).filter(|&l| boss_of(l).is_some())
    }

    /// This level, the player in front of its boss.
    fn facing_boss(seed: u64, level: u32) -> (Adventure, (f32, f32)) {
        let mut a = Adventure::new(seed, level);
        assert!(a.go_to_boss());
        let out = outward(a.arena.boss().unwrap().facing());
        (a, out)
    }

    #[test]
    fn a_boss_loses_its_limbs_then_its_plate_then_the_fight() {
        // Those that have a plate.
        [2, 4, 6].into_iter().for_each(loses_in_order);
    }

    /// Puts the player where the part of Ammout of this color shows: her jaws
    /// from the front, her mane from a side, her belly from behind.
    fn go_round(a: &mut Adventure, color: f32) {
        let boss = a.arena.boss().unwrap();
        let ((x, y), (w, h)) = (boss.corner, boss.kind().size(boss.facing()));
        let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
        let (ox, oy) = outward(boss.facing());
        let ways = match SHOT_LEVELS.iter().position(|&l| l == color) {
            Some(1) => [(ox, oy); 2],
            Some(2) => [(oy, ox), (-oy, -ox)],
            _ => [(-ox, -oy); 2],
        };
        let places = (62..100).flat_map(|far| ways.map(|(dx, dy)| (cx + dx * far as f32, cy + dy * far as f32)));
        if let Some(at) = places.into_iter().find(|&(x, y)| a.arena.fits(x, y)) {
            a.arena.move_player_to(at);
        }
    }

    fn loses_in_order(level: u32) {
        let (mut a, _) = facing_boss(1, level);
        let from = (a.arena.player().x, a.arena.player().y);
        let standing = |a: &Adventure, role| {
            let boss = a.arena.boss().unwrap();
            boss.parts(role).filter(|&i| !a.arena.structures()[i].is_broken()).count()
        };
        // Worn already: the order is what counts here.
        for role in [Role::Limb, Role::Core] {
            let parts: Vec<usize> = a.arena.boss().unwrap().parts(role).collect();
            parts.into_iter().for_each(|i| a.arena.wound_structure(i, 0.8));
        }
        // Aims at a part, with the color that breaks it.
        let mut stages = vec![(2, 1, 1)];
        for _ in 0..180 * 120 {
            let boss = a.arena.boss().unwrap();
            let target =
                boss.parts(Role::Limb).chain(boss.parts(Role::Core)).find(|&i| !a.arena.structures()[i].is_broken());
            let Some(i) = target else { break };
            let color = a.arena.structures()[i].color().unwrap();
            if a.arena.boss().unwrap().kind() == BossKind::Ammout {
                go_round(&mut a, color);
            }
            let (x, y) = a.arena.structures()[i].center();
            let p = a.arena.player();
            let fire = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
            let input = Input { fire, aim: (x - p.x, y - p.y), ..Input::default() };
            let (_, progress) = a.step(input);
            let stage = (standing(&a, Role::Limb), standing(&a, Role::Plate), standing(&a, Role::Core));
            if stages.last() != Some(&stage) {
                stages.push(stage);
            }
            if progress.completed {
                break;
            }
            // Nobody dodges here: kept alive, and in the room.
            a.arena.add_hull(1);
            if !a.arena.in_the_lair() {
                a.arena.move_player_to(from);
            }
        }
        assert_eq!(stages, [(2, 1, 1), (1, 1, 1), (0, 0, 1), (0, 0, 0)], "level {level}");
        assert!(a.is_completed() && a.arena.boss().unwrap().is_beaten());
        assert_eq!(standing(&a, Role::Armor), 0, "all of it is gone");
    }

    #[test]
    fn a_strike_wounds_throws_and_death_heals_the_boss() {
        let (mut a, out) = facing_carcinos(2);
        let hull = a.arena.player().hull();
        let struck = (0..180 * 30).find(|_| a.step(Input::default()).0.hit).expect("never struck");
        assert!(struck > 180, "without a warning");
        assert_eq!(a.arena.player().hull(), hull - 1);
        let v = a.arena.player().velocity();
        assert!(v.0 * out.0 + v.1 * out.1 > 1.0, "thrown the wrong way: {v:?}");
        // Wounded, the boss is whole again once the player is back.
        let claw = a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
        a.arena.wound_structure(claw, 0.5);
        assert!(a.arena.structures()[claw].damage() > 0.4);
        let before =
            a.arena.boss().unwrap().parts(Role::Limb).map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>();
        // It mends while the player is out of its room.
        let boss_room = a.arena.player();
        let inside = (boss_room.x, boss_room.y);
        let start = a.path.map.start;
        a.arena.move_player_to(start);
        (0..180).for_each(|_| drop(a.step(Input::default())));
        assert!((0.3..0.42).contains(&a.arena.structures()[claw].damage()), "a tenth in a second");
        a.arena.move_player_to(inside);
        a.come_back();
        assert_eq!(a.arena.structures()[claw].damage(), 0.0);
        assert!(!a.arena.boss().unwrap().is_awake());
        let after =
            a.arena.boss().unwrap().parts(Role::Limb).map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>();
        assert_ne!(before, after, "it went back to its place");
    }

    #[test]
    fn nobody_hides_from_a_boss_in_a_niche_of_its_room() {
        // On the sides the way in does not come from, wherever the player can
        // be is in its room.
        for (level, seed) in levels_with_a_boss().flat_map(|l| (0..15).map(move |s| (l, s))) {
            let mut a = Adventure::new(seed, level);
            let facing = a.arena.boss().unwrap().facing();
            let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            // Flown to from the middle of the room, never through the way in.
            let start = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
            let mut todo = vec![(start.0 as usize, start.1 as usize)];
            let mut seen = std::collections::BTreeSet::new();
            while let Some((x, y)) = todo.pop() {
                let way_in = match facing {
                    Side::Left => x < left,
                    Side::Right => x >= right,
                    Side::Top => y < top,
                    Side::Bottom => y >= bottom,
                };
                // The boss asleep there is no wall.
                let on_the_boss = (left..right).contains(&x) && (top..bottom).contains(&y);
                if way_in || !(on_the_boss || a.arena.fits(x as f32, y as f32)) || !seen.insert((x, y)) {
                    continue;
                }
                a.arena.move_player_to((x as f32, y as f32));
                assert!(a.arena.in_the_lair(), "level {level}, seed {seed}: ({x}, {y})");
                todo.extend([(x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)]);
            }
            assert!(seen.len() > 5000, "{} places", seen.len());
        }
    }

    #[test]
    fn a_boss_cannot_be_hurt_from_out_of_its_room() {
        // Blue held on it from the way in, for longer than its claws take.
        let mut a = Adventure::new(1, 4);
        a.go_to_boss();
        let facing = a.arena.boss().unwrap().facing();
        let (out_x, out_y) = outward(facing);
        let p = *a.arena.player();
        let outside = (1..60).map(|k| (p.x + out_x * k as f32, p.y + out_y * k as f32)).find(|&(x, y)| {
            a.arena.move_player_to((x, y));
            !a.arena.in_the_lair() && a.arena.fits(x, y)
        });
        a.arena.put_player(outside.expect("a way in"));
        for _ in 0..180 * 9 {
            let input = Input { fire: [true, false], aim: (-out_x, -out_y), ..Input::default() };
            let events = a.step(input).0;
            assert!(!events.boss_woke && events.broken.is_empty());
        }
        assert!(a.arena.boss().unwrap().parts(Role::Limb).all(|i| a.arena.structures()[i].damage() == 0.0));
    }

    #[test]
    fn a_boss_stays_whole_as_it_moves_and_never_walls_the_player_in() {
        // The player flies into it at random: parts keep together, walls go
        // with them, and the player is never in one.
        for (seed, level) in [(0, 2), (1, 4), (1, 6)] {
            let mut rng = crate::rng::Rng::new(seed);
            let mut a = Adventure::new(seed, level);
            a.go_to_boss();
            let places = |a: &Adventure| {
                let boss = a.arena.boss().unwrap();
                let parts = boss.every_part();
                parts.map(|i| a.arena.structures()[i].position()).collect::<Vec<_>>()
            };
            let (mut first, mut facing) = (places(&a), a.arena.boss().unwrap().facing());
            let mut dir = (0.0, 0.0);
            for t in 0..180 * 8 {
                if t % 60 == 0 {
                    dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
                }
                a.step(Input { move_dir: dir, ..Input::default() });
                a.arena.add_hull(1);
                let now = places(&a);
                if a.arena.boss().unwrap().facing() != facing {
                    // It turned: from now on, as it is now.
                    (first, facing) = (now.clone(), a.arena.boss().unwrap().facing());
                }
                let shift = |k: usize| (now[k].0 as i64 - first[k].0 as i64, now[k].1 as i64 - first[k].1 as i64);
                assert!((0..now.len()).all(|k| shift(k) == shift(0)), "seed {seed}, tick {t}: it came apart");
                let p = a.arena.player();
                assert!(a.arena.fits(p.x, p.y), "seed {seed}, tick {t}: the player is in a wall");
                if t % 90 == 0 {
                    let boss = a.arena.boss().unwrap();
                    let cells = boss.every_part().flat_map(|i| a.arena.structures()[i].cells());
                    assert!(cells.into_iter().all(|(x, y)| a.arena.is_wall(x, y)), "seed {seed}, tick {t}");
                }
            }
        }
    }

    #[test]
    fn a_boss_turns_to_the_player_instead_of_shutting_them_in() {
        for (seed, level) in [(0, 2), (0, 4), (1, 4), (1, 6), (1, 8), (1, 10)] {
            for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
                let mut a = Adventure::new(seed, level);
                a.go_to_boss();
                a.step(Input::default());
                let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap();
                // Next to it on that side, or in a corner between its legs.
                let boxes = |a: &Adventure| {
                    let boss = a.arena.boss().unwrap();
                    let parts = boss.every_part().map(|i| a.arena.structures()[i].bounds());
                    parts.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap()
                };
                let (x0, y0, x1, y1) = boxes(&a);
                let inside = |(x, y): (usize, usize)| {
                    (end.bounds.0..end.bounds.2).contains(&x) && (end.bounds.1..end.bounds.3).contains(&y)
                };
                let near = (x0.saturating_sub(12)..x1 + 12).step_by(3);
                let mut places: Vec<_> =
                    near.flat_map(|x| (y0.saturating_sub(12)..y1 + 12).step_by(3).map(move |y| (x, y))).collect();
                places.retain(|&(x, y)| inside((x, y)) && a.arena.fits(x as f32, y as f32));
                let far = |&(x, y): &(usize, usize)| match side {
                    Side::Left => x as i64,
                    Side::Right => -(x as i64),
                    Side::Top => y as i64,
                    Side::Bottom => -(y as i64),
                };
                let Some(&(x, y)) = places.iter().min_by_key(|p| far(p)) else { continue };
                a.arena.move_player_to((x as f32, y as f32));
                // The player waits there: it faces them within a few seconds.
                let front = |a: &Adventure| {
                    let ((x0, y0, x1, y1), p) = (boxes(a), a.arena.player());
                    match a.arena.boss().unwrap().facing() {
                        Side::Left => p.x < x0 as f32,
                        Side::Right => p.x > x1 as f32,
                        Side::Top => p.y < y0 as f32,
                        Side::Bottom => p.y > y1 as f32,
                    }
                };
                let faced = (0..180 * 8).find(|_| {
                    a.step(Input::default());
                    a.arena.add_hull(1);
                    front(&a)
                });
                assert!(faced.is_some(), "seed {seed}, from the {side:?} at ({x}, {y}): never faced");
            }
        }
    }

    #[test]
    fn a_boss_goes_home_when_the_player_leaves() {
        for seed in 0..4 {
            let (mut a, _) = facing_carcinos(seed);
            let places = |a: &Adventure| {
                let claws = a.arena.boss().unwrap().parts(Role::Limb);
                claws.map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>()
            };
            let home = (places(&a), a.arena.boss().unwrap().facing());
            // Struck out of the room, or out of it after a while.
            let moved = (0..180 * 6).filter(|_| {
                a.step(Input::default());
                places(&a) != home.0
            });
            assert!(moved.count() > 0, "seed {seed}: it never moved");
            a.arena.move_player_to(a.path.map.start);
            (0..180 * 12).for_each(|_| drop(a.step(Input::default())));
            assert_eq!((places(&a), a.arena.boss().unwrap().facing()), home, "seed {seed}");
        }
    }

    #[test]
    fn no_place_in_front_of_a_boss_is_safe_for_ever() {
        // Along each side wall of its room, and in the middle, some way in
        // front of it: struck within half a minute.
        for seed in [1, 8] {
            for across in [0.03, 0.5, 0.97] {
                let (mut a, out) = facing_carcinos(seed);
                a.step(Input::default());
                let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
                let claw = a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
                let (cx, cy) = a.arena.structures()[claw].center();
                let far = 70.0;
                let along = |lo: usize, hi: usize| lo as f32 + (hi - lo) as f32 * across;
                let mut at = if out.0 == 0.0 {
                    (along(left, right), cy + out.1 * far)
                } else {
                    (cx + out.0 * far, along(top, bottom))
                };
                // Off the rock.
                let room = middle_of((left, top, right, bottom));
                while !a.arena.fits(at.0, at.1) {
                    at = (at.0 + (room.0 - at.0) * 0.03, at.1 + (room.1 - at.1) * 0.03);
                }
                a.arena.move_player_to(at);
                let struck = (0..180 * 30).find(|_| {
                    let hit = a.step(Input::default()).0.hit;
                    a.arena.move_player_to(if hit { (a.arena.player().x, a.arena.player().y) } else { at });
                    hit
                });
                assert!(struck.is_some(), "seed {seed}, {across} across at {at:?}");
            }
        }
    }

    fn middle_of((x0, y0, x1, y1): Rect) -> (f32, f32) {
        ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
    }

    #[test]
    fn the_bonnacon_flees_and_fires_at_the_player() {
        let (mut a, _) = facing_boss(1, 4);
        let away = |a: &Adventure| {
            let core = a.arena.boss().unwrap().parts(Role::Core).next().unwrap();
            let ((x, y), p) = (a.arena.structures()[core].center(), a.arena.player());
            (x - p.x).hypot(y - p.y)
        };
        let (mut most, mut hits) = (0, 0);
        for _ in 0..180 * 12 {
            hits += a.step(Input::default()).0.hit as u32;
            most = most.max(a.arena.projectiles().len());
        }
        assert!(most == 5 && hits > 0, "{most} balls at once, {hits} hits on a still player");
        assert!(away(&a) > 80.0, "it lets the player come at {}", away(&a));
        // Dying clears what is in flight.
        a.come_back();
        assert!(a.arena.projectiles().is_empty());
    }

    #[test]
    fn a_boss_held_by_the_walls_gathers_no_speed() {
        // The player flies about it, in corners too: over any half second,
        // it never goes faster than its own pace.
        let (mut a, _) = facing_boss(1, 4);
        let mut rng = crate::rng::Rng::new(5);
        let (mut dir, mut places) = ((0.0, 0.0), Vec::new());
        for t in 0..180 * 25 {
            if t % 80 == 0 {
                dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            }
            a.step(Input { move_dir: dir, ..Input::default() });
            a.arena.add_hull(1);
            let boss = a.arena.boss().unwrap();
            // A turn moves its corner: not a step.
            places.push(a.arena.in_the_lair().then_some((boss.facing(), boss.corner)));
        }
        let fastest = BONNACON_SPEED.max(BOSS_SPEED * BOSS_HURRY);
        for pair in places.windows(91) {
            let (Some((f0, a)), Some((f1, b))) = (pair[0], pair[90]) else { continue };
            if pair.iter().all(|p| p.is_some_and(|p| p.0 == f0)) && f0 == f1 {
                let gone = a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
                assert!(gone as f32 <= fastest * 90.0 * 1.3, "{gone} cells in half a second");
            }
        }
    }

    #[test]
    fn the_bonnacon_trots_even_with_its_back_to_the_wall() {
        // The player near its rump, which it cannot flee: it still moves
        // aside.
        let (mut a, out) = facing_boss(1, 4);
        let core = a.arena.boss().unwrap().parts(Role::Core).next().unwrap();
        let (x, y) = a.arena.structures()[core].center();
        let near = (x + out.0 * 75.0, y + out.1 * 75.0);
        let mut moved = 0;
        for _ in 0..180 * 8 {
            a.arena.move_player_to(near);
            let before = a.arena.boss().unwrap().corner;
            a.step(Input::default());
            a.arena.add_hull(1);
            moved += (a.arena.boss().unwrap().corner != before) as u32;
        }
        assert!(moved > 60, "{moved} steps in 8 seconds");
    }

    #[test]
    fn a_boss_does_not_let_the_player_lean_on_it() {
        // Kept against its flank: shoved off within a few seconds.
        for level in levels_with_a_boss() {
            let (mut a, _) = facing_boss(1, level);
            a.step(Input::default());
            let (x, y) = a.arena.boss().unwrap().corner;
            let (w, h) = a.arena.boss().unwrap().kind().size(a.arena.boss().unwrap().facing());
            let sides = [(x as f32 - 4.0, y as f32 + h as f32 / 2.0), (x as f32 + w as f32 / 2.0, y as f32 - 4.0)];
            let facing = a.arena.boss().unwrap().facing();
            let at = if matches!(facing, Side::Top | Side::Bottom) { sides[0] } else { sides[1] };
            if !a.arena.fits(at.0, at.1) {
                continue;
            }
            a.arena.move_player_to(at);
            // The Eagle first ends its gust, then flies off.
            let seconds = if level == 10 { 8 } else { 4 };
            let shoved = (0..180 * seconds).any(|_| {
                a.step(Input::default());
                let v = a.arena.player().velocity();
                v.0.hypot(v.1) > 1.5 || a.arena.boss().unwrap().facing() != facing
            });
            assert!(shoved, "level {level}");
        }
    }

    /// The jaws and the mane of Ammout, by number.
    fn jaws_and_mane(a: &Adventure) -> [usize; 2] {
        let limb = |level: usize| {
            let color = Some(SHOT_LEVELS[level]);
            a.arena.boss().unwrap().parts(Role::Limb).find(|&i| a.arena.structures()[i].color() == color).unwrap()
        };
        [limb(1), limb(2)]
    }

    #[test]
    fn ammout_heals_the_limb_that_is_too_hurt() {
        let (mut a, _) = facing_boss(1, 6);
        a.step(Input::default());
        let [jaws, mane] = jaws_and_mane(&a);
        let hurt = |a: &Adventure, i: usize| a.arena.structures()[i].damage();
        // A little more hurt: it stays so. Much more: it heals, down to
        // where it stops mattering.
        a.arena.wound_structure(jaws, 0.2);
        (0..180).for_each(|_| drop(a.step(Input::default())));
        assert!((hurt(&a, jaws) - 0.2).abs() < 1e-3 && a.arena.scales().is_some_and(|l| (-1.0..0.0).contains(&l)));
        a.arena.wound_structure(jaws, 0.4);
        (0..180).for_each(|_| drop(a.step(Input::default())));
        assert!((0.45..0.5).contains(&hurt(&a, jaws)), "{}", hurt(&a, jaws));
        // Balanced again by hurting the other one: it heals no more.
        a.arena.wound_structure(mane, 0.4);
        let before = hurt(&a, jaws);
        (0..90).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(hurt(&a, jaws), before);
    }

    /// A tick with the player held there, alive, whatever hits them.
    fn stay(a: &mut Adventure, at: (f32, f32)) {
        a.step(Input::default());
        a.arena.add_hull(1);
        if !a.arena.in_the_lair() {
            a.arena.move_player_to(at);
        }
    }

    #[test]
    fn a_limb_of_ammout_broken_alone_grows_back() {
        let (mut a, _) = facing_boss(1, 6);
        a.step(Input::default());
        let [jaws, mane] = jaws_and_mane(&a);
        a.arena.break_part(jaws);
        a.step(Input::default());
        let trims = || a.arena.boss().unwrap().hanging_on(ammout::JAWS);
        assert!(trims().all(|i| a.arena.structures()[i].is_broken()), "the teeth go with the jaws");
        let at = (a.arena.player().x, a.arena.player().y);
        let back = (0..180 * 20).find(|_| {
            stay(&mut a, at);
            !a.arena.structures()[jaws].is_broken()
        });
        assert!(back.is_some_and(|t| t > 180 * 10), "{back:?}");
        // In its place, with the others: all apart, all walls.
        let boss = a.arena.boss().unwrap();
        let cells: Vec<_> = boss.every_part().flat_map(|i| a.arena.structures()[i].cells()).collect();
        let mut once = cells.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), cells.len(), "parts on one another");
        assert!(cells.iter().all(|&(x, y)| a.arena.is_wall(x, y)));
        // Both broken: they stay so, and the plate falls.
        a.arena.break_part(jaws);
        a.arena.break_part(mane);
        (0..180 * 14).for_each(|_| stay(&mut a, at));
        let boss = a.arena.boss().unwrap();
        let broken = |role| boss.parts(role).all(|i| a.arena.structures()[i].is_broken());
        assert!(broken(Role::Limb) && broken(Role::Plate) && !broken(Role::Core));
    }

    #[test]
    fn a_wall_stuns_ammout() {
        let (mut a, _) = facing_boss(1, 6);
        let mut stunned = 0;
        let at = (a.arena.player().x, a.arena.player().y);
        for _ in 0..180 * 15 {
            stay(&mut a, at);
            stunned += a.arena.boss().unwrap().is_stunned() as u32;
        }
        assert!(stunned > 300, "stunned {stunned} ticks in 15 seconds");
    }

    #[test]
    fn ammout_cannot_be_rushed_by_one_limb() {
        // Her jaws fired at from the front, alone, for long: they never break.
        let (mut a, _) = facing_boss(1, 6);
        a.step(Input::default());
        let [jaws, _] = jaws_and_mane(&a);
        let mut most = 0.0f32;
        for _ in 0..180 * 20 {
            go_round(&mut a, SHOT_LEVELS[1]);
            let ((x, y), p) = (a.arena.structures()[jaws].center(), a.arena.player());
            let input = Input { fire: [true, true], aim: (x - p.x, y - p.y), ..Input::default() };
            a.step(input);
            a.arena.add_hull(1);
            most = most.max(a.arena.structures()[jaws].damage());
        }
        assert!((0.2..0.4).contains(&most), "{most}");
    }

    /// The point so far before the core of the boss, and so far aside.
    fn before_the_core(a: &Adventure, far: f32, aside: f32) -> (f32, f32) {
        let boss = a.arena.boss().unwrap();
        let (x, y) = a.arena.structures()[boss.parts(Role::Core).next().unwrap()].center();
        let (ox, oy) = outward(boss.facing());
        (x + ox * far + oy * aside, y + oy * far + ox * aside)
    }

    /// The parts of the boss of this name, by number.
    fn named(a: &Adventure, name: &'static str) -> Vec<usize> {
        a.arena.boss().unwrap().named(name).collect()
    }

    /// The Ghost Net awake, the player far enough in its mouth.
    fn in_the_net(seed: u64) -> Adventure {
        let (mut a, _) = facing_boss(seed, 8);
        a.step(Input::default());
        // It opens to who comes.
        for _ in 0..180 {
            let at = before_the_core(&a, 110.0, 0.0);
            a.arena.move_player_to(at);
            a.step(Input::default());
        }
        let at = before_the_core(&a, 45.0, 0.0);
        assert!(a.arena.fits(at.0, at.1));
        a.arena.move_player_to(at);
        a
    }

    #[test]
    fn the_net_shuts_on_who_stays_in_its_mouth_not_on_who_leaves() {
        let mut a = in_the_net(1);
        let bitten = (0..180 * 6).find(|_| a.step(Input::default()).0.hit).expect("never bitten");
        assert!((180 * 2..180 * 5).contains(&bitten), "after {bitten} ticks");
        // Leaving once it begins to shut, flying: not a scratch, however slow
        // the mesh makes them.
        let mut a = in_the_net(1);
        (0..190).for_each(|_| assert!(!a.step(Input::default()).0.hit));
        let (ox, oy) = outward(a.arena.boss().unwrap().facing());
        let out = |a: &Adventure| {
            let (x, y) = before_the_core(a, 80.0, 0.0);
            (a.arena.player().x - x) * ox + (a.arena.player().y - y) * oy > 0.0
        };
        let left = (0..300).find(|_| {
            assert!(!a.step(Input { move_dir: (ox, oy), ..Input::default() }).0.hit, "bitten on the way out");
            out(&a)
        });
        assert!(left.is_some_and(|t| t > 40), "{left:?}: the mesh slows them");
    }

    #[test]
    fn nobody_beats_the_net_standing_at_its_lips() {
        // Kept there or just before, firing red at the bag: hit all the same.
        for far in [68.0, 74.0, 80.0, 90.0] {
            let mut a = in_the_net(2);
            let mut hits = 0;
            for _ in 0..180 * 20 {
                let at = before_the_core(&a, far, 0.0);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
                let (bag, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
                let input = Input { fire: [false, true], aim: (bag.0 - p.x, bag.1 - p.y), ..Input::default() };
                hits += a.step(input).0.hit as u32;
                a.arena.add_hull(1);
            }
            assert!(hits >= 2, "{far} cells before the bag: {hits} hits in 20 seconds");
        }
    }

    #[test]
    fn the_net_hits_who_stands_still_before_a_mouth_that_hangs_open() {
        for seed in 1..4 {
            let mut a = in_the_net(seed);
            named(&a, "left floats").into_iter().for_each(|i| a.arena.break_part(i));
            let at = before_the_core(&a, 100.0, 0.0);
            a.arena.move_player_to(at);
            let mut hits = 0;
            for _ in 0..180 * 20 {
                hits += a.step(Input::default()).0.hit as u32;
                a.arena.add_hull(1);
            }
            assert!(hits >= 3, "seed {seed}: {hits} hits in 20 seconds");
        }
    }

    #[test]
    fn the_net_leaves_a_way_out_of_the_corners() {
        // The player pressed in a corner of the room for twenty seconds: at any
        // time, a way from there to the free ground of the room.
        for seed in [1, 3] {
            for (across, along) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let (mut a, _) = facing_boss(seed, 8);
                a.step(Input::default());
                let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
                let dir = (across * 2.0 - 1.0, along * 2.0 - 1.0);
                for t in 0..180 * 20 {
                    a.step(Input { move_dir: dir, ..Input::default() });
                    a.arena.add_hull(1);
                    if t % 360 != 0 || t == 0 || !a.arena.in_the_lair() {
                        continue;
                    }
                    // Everywhere they can fly to.
                    let p = a.arena.player();
                    let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
                    while let Some((x, y)) = todo.pop() {
                        let (px, py) = (p.x + x as f32, p.y + y as f32);
                        let inside = (left as f32 - 12.0..right as f32 + 12.0).contains(&px)
                            && (top as f32 - 12.0..bottom as f32 + 12.0).contains(&py);
                        if inside && a.arena.fits(px, py) && seen.insert((x, y)) {
                            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                        }
                    }
                    let room = (right - left) * (bottom - top);
                    assert!(seen.len() > room / 6, "seed {seed}, {dir:?}, tick {t}: shut in {} cells", seen.len());
                }
            }
        }
    }

    #[test]
    fn a_wing_without_its_floats_never_shuts() {
        let mut a = in_the_net(1);
        named(&a, "left floats").into_iter().for_each(|i| a.arena.break_part(i));
        for t in 0..180 * 12 {
            a.step(Input::default());
            // Kept there; what it spits can still hit.
            let at = before_the_core(&a, 45.0, 0.0);
            a.arena.move_player_to(at);
            a.arena.add_hull(1);
            let open = before_the_core(&a, 70.0, 0.0);
            assert!(a.arena.fits(open.0, open.1), "tick {t}: shut");
        }
    }

    #[test]
    fn a_wing_takes_its_floats_with_it_and_the_net_whirls() {
        let (mut a, _) = facing_boss(1, 8);
        a.step(Input::default());
        a.arena.break_part(named(&a, "left wing")[0]);
        let at = (a.arena.player().x, a.arena.player().y);
        stay(&mut a, at);
        let gone = |a: &Adventure, name| named(a, name).iter().all(|&i| a.arena.structures()[i].is_broken());
        assert!(gone(&a, "left floats") && gone(&a, "left ropes") && !gone(&a, "right floats"));
        let (mut most, mut faced) = (0, Vec::new());
        for _ in 0..180 * 12 {
            stay(&mut a, at);
            most = most.max(a.arena.projectiles().len());
            let facing = a.arena.boss().unwrap().facing();
            if !faced.contains(&facing) {
                faced.push(facing);
            }
        }
        assert!(most >= NET_RING - 2 && faced.len() == 4, "{most} at once, faced {faced:?}");
    }

    #[test]
    fn the_bag_of_the_net_is_sheltered_from_afar() {
        // Red held on it from so far, for ten seconds: what it does.
        let hurt = |far: f32| {
            let (mut a, _) = facing_boss(1, 8);
            a.step(Input::default());
            let bag = named(&a, "bag")[0];
            for _ in 0..180 * 10 {
                let at = before_the_core(&a, far, 0.0);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
                let ((x, y), p) = (a.arena.structures()[bag].center(), a.arena.player());
                a.step(Input { fire: [false, true], aim: (x - p.x, y - p.y), ..Input::default() });
                a.arena.add_hull(1);
            }
            a.arena.structures()[bag].damage()
        };
        let (near, far) = (hurt(55.0), hurt(130.0));
        assert!(near > 0.2 && far < near / 3.0, "near {near}, far {far}");
    }

    #[test]
    fn the_wings_of_the_net_never_wall_the_player_in() {
        // Flown about in it at random: its parts never overlap, its cells are
        // walls, and the player is in none.
        for seed in 1..3 {
            let mut a = in_the_net(seed);
            let mut rng = crate::rng::Rng::new(seed);
            let mut dir = (0.0, 0.0);
            for t in 0..180 * 20 {
                if t % 50 == 0 {
                    dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
                }
                if t % 700 == 0 {
                    let at = before_the_core(&a, 45.0, 0.0);
                    if a.arena.fits(at.0, at.1) {
                        a.arena.move_player_to(at);
                    }
                }
                a.step(Input { move_dir: dir, ..Input::default() });
                a.arena.add_hull(1);
                let p = a.arena.player();
                assert!(a.arena.fits(p.x, p.y), "seed {seed}, tick {t}: the player is in a wall");
                if t % 30 == 0 {
                    let boss = a.arena.boss().unwrap();
                    let mut cells: Vec<_> = boss.every_part().flat_map(|i| a.arena.structures()[i].cells()).collect();
                    assert!(cells.iter().all(|&(x, y)| a.arena.is_wall(x, y)), "seed {seed}, tick {t}");
                    let all = cells.len();
                    cells.sort_unstable();
                    cells.dedup();
                    assert_eq!(cells.len(), all, "seed {seed}, tick {t}: parts on one another");
                }
            }
        }
    }

    /// The Eagle awake, the player before it, and the way it faces.
    fn before_the_eagle(seed: u64) -> (Adventure, (f32, f32)) {
        let (mut a, out) = facing_boss(seed, 10);
        a.step(Input::default());
        (a, out)
    }

    /// The same, about to beat its wings.
    fn before_the_gust(seed: u64) -> (Adventure, (f32, f32)) {
        let (mut a, _) = before_the_eagle(seed);
        let at = (a.arena.player().x, a.arena.player().y);
        let warned = (0..180 * 30).any(|_| {
            stay(&mut a, at);
            is_doing(&a, |act| matches!(act, eagle::Act::Warning { .. }))
        });
        assert!(warned, "seed {seed}: it never faces the player");
        let out = outward(a.arena.boss().unwrap().facing());
        (a, out)
    }

    fn is_doing(a: &Adventure, what: impl Fn(eagle::Act) -> bool) -> bool {
        matches!(a.arena.boss().unwrap().mood(), Mood::Fighting(boss::Act::Eagle(act)) if what(act))
    }

    #[test]
    fn a_blow_never_throws_the_player_out_of_the_fight() {
        // Hit again and again, standing where they came in.
        for level in levels_with_a_boss() {
            let (mut a, _) = facing_boss(1, level);
            a.step(Input::default());
            let mut hits = 0;
            for _ in 0..180 * 25 {
                hits += a.step(Input::default()).0.hit as u32;
                a.arena.add_hull(1);
                assert!(a.arena.in_the_lair(), "level {level}: out after {hits} hits");
            }
            assert!(hits > 0, "level {level}: never hit");
            // Nor with a key held across the way in, or toward the boss.
            for (across, along) in [(1.0, 0.0), (-1.0, 0.0), (0.0, -1.0), (1.0, -1.0)] {
                let (mut a, (ox, oy)) = facing_boss(1, level);
                a.step(Input::default());
                a.arena.throw_player((ox * 2.5, oy * 2.5));
                let dir = (oy * across + ox * along, ox * across + oy * along);
                for t in 0..180 {
                    a.step(Input { move_dir: dir, ..Input::default() });
                    assert!(a.arena.in_the_lair(), "level {level}, {dir:?}: out after {t} ticks");
                }
            }
        }
    }

    #[test]
    fn the_eagle_is_all_bone_from_the_front() {
        // Each color held on it from the front, until it flies off.
        for fire in [[true, false], [true, true], [false, true]] {
            let (mut a, _) = before_the_gust(1);
            while !is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. })) {
                let (at, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
                a.step(Input { fire, aim: (at.0 - p.x, at.1 - p.y), ..Input::default() });
            }
            let boss = a.arena.boss().unwrap();
            let hurt = boss.every_part().map(|i| a.arena.structures()[i].damage()).fold(0.0, f32::max);
            assert!(hurt < 0.06, "fired {fire:?}: {hurt}");
        }
    }

    #[test]
    fn the_body_of_the_eagle_is_out_of_reach_until_it_falls() {
        // Red held on it from behind, for five seconds.
        for fallen in [false, true] {
            let (mut a, _) = before_the_eagle(1);
            if fallen {
                let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
                limbs.into_iter().for_each(|i| a.arena.break_part(i));
            }
            let body = named(&a, "body")[0];
            for _ in 0..180 * 5 {
                let behind = before_the_core(&a, -70.0, 0.0);
                if a.arena.fits(behind.0, behind.1) {
                    a.arena.move_player_to(behind);
                }
                let (at, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
                a.step(Input { fire: [false, true], aim: (at.0 - p.x, at.1 - p.y), ..Input::default() });
                a.arena.add_hull(1);
            }
            let hurt = a.arena.structures()[body].damage();
            assert_eq!(hurt > 0.03, fallen, "fallen {fallen}: {hurt}");
            assert!(fallen || hurt == 0.0);
        }
    }

    #[test]
    fn the_gust_pushes_the_player_never_out_of_the_room() {
        for seed in 0..4 {
            let pushed = |tip: bool| {
                let (mut a, (ox, oy)) = before_the_gust(seed);
                if tip {
                    a.arena.break_part(named(&a, eagle::TIPS[0])[0]);
                }
                let near = before_the_core(&a, 75.0, 0.0);
                a.arena.move_player_to(near);
                let hull = a.arena.player().hull();
                let mut far = 0.0f32;
                while !is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. })) {
                    a.step(Input::default());
                    let p = a.arena.player();
                    // Not once hit by a feather: thrown.
                    if p.hull() == hull {
                        far = far.max((p.x - near.0) * ox + (p.y - near.1) * oy);
                    }
                    assert!(a.arena.in_the_lair(), "seed {seed}: blown out of the room");
                }
                far
            };
            let (whole, lame) = (pushed(false), pushed(true));
            assert!(whole > 10.0 && lame < whole, "seed {seed}: {whole} cells, {lame} without a tip");
        }
    }

    #[test]
    fn the_wings_of_the_fallen_eagle_push_and_its_beak_strikes() {
        // As it pecks: before its beak, and before the end of a wing.
        for (aside, struck) in [(0.0, true), (48.0, false), (-48.0, false)] {
            let (mut a, _) = before_the_eagle(1);
            let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
            limbs.into_iter().for_each(|i| a.arena.break_part(i));
            let near = |a: &Adventure, aside: f32| before_the_core(a, 80.0, aside);
            for _ in 0..180 * 20 {
                let at = near(&a, 0.0);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
                a.step(Input::default());
                if is_doing(&a, |act| matches!(act, eagle::Act::Pecking { .. })) {
                    break;
                }
            }
            let at = near(&a, aside);
            assert!(a.arena.fits(at.0, at.1), "no room there");
            a.arena.move_player_to(at);
            let mut hit = false;
            while is_doing(&a, |act| matches!(act, eagle::Act::Pecking { .. })) {
                hit |= a.step(Input::default()).0.hit;
            }
            assert_eq!(hit, struck, "{aside} cells aside");
        }
    }

    #[test]
    fn the_eagle_turns_its_back_in_flight() {
        for seed in 0..4 {
            let (mut a, _) = before_the_eagle(seed);
            let at = (a.arena.player().x, a.arena.player().y);
            let mut behind = 0;
            for _ in 0..180 * 25 {
                stay(&mut a, at);
                let (side, p) = (a.arena.boss().unwrap().facing(), a.arena.player());
                let (bag, (ox, oy)) = (before_the_core(&a, 0.0, 0.0), outward(side));
                behind += ((p.x - bag.0) * ox + (p.y - bag.1) * oy < 0.0) as u32;
            }
            assert!(behind > 180 * 3, "seed {seed}: its back shown {behind} ticks in 25 seconds");
        }
    }

    #[test]
    fn the_eagle_without_feathers_stays_on_the_ground_and_pecks() {
        let (mut a, _) = before_the_eagle(1);
        let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
        limbs.into_iter().for_each(|i| a.arena.break_part(i));
        let mut hits = 0;
        for t in 0..180 * 20 {
            // Back before its beak now and then, wherever it was thrown.
            let near = before_the_core(&a, 85.0, 0.0);
            if t % 360 == 0 && a.arena.fits(near.0, near.1) {
                a.arena.move_player_to(near);
            }
            hits += a.step(Input::default()).0.hit as u32;
            a.arena.add_hull(1);
            assert!(!is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. } | eagle::Act::Beating { .. })));
        }
        assert!(hits >= 3, "{hits} hits in 20 seconds");
    }

    /// The stone of the Sampo that grinds, by its number, if any.
    fn grinding(a: &Adventure) -> Option<usize> {
        match a.arena.boss().unwrap().mood() {
            Mood::Fighting(boss::Act::Sampo(sampo::Act::Grinding { stone, .. })) => Some(stone),
            _ => None,
        }
    }

    #[test]
    fn one_can_fly_all_round_a_boss_that_never_moves() {
        for (level, seed) in [12, 14, 16].into_iter().flat_map(|l| (0..25).map(move |s| (l, s))) {
            let mut a = Adventure::new(seed, level);
            assert!(a.go_to_boss(), "level {level}, seed {seed}");
            let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let boxes = a.arena.boss().unwrap().every_part().map(|i| a.arena.structures()[i].bounds());
            let b = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap();
            // Everywhere they can fly to in the room, from where they are.
            let p = a.arena.player();
            let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
            let (mut left, mut right, mut above, mut below) = (false, false, false, false);
            while let Some((i, j)) = todo.pop() {
                let (x, y) = (p.x + 2.0 * i as f32, p.y + 2.0 * j as f32);
                let inside = (end.0 as f32..end.2 as f32).contains(&x) && (end.1 as f32..end.3 as f32).contains(&y);
                if inside && a.arena.fits(x, y) && seen.insert((i, j)) {
                    left |= x < b.0 as f32;
                    right |= x > b.2 as f32;
                    above |= y < b.1 as f32;
                    below |= y > b.3 as f32;
                    todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
                }
            }
            assert!(left && right && above && below, "level {level}, seed {seed}: {left} {right} {above} {below}");
        }
    }

    #[test]
    fn a_millstone_is_only_hurt_while_it_grinds() {
        let (mut a, _) = facing_boss(1, 12);
        let stones = sampo::STONES.map(|s| named(&a, s)[0]);
        let hurt = |a: &Adventure| stones.map(|i| a.arena.structures()[i].damage());
        let mut before = hurt(&a);
        let mut ground = std::collections::BTreeSet::new();
        for t in 0..180 * 24 {
            // Beside each in turn, whichever grinds, with the color that breaks it.
            let aimed = (t / 200) % 3;
            let (x, y) = a.arena.structures()[stones[aimed]].center();
            let far = middle_of(a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds);
            let (dx, dy) = (x - far.0, y - far.1);
            let at = (x + dx * 0.9, y + dy * 0.9);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let was = grinding(&a);
            let p = a.arena.player();
            let input = Input { fire: [aimed != 2, aimed != 0], aim: (x - p.x, y - p.y), ..Input::default() };
            a.step(input);
            a.arena.add_hull(1);
            let now = hurt(&a);
            for k in (0..3).filter(|&k| now[k] > before[k]) {
                assert!(was == Some(k) || grinding(&a) == Some(k), "tick {t}: stone {k} hurt while {was:?} grinds");
                ground.insert(k);
            }
            before = now;
        }
        assert_eq!(ground.len(), 3, "each takes its turn: {ground:?}");
    }

    #[test]
    fn what_the_mill_throws_gets_clear_of_it() {
        // One stone left, the player here and there: what is thrown is still
        // there once it has gone a little way.
        for last in 0..3 {
            let (mut a, _) = facing_boss(1, 12);
            a.step(Input::default());
            let end = middle_of(a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds);
            for k in (0..3).filter(|&k| k != last) {
                let stone = named(&a, sampo::STONES[k])[0];
                a.arena.break_part(stone);
            }
            let (mut thrown, mut lost) = (0, 0);
            let mut before: Vec<crate::arena::Projectile> = Vec::new();
            for t in 0..180 * 14 {
                if t % 300 == 0 {
                    let angle = t as f32 * 0.37;
                    let at = (end.0 + 92.0 * angle.cos(), end.1 + 92.0 * angle.sin());
                    if a.arena.fits(at.0, at.1) {
                        a.arena.move_player_to(at);
                    }
                }
                a.step(Input::default());
                a.arena.add_hull(1);
                let now = a.arena.projectiles().to_vec();
                let p = a.arena.player();
                // Those that had just left, and are not there any more: but for
                // what struck the player.
                for old in before.iter().filter(|o| (1..10).contains(&o.age())) {
                    let (dx, dy) = old.velocity;
                    let next = (old.at.0 + dx, old.at.1 + dy);
                    let near = |at: (f32, f32), far: f32| (at.0 - next.0).hypot(at.1 - next.1) < far;
                    let goes_on = now.iter().any(|n| n.age() == old.age() + 1 && near(n.at, 1.0));
                    lost += (!goes_on && !near((p.x, p.y), 14.0)) as u32;
                }
                thrown += now.iter().filter(|n| n.age() == 1).count() as u32;
                before = now;
            }
            assert!(thrown > 15 && lost * 20 < thrown, "stone {last}: {lost} of {thrown} lost at once");
        }
    }

    #[test]
    fn the_last_millstone_never_stops_and_the_mill_falls_with_it() {
        let (mut a, _) = facing_boss(1, 12);
        let at = (a.arena.player().x, a.arena.player().y);
        a.step(Input::default());
        let stones = sampo::STONES.map(|s| named(&a, s)[0]);
        a.arena.break_part(stones[0]);
        a.arena.break_part(stones[2]);
        let mut idle = 0;
        for _ in 0..180 * 20 {
            stay(&mut a, at);
            idle += (grinding(&a) != Some(1)) as u32;
        }
        assert!(idle < 400, "{idle} ticks without grinding");
        assert!(!a.arena.boss().unwrap().is_beaten());
        a.arena.break_part(stones[1]);
        assert!(a.step(Input::default()).1.completed);
        assert!(a.arena.boss().unwrap().every_part().all(|i| a.arena.structures()[i].is_broken()));
    }

    #[test]
    fn a_bomb_takes_a_good_part_of_a_boss_and_a_boss_gives_one() {
        for level in levels_with_a_boss() {
            let (mut a, _) = facing_boss(1, level);
            a.step(Input::default());
            // Beside it, where its electricity goes all round.
            let at = before_the_core(&a, 75.0, 0.0);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let before = a.arena.bombs();
            a.step(Input { bomb: true, ..Input::default() });
            for _ in 0..180 * 2 {
                a.step(Input::default());
                a.arena.add_hull(1);
            }
            let boss = a.arena.boss().unwrap();
            let hurt = |i: usize| a.arena.structures()[i].damage();
            let parts: Vec<f32> = boss.parts(Role::Limb).chain(boss.parts(Role::Core)).map(hurt).collect();
            let most = parts.iter().copied().fold(0.0, f32::max);
            assert!((0.25..0.45).contains(&most), "level {level}: {parts:?}");
            assert_eq!(a.arena.bombs(), before - 1);
            // Beaten: one more.
            let cores: Vec<usize> = a.arena.boss().unwrap().parts(Role::Core).collect();
            for i in cores {
                if !a.arena.structures()[i].is_broken() {
                    a.arena.break_part(i);
                }
            }
            a.step(Input::default());
            assert!(a.arena.boss().unwrap().is_beaten());
            assert_eq!(a.arena.bombs(), before, "level {level}");
        }
    }

    #[test]
    fn a_bomb_sets_off_the_triggers_near_it_whatever_their_color() {
        let mut a = Adventure::new(3, 7);
        let t = a.path.locks[0].triggers[0];
        a.arena.put_player(t.from);
        a.step(Input { bomb: true, ..Input::default() });
        let on = (0..400).any(|_| a.step(Input::default()).0.triggered.contains(&t.trigger));
        assert!(on, "{t:?}");
    }

    #[test]
    fn coming_back_gives_no_bomb_back_and_stops_the_one_under_way() {
        let mut a = Adventure::new(1, 1);
        a.step(Input { bomb: true, ..Input::default() });
        assert!(a.arena.bomb().is_some());
        let left = a.arena.bombs();
        a.come_back();
        assert!(a.arena.bomb().is_none());
        assert_eq!(a.arena.bombs(), left);
    }

    /// The exchangers of the boss's room, by number.
    fn exchangers_of_the_lair(a: &Adventure) -> Vec<usize> {
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let inside =
            |(x, y): (f32, f32)| (end.0 as f32..end.2 as f32).contains(&x) && (end.1 as f32..end.3 as f32).contains(&y);
        let all = a.arena.structures().iter().enumerate();
        all.filter(|(_, s)| s.exchange().is_some() && inside(s.center())).map(|(i, _)| i).collect()
    }

    #[test]
    fn the_room_of_the_great_ear_has_its_two_exchangers() {
        for seed in 0..60 {
            let a = Adventure::new(seed, 14);
            let there = exchangers_of_the_lair(&a);
            assert_eq!(there.len(), 2, "seed {seed}");
            for i in there {
                let e = a.arena.structures()[i].exchange().unwrap();
                assert_eq!((e.input, e.output), (SHOT_LEVELS[2], VIOLET));
            }
        }
    }

    /// The Great Ear awake, the player 80 cells before its heart.
    fn before_the_great_ear(seed: u64) -> Adventure {
        let (mut a, _) = facing_boss(seed, 14);
        a.step(Input::default());
        let at = before_the_core(&a, 84.0, 0.0);
        assert!(a.arena.fits(at.0, at.1));
        a.arena.move_player_to(at);
        a
    }

    #[test]
    fn the_great_ear_strikes_where_a_shot_was_fired_from() {
        for moves in [false, true] {
            let mut a = before_the_great_ear(1);
            let from = (a.arena.player().x, a.arena.player().y);
            a.step(Input { fire: [true, false], ..Input::default() });
            let called: Vec<_> = a.arena.strikes().iter().map(|s| s.at).collect();
            assert_eq!(called.len(), 1);
            // From the head that fired.
            assert!((called[0].0 - from.0).hypot(called[0].1 - from.1) < 8.0);
            let (ox, oy) = outward(a.arena.boss().unwrap().facing());
            let mut hit = false;
            for _ in 0..200 {
                let move_dir = if moves { (oy, ox) } else { (0.0, 0.0) };
                hit |= a.step(Input { move_dir, ..Input::default() }).0.hit;
            }
            assert_eq!(hit, !moves, "moving: {moves}");
        }
    }

    #[test]
    fn going_round_the_great_ear_without_a_thought_is_no_shelter() {
        // Blue held, round and round at full speed: hit all the same.
        let mut hits = 0;
        for seed in 1..4 {
            let mut a = before_the_great_ear(seed);
            for _ in 0..180 * 15 {
                let (c, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
                let (dx, dy) = (p.x - c.0, p.y - c.1);
                let far = dx.hypot(dy).max(1.0);
                // Along the circle, and back to it.
                let back = (84.0 - far) * 0.05;
                let move_dir = (-dy / far + dx / far * back, dx / far + dy / far * back);
                hits +=
                    a.step(Input { move_dir, fire: [true, false], aim: (-dx, -dy), ..Input::default() }).0.hit as u32;
                a.arena.add_hull(1);
            }
        }
        assert!(hits >= 6, "{hits} hits in 45 seconds");
    }

    #[test]
    fn a_sensor_broken_makes_the_great_ear_deaf_to_its_color() {
        for (k, fire) in [(0, [true, false]), (1, [true, true]), (2, [false, true])] {
            for deaf in [false, true] {
                let mut a = before_the_great_ear(1);
                if deaf {
                    a.arena.break_part(named(&a, great_ear::SENSORS[k])[0]);
                }
                a.step(Input { fire, ..Input::default() });
                assert_eq!(a.arena.strikes().is_empty(), deaf, "color {k}, deaf: {deaf}");
                // Held, for under four seconds: the same, but for the first
                // shot of one cannon alone.
                for _ in 0..180 * 3 {
                    a.step(Input { fire, ..Input::default() });
                    a.arena.add_hull(1);
                }
                assert_eq!(a.arena.strikes().is_empty(), deaf, "color {k} held, deaf: {deaf}");
                a.come_back();
                assert!(a.arena.strikes().is_empty(), "struck after coming back");
            }
        }
    }

    #[test]
    fn the_great_ear_turns_to_a_noise_and_not_to_who_keeps_silent() {
        for fire in [false, true] {
            let mut a = before_the_great_ear(1);
            let facing = a.arena.boss().unwrap().facing();
            let behind = before_the_core(&a, -80.0, 0.0);
            assert!(a.arena.fits(behind.0, behind.1));
            a.arena.move_player_to(behind);
            // Under four seconds: then it would find them anyway.
            for _ in 0..180 * 3 {
                a.step(Input { fire: [fire, false], ..Input::default() });
                a.arena.add_hull(1);
                a.arena.move_player_to(behind);
            }
            assert_eq!(a.arena.boss().unwrap().facing() != facing, fire, "fired: {fire}");
            assert!(fire || a.arena.strikes().is_empty());
        }
    }

    #[test]
    fn violet_from_an_exchanger_reaches_the_heart_of_the_great_ear() {
        for seed in 0..6 {
            let mut a = before_the_great_ear(seed);
            for s in great_ear::SENSORS {
                a.arena.break_part(named(&a, s)[0]);
            }
            a.step(Input::default());
            let heart = named(&a, great_ear::COCHLEA)[0];
            for e in exchangers_of_the_lair(&a) {
                let before = a.arena.structures()[heart].damage();
                let (face, (x, y)) =
                    (a.arena.structures()[e].exchange().unwrap().face, a.arena.structures()[e].center());
                let (ox, oy) = outward(face);
                let at = (x + ox * 40.0, y + oy * 40.0);
                assert!(a.arena.fits(at.0, at.1), "seed {seed}: no room before the exchanger");
                // Red held on it, for five seconds.
                for _ in 0..180 * 5 {
                    a.arena.move_player_to(at);
                    a.step(Input { fire: [false, true], aim: (-ox, -oy), ..Input::default() });
                    a.arena.add_hull(1);
                }
                let hurt = a.arena.structures()[heart].damage() - before;
                assert!(hurt > 0.08, "seed {seed}, from the {face:?}: {hurt}");
            }
        }
    }

    /// Bakunawa awake, the player 95 cells from its moon.
    fn before_bakunawa(seed: u64) -> (Adventure, (f32, f32)) {
        let (mut a, _) = facing_boss(seed, 16);
        a.step(Input::default());
        let last = named(&a, bakunawa::LAST_MOON)[0];
        let moon = a.arena.structures()[last].center();
        (a, moon)
    }

    fn empty_its_belly(a: &mut Adventure) {
        for moon in bakunawa::MOONS {
            let i = named(a, moon)[0];
            a.arena.break_part(i);
        }
        a.step(Input::default());
    }

    #[test]
    fn the_ring_of_bakunawa_never_meets_the_rock_and_leaves_room_to_fly() {
        for seed in 0..40 {
            let (a, moon) = before_bakunawa(seed);
            let far = |i: usize| {
                let cells = a.arena.structures()[i].cells();
                cells.map(|(x, y)| (x as f32 + 0.5 - moon.0).hypot(y as f32 + 0.5 - moon.1)).collect::<Vec<_>>()
            };
            let parts: Vec<usize> = a.arena.boss().unwrap().every_part().collect();
            let ring = parts.iter().flat_map(|&i| far(i)).fold(0.0, f32::max);
            let others = (0..a.arena.structures().len()).filter(|i| !parts.contains(i));
            let rock = others.flat_map(far).fold(f32::MAX, f32::min);
            assert!(rock - ring > 2.0 * crate::arena::UNIT_RADIUS, "seed {seed}: ring {ring}, rock {rock}");
        }
    }

    #[test]
    fn bakunawa_turns_all_the_way_round_its_moon() {
        let (mut a, moon) = before_bakunawa(1);
        let throat = named(&a, bakunawa::THROAT)[0];
        let mut seen = [false; 8];
        for _ in 0..180 * 20 {
            a.step(Input::default());
            a.arena.add_hull(1);
            let (x, y) = a.arena.structures()[throat].center();
            let angle = (y - moon.1).atan2(x - moon.0).rem_euclid(std::f32::consts::TAU);
            seen[(angle / std::f32::consts::TAU * 8.0) as usize % 8] = true;
        }
        assert_eq!(seen, [true; 8]);
    }

    #[test]
    fn the_last_moon_is_whole_once_the_belly_of_bakunawa_is_empty() {
        let (mut a, _) = before_bakunawa(1);
        let full: Vec<usize> = bakunawa::FULL_MOON.iter().flat_map(|m| named(&a, m)).collect();
        assert!(full.iter().all(|&i| a.arena.structures()[i].is_broken()));
        empty_its_belly(&mut a);
        assert!(full.iter().all(|&i| !a.arena.structures()[i].is_broken()));
        assert!(named(&a, "body").iter().all(|&i| a.arena.structures()[i].is_broken()));
        assert!(!a.arena.boss().unwrap().is_beaten());
        // Dead, everything is as it was.
        a.come_back();
        assert!(full.iter().all(|&i| a.arena.structures()[i].is_broken()));
        assert!(bakunawa::MOONS.iter().all(|m| !a.arena.structures()[named(&a, m)[0]].is_broken()));
    }

    #[test]
    fn a_crescent_of_bakunawa_always_flies_at_the_player_even_over_its_moon() {
        let (mut a, moon) = before_bakunawa(1);
        empty_its_belly(&mut a);
        let throat = named(&a, bakunawa::THROAT)[0];
        let (mut spat, mut aimed) = (0, 0);
        for _ in 0..180 * 25 {
            // Across the moon from its mouth.
            let (x, y) = a.arena.structures()[throat].center();
            let far = (moon.0 - x).hypot(moon.1 - y);
            let at = (moon.0 + (moon.0 - x) / far * 70.0, moon.1 + (moon.1 - y) / far * 70.0);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let before = a.arena.projectiles().len();
            a.step(Input::default());
            a.arena.add_hull(1);
            if a.arena.projectiles().len() > before {
                spat += 1;
                let p = *a.arena.player();
                let at_player = |q: &&crate::arena::Projectile| {
                    let ((dx, dy), (vx, vy)) = ((p.x - q.at.0, p.y - q.at.1), q.velocity);
                    (dx * vx + dy * vy) / (dx.hypot(dy) * vx.hypot(vy)) > 0.95
                };
                aimed += a.arena.projectiles()[before..].iter().any(|q| at_player(&q)) as u32;
            }
        }
        assert!(spat >= 4 && aimed == spat, "{aimed} aimed out of {spat}");
    }

    #[test]
    fn who_slips_inside_the_ring_of_bakunawa_is_spat_out() {
        let (mut a, moon) = before_bakunawa(2);
        let way = (0..32).map(|k| k as f32 * 0.2).find_map(|angle: f32| {
            let at = (moon.0 + 27.0 * angle.cos(), moon.1 + 27.0 * angle.sin());
            a.arena.fits(at.0, at.1).then_some(at)
        });
        a.arena.move_player_to(way.expect("room inside the ring"));
        let hull = a.arena.player().hull();
        a.step(Input::default());
        let p = *a.arena.player();
        assert!((p.x - moon.0).hypot(p.y - moon.1) > 60.0);
        assert!(p.hull() < hull);
    }

    #[test]
    fn red_on_the_full_moon_beats_bakunawa_and_only_that() {
        for (cannon, seconds, beats) in [([false, true], 45, true), ([true, false], 15, false)] {
            let (mut a, _) = before_bakunawa(1);
            empty_its_belly(&mut a);
            let face = named(&a, bakunawa::FULL_MOON[1])[0];
            let throat = named(&a, bakunawa::THROAT)[0];
            let (x, y) = a.arena.structures()[face].center();
            let (dx, dy) = outward(a.arena.structures()[face].exchange().unwrap().face);
            let won = (0..180 * seconds).any(|_| {
                // The moon is a mirror: on one side when the head is on the other.
                let head = a.arena.structures()[throat].center();
                let side = if (head.0 - x) * -dy + (head.1 - y) * dx > 0.0 { -1.0 } else { 1.0 };
                let (out, aside) = (75.0, 45.0 * side);
                let at = (x + out * dx - aside * dy, y + out * dy + aside * dx);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
                a.arena.add_hull(1);
                let p = *a.arena.player();
                a.step(Input { fire: cannon, aim: (x - p.x, y - p.y), ..Input::default() }).1.completed
            });
            assert_eq!(won, beats, "{cannon:?}");
        }
    }

    #[test]
    fn standing_still_before_bakunawa_costs_dear() {
        for seed in 1..4 {
            let (mut a, _) = before_bakunawa(seed);
            let at = (a.arena.player().x, a.arena.player().y);
            let hits = (0..180 * 20).filter(|_| {
                a.arena.move_player_to(at);
                a.arena.add_hull(1);
                a.step(Input::default()).0.hit
            });
            let hits = hits.count();
            assert!(hits >= 3, "seed {seed}: {hits}");
        }
    }

    /// Humbaba awake, the player before him.
    fn before_humbaba(seed: u64) -> Adventure {
        let (mut a, _) = facing_boss(seed, 18);
        a.step(Input::default());
        a
    }

    fn break_named(a: &mut Adventure, names: &[&'static str]) {
        for name in names {
            let i = named(a, name)[0];
            a.arena.break_part(i);
        }
    }

    #[test]
    fn the_radiances_of_humbaba_light_up_a_pair_at_a_time() {
        let mut a = before_humbaba(1);
        let lit = |a: &Adventure| -> Vec<usize> {
            let boss = a.arena.boss().unwrap();
            boss.parts(Role::Limb).chain(boss.parts(Role::Core)).filter(|&i| !a.arena.is_sheltered(i)).collect()
        };
        for pair in humbaba::PAIRS {
            assert_eq!(lit(&a), pair.iter().flat_map(|n| named(&a, n)).collect::<Vec<_>>(), "{pair:?}");
            // The other one stays lit while it is alone.
            break_named(&mut a, &pair[..1]);
            assert!(lit(&a).contains(&named(&a, pair[1])[0]));
            break_named(&mut a, &pair[1..]);
        }
        assert_eq!(lit(&a), named(&a, humbaba::CROWN));
        // Then nothing, but while he roars.
        break_named(&mut a, &[humbaba::CROWN]);
        let mouth = named(&a, humbaba::MOUTH)[0];
        let (mut open, mut shut) = (0, 0);
        for _ in 0..180 * 20 {
            a.step(Input::default());
            a.arena.add_hull(1);
            let roars = named(&a, humbaba::JAW).iter().all(|&i| a.arena.structures()[i].is_broken());
            assert_eq!(!a.arena.is_sheltered(mouth), roars);
            if roars { open += 1 } else { shut += 1 }
        }
        assert!(open > 180 * 4 && shut > 180 * 4, "open {open}, shut {shut}");
    }

    #[test]
    fn a_trunk_falls_where_the_ground_showed_it_never_on_the_player() {
        for (trunk, radiance) in humbaba::TRUNKS {
            let mut a = before_humbaba(1);
            let i = named(&a, trunk)[0];
            assert!(a.arena.structures()[i].is_broken());
            let under = a.arena.structures()[i].center();
            break_named(&mut a, &[radiance]);
            a.arena.move_player_to(under);
            let mut hits = 0;
            for _ in 0..180 * 6 {
                hits += a.step(Input::default()).0.hit as u32;
                a.arena.add_hull(1);
                let p = *a.arena.player();
                assert!(a.arena.fits(p.x, p.y), "{trunk}: in a wall");
            }
            assert!(hits > 0, "{trunk}");
            assert!(!a.arena.structures()[i].is_broken(), "{trunk}");
            a.come_back();
            assert!(a.arena.structures()[i].is_broken(), "{trunk}");
        }
    }

    /// Every place the player can fly to in the boss's room from its door, 2 cells
    /// apart: who left and comes back.
    fn places_from_the_door(a: &Adventure) -> Vec<(f32, f32)> {
        let (number, end) = a.path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).unwrap();
        let (gate, end) = (a.path.passages.iter().find(|p| p.to == number).unwrap().gate, end.bounds);
        let at = middle_of(gate);
        assert!(a.arena.fits(at.0, at.1), "seed {}: the door is shut", a.seed);
        // In the room, or on the way from its door.
        let within = |v: f32, low: usize, high: usize| v > low as f32 - 40.0 && v < high as f32 + 40.0;
        let inside = |(x, y): (f32, f32)| {
            within(x, end.0.min(gate.0), end.2.max(gate.2)) && within(y, end.1.min(gate.1), end.3.max(gate.3))
        };
        let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
        let mut places = Vec::new();
        while let Some((i, j)) = todo.pop() {
            let place = (at.0 + 2.0 * i as f32, at.1 + 2.0 * j as f32);
            if inside(place) && a.arena.fits(place.0, place.1) && seen.insert((i, j)) {
                places.push(place);
                todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
            }
        }
        places
    }

    #[test]
    fn one_can_fly_to_every_trunk_of_humbaba() {
        for seed in 0..40 {
            let mut a = before_humbaba(seed);
            humbaba::PAIRS.iter().for_each(|pair| break_named(&mut a, pair));
            break_named(&mut a, &[humbaba::CROWN]);
            // Before the last trunk while they all fall.
            let before = |a: &Adventure, trunk: &'static str| {
                let s = &a.arena.structures()[named(a, trunk)[0]];
                let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
                (x + 26.0 * ox, y + 26.0 * oy)
            };
            for _ in 0..180 * 3 {
                let at = before(&a, humbaba::TRUNKS[2].0);
                a.arena.move_player_to(at);
                a.step(Input::default());
                a.arena.add_hull(1);
            }
            let places = places_from_the_door(&a);
            for (trunk, _) in humbaba::TRUNKS {
                let i = named(&a, trunk)[0];
                assert!(!a.arena.structures()[i].is_broken(), "seed {seed}: no {trunk}");
                let before = before(&a, trunk);
                let there = places.iter().any(|p| (p.0 - before.0).hypot(p.1 - before.1) < 3.0);
                assert!(there, "seed {seed}: no way to the {trunk}");
            }
        }
    }

    #[test]
    fn the_jaw_of_humbaba_never_shuts_on_the_player() {
        let mut a = before_humbaba(1);
        let jaw = named(&a, humbaba::JAW)[0];
        let mut bitten = 0;
        for _ in 0..180 * 25 {
            // In his mouth as soon as it opens.
            let s = &a.arena.structures()[jaw];
            let (x, y) = s.center();
            if s.is_broken() && a.arena.fits(x, y) {
                a.arena.move_player_to((x, y));
            }
            bitten += a.step(Input::default()).0.hit as u32;
            a.arena.add_hull(1);
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "in a wall");
        }
        assert!(bitten > 2, "{bitten}");
    }

    #[test]
    fn violet_from_the_trunks_beats_humbaba_and_nothing_else_does() {
        for (cannon, seconds, beats) in [([false, true], 60, true), ([true, false], 15, false)] {
            let mut a = before_humbaba(1);
            humbaba::PAIRS.iter().for_each(|pair| break_named(&mut a, pair));
            let won = (0..180 * seconds).any(|_| {
                let crown = named(&a, humbaba::CROWN)[0];
                let last = a.arena.structures()[crown].is_broken();
                let (trunk, target) = if last { (2, humbaba::MOUTH) } else { (1, humbaba::CROWN) };
                let trunk = &a.arena.structures()[named(&a, humbaba::TRUNKS[trunk].0)[0]];
                let target = a.arena.structures()[named(&a, target)[0]].center();
                // Where the trunk is a mirror from the player to it.
                let (x, y) = trunk.center();
                let (ox, oy) = outward(trunk.exchange().unwrap().face);
                let (far, aside) =
                    ((target.0 - x) * ox + (target.1 - y) * oy, (target.0 - x) * -oy + (target.1 - y) * ox);
                let (out, back) = (28.0, -aside * 28.0 / far);
                let at = (x + out * ox - back * oy, y + out * oy + back * ox);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
                a.arena.add_hull(1);
                let p = *a.arena.player();
                a.step(Input { fire: cannon, aim: (x - p.x, y - p.y), ..Input::default() }).1.completed
            });
            assert_eq!(won, beats, "{cannon:?}");
        }
    }

    #[test]
    fn standing_still_before_humbaba_costs_dear() {
        for seed in 1..4 {
            let mut a = before_humbaba(seed);
            let at = (a.arena.player().x, a.arena.player().y);
            let hits = (0..180 * 20).filter(|_| {
                a.arena.move_player_to(at);
                a.arena.add_hull(1);
                a.step(Input::default()).0.hit
            });
            let hits = hits.count();
            assert!(hits >= 3, "seed {seed}: {hits}");
        }
    }

    /// Ullikummi awake, the player before him.
    fn before_ullikummi(seed: u64) -> Adventure {
        let (mut a, _) = facing_boss(seed, 20);
        a.step(Input::default());
        a
    }

    #[test]
    fn the_stones_of_ullikummi_only_break_while_they_burn_from_his_fists_up() {
        let mut a = before_ullikummi(1);
        let at = (a.arena.player().x, a.arena.player().y);
        let burning = |a: &Adventure| -> Vec<&'static str> {
            let boss = a.arena.boss().unwrap();
            let names = ullikummi::STONES.into_iter().flatten().chain([ullikummi::SEAM]);
            names.filter(|n| boss.named(n).any(|i| !a.arena.is_sheltered(i))).collect()
        };
        for pair in ullikummi::STONES {
            let (mut hot, mut cold) = (0, 0);
            for _ in 0..180 * 14 {
                stay(&mut a, at);
                match burning(&a) {
                    b if b.is_empty() => cold += 1,
                    b => {
                        assert_eq!(b, pair);
                        hot += 1;
                    }
                }
            }
            assert!(hot > 180 * 6 && cold > 180 * 2, "hot {hot}, cold {cold}");
            for stone in pair {
                break_named(&mut a, &[stone]);
                stay(&mut a, at);
                // What it held falls, and nothing else.
                let boss = a.arena.boss().unwrap();
                for p in boss.parts.iter().filter(|p| p.hangs_on.is_some()) {
                    let held = !a.arena.structures()[named(&a, p.hangs_on.unwrap())[0]].is_broken();
                    assert_eq!(!a.arena.structures()[p.number].is_broken(), held, "{stone}: {:?}", p.hangs_on);
                }
            }
        }
        stay(&mut a, at);
        assert_eq!(burning(&a), [ullikummi::SEAM]);
        a.come_back();
        assert!(ullikummi::STONES.iter().flatten().all(|n| !a.arena.structures()[named(&a, n)[0]].is_broken()));
        assert!(named(&a, ullikummi::COLUMN).iter().all(|&i| a.arena.structures()[i].is_broken()));
        assert!(ullikummi::BLADES.iter().all(|n| a.arena.structures()[named(&a, n)[0]].is_broken()));
    }

    #[test]
    fn a_stone_of_ullikummi_that_hardens_is_mended_in_part() {
        let mut a = before_ullikummi(1);
        let at = (a.arena.player().x, a.arena.player().y);
        let fist = named(&a, ullikummi::STONES[0][0])[0];
        a.arena.wound_structure(fist, 0.8);
        let hurt = a.arena.structures()[fist].damage();
        while !a.arena.is_sheltered(fist) {
            stay(&mut a, at);
        }
        let left = a.arena.structures()[fist].damage();
        assert!(left < hurt - 0.2 && left > 0.2, "{hurt} then {left}");
    }

    #[test]
    fn a_column_rises_red_then_hardens_and_one_broken_grows_again() {
        let mut a = before_ullikummi(1);
        let at = (a.arena.player().x, a.arena.player().y);
        let columns = named(&a, ullikummi::COLUMN);
        let is = |a: &Adventure, i: usize| {
            let s = &a.arena.structures()[i];
            (!s.is_broken(), s.is_breakable())
        };
        for _ in 0..180 * 3 {
            stay(&mut a, at);
        }
        assert_eq!(is(&a, columns[0]), (true, true), "red");
        a.arena.break_part(columns[0]);
        for _ in 0..180 * 16 {
            stay(&mut a, at);
        }
        // The first place is taken again, and what was not broken is white.
        assert!(columns.iter().filter(|&&i| is(&a, i).0).count() >= 2);
        assert!(columns.iter().any(|&i| is(&a, i) == (true, false)), "one is hard");
        assert!(is(&a, columns[0]).0);
    }

    #[test]
    fn the_columns_of_ullikummi_never_shut_the_player_in() {
        for seed in 0..8 {
            let mut a = before_ullikummi(seed);
            let mut rng = Rng::new(seed);
            // Here and there while they rise, his arms gone half way.
            for t in 0..180 * 36 {
                if t % 200 == 0 {
                    let places = places_from_the_door(&a);
                    let (x, y) = places[rng.below(places.len())];
                    if a.arena.fits(x, y) {
                        a.arena.move_player_to((x, y));
                    }
                }
                if t == 180 * 16 {
                    ullikummi::STONES.iter().for_each(|pair| break_named(&mut a, pair));
                }
                a.step(Input::default());
                a.arena.add_hull(1);
                let p = *a.arena.player();
                assert!(a.arena.fits(p.x, p.y), "seed {seed}: in a wall");
            }
            let up = named(&a, ullikummi::COLUMN).iter().filter(|&&i| !a.arena.structures()[i].is_broken()).count();
            assert!(up >= 5, "seed {seed}: {up} columns");
            let places = places_from_the_door(&a);
            for name in ullikummi::BLADES {
                let s = &a.arena.structures()[named(&a, name)[0]];
                assert!(!s.is_broken(), "seed {seed}: no {name}");
                let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
                let there = places.iter().any(|p| (p.0 - x - 24.0 * ox).hypot(p.1 - y - 24.0 * oy) < 3.0);
                assert!(there, "seed {seed}: no way to the {name}");
            }
            let p = *a.arena.player();
            assert!(places.iter().any(|q| (q.0 - p.x).hypot(q.1 - p.y) < 6.0), "seed {seed}: shut in");
        }
    }

    #[test]
    fn violet_from_the_blade_cuts_the_feet_of_ullikummi_and_nothing_else_does() {
        for (cannon, seconds, beats) in [([false, true], 60, true), ([true, false], 15, false)] {
            let mut a = before_ullikummi(1);
            ullikummi::STONES.iter().for_each(|pair| break_named(&mut a, pair));
            let blade = named(&a, ullikummi::BLADES[0])[0];
            let s = &a.arena.structures()[blade];
            let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
            let at = (x + 24.0 * ox, y + 24.0 * oy);
            let won = (0..180 * seconds).any(|_| {
                a.arena.move_player_to(at);
                a.arena.add_hull(1);
                a.step(Input { fire: cannon, aim: (-ox, -oy), ..Input::default() }).1.completed
            });
            assert_eq!(won, beats, "{cannon:?}");
        }
    }

    #[test]
    fn going_round_ullikummi_without_a_thought_is_no_shelter() {
        let mut hits = 0;
        for seed in 1..4 {
            let mut a = before_ullikummi(seed);
            for _ in 0..180 * 15 {
                let (c, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
                let (dx, dy) = (p.x - c.0, p.y - c.1);
                let far = dx.hypot(dy).max(1.0);
                let back = (88.0 - far) * 0.05;
                let move_dir = (-dy / far + dx / far * back, dx / far + dy / far * back);
                hits += a.step(Input { move_dir, ..Input::default() }).0.hit as u32;
                a.arena.add_hull(1);
            }
        }
        assert!(hits >= 4, "{hits} hits in 45 seconds");
    }

    #[test]
    fn what_is_about_to_harden_shows_it() {
        let mut a = before_ullikummi(1);
        let at = (a.arena.player().x, a.arena.player().y);
        let watched: Vec<usize> =
            named(&a, ullikummi::STONES[0][0]).into_iter().chain(named(&a, ullikummi::COLUMN)).collect();
        let mut shown = 0;
        for _ in 0..180 * 20 {
            let burns = |a: &Adventure, i: usize| {
                let s = &a.arena.structures()[i];
                !s.is_broken() && s.is_breakable() && !a.arena.is_sheltered(i)
            };
            let before: Vec<(usize, bool)> =
                watched.iter().filter(|&&i| burns(&a, i)).map(|&i| (i, a.arena.is_cooling(i))).collect();
            stay(&mut a, at);
            for (i, warned) in before {
                if !burns(&a, i) && !a.arena.structures()[i].is_broken() {
                    assert!(warned, "{i} hardened without a sign");
                    shown += 1;
                }
            }
        }
        assert!(shown >= 3, "{shown}");
    }

    #[test]
    fn standing_still_before_ullikummi_costs_dear() {
        for seed in 1..4 {
            let mut a = before_ullikummi(seed);
            let hits = (0..180 * 20).filter(|_| {
                a.arena.add_hull(1);
                a.step(Input::default()).0.hit
            });
            let hits = hits.count();
            assert!(hits >= 3, "seed {seed}: {hits}");
        }
    }

    #[test]
    fn nobody_is_left_in_peace_next_to_a_boss() {
        // Between its limbs, or 12 cells from its flank: within ten seconds
        // it hits the player, shoves them off, or turns to them.
        for level in levels_with_a_boss() {
            for beside in [true, false] {
                let (mut a, _) = facing_boss(1, level);
                a.step(Input::default());
                let boss = a.arena.boss().unwrap();
                let ((x, y), (w, h), facing) = (boss.corner, boss.kind().size(boss.facing()), boss.facing());
                let places: Vec<(f32, f32)> = (x.saturating_sub(13)..x + w + 13)
                    .step_by(3)
                    .flat_map(|px| (y.saturating_sub(13)..y + h + 13).step_by(3).map(move |py| (px as f32, py as f32)))
                    .filter(|&(px, py)| {
                        let inside = |v: f32, from: usize, size: usize| v > from as f32 && v < (from + size) as f32;
                        let (in_x, in_y) = (inside(px, x, w), inside(py, y, h));
                        let along =
                            if matches!(facing, Side::Top | Side::Bottom) { in_y && !in_x } else { in_x && !in_y };
                        (if beside { along } else { in_x && in_y }) && a.arena.fits(px, py)
                    })
                    .collect();
                let Some(&at) = places.get(places.len() / 2) else { continue };
                a.arena.move_player_to(at);
                let left_in_peace = (0..180 * 10).all(|_| {
                    let hit = a.step(Input::default()).0.hit;
                    let v = a.arena.player().velocity();
                    !hit && v.0.hypot(v.1) < 1.5 && a.arena.boss().unwrap().facing() == facing
                });
                assert!(!left_in_peace, "level {level}, beside: {beside}, at {at:?}");
            }
        }
    }

    #[test]
    fn ammout_fights_on_with_the_player_where_her_jaws_grow_back() {
        // Kept in the gap from before they are due: hit, shoved off, or they
        // are back.
        let (mut a, _) = facing_boss(1, 6);
        a.step(Input::default());
        let [jaws, _] = jaws_and_mane(&a);
        a.arena.break_part(jaws);
        let gap = |a: &Adventure| {
            let boss = a.arena.boss().unwrap();
            let ((x, y), (w, h)) = (boss.corner, boss.kind().size(boss.facing()));
            let (ox, oy) = outward(boss.facing());
            let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
            (cx + ox * 40.0, cy + oy * 40.0)
        };
        let (mut hits, mut back) = (0, false);
        for t in 0..180 * 30 {
            if t > 180 * 11 {
                let at = gap(&a);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
            } else {
                let at = (a.arena.player().x, a.arena.player().y);
                stay(&mut a, at);
            }
            let hit = a.step(Input::default()).0.hit;
            let v = a.arena.player().velocity();
            hits += ((hit || v.0.hypot(v.1) > 1.5) && t > 180 * 12) as u32;
            a.arena.add_hull(1);
            back |= !a.arena.structures()[jaws].is_broken();
        }
        assert!(hits > 0 || back, "she gave up the fight");
    }
}
