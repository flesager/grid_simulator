// SPDX-License-Identifier: GPL-3.0-or-later
//! The adventure mode: a level is a path to follow (see `path_gen`), from
//! its start to its last room, through doors to open. Dying is not the end:
//! the player comes back at the last checkpoint passed, the doors it opened
//! staying open.

use crate::arena::{Arena, Events, Input, LAMPS, first_mesh};
use crate::boss::kit::KIT;
use crate::boss::{BossKind, Role};
use crate::footprint::{Footprint, Side};
use crate::path_gen::{self, Gift, GiftKind, PathMap, Room, RoomKind};
use crate::structure::{Rect, Structure, outward};
use crate::tuning::{
    CHECKPOINT_EVERY, END_RADIUS, GIFT_RADIUS, MENDS_EVERY, PLAYER_HULL, RESPAWN_PAUSE, SHOT_LEVELS, VIOLET,
};

mod stuck;

/// Levels of the adventure.
pub const LEVELS: u32 = 100;

/// How many of them are in one land.
pub const LEVELS_A_CHAPTER: u32 = 10;

/// The chapter a level is of, from 1: a land, with a rule of its own.
pub fn chapter_of(level: u32) -> u32 {
    (level.max(1) - 1) / LEVELS_A_CHAPTER + 1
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
        // Those told as data.
        _ => KIT.iter().find(|(l, _)| *l == level).map(|(_, recipe)| BossKind::Kit(recipe)),
    }
}

/// The path of a level, its last room as large as its boss wants it.
pub fn path_of(seed: u64, level: u32) -> PathMap {
    let large = boss_of(level).is_some_and(BossKind::wants_room);
    path_gen::generate(seed, level, large)
}

/// The boss of a level alone, in its room, awake as soon as one comes in: for the survival mode.
pub(crate) fn pit_of(level: u32) -> Arena {
    let kind = boss_of(level).expect("a level with a boss");
    let path = path_gen::pit(level, kind.wants_room());
    let mut arena = Arena::from_map(&path.map);
    assert!(put_boss(&mut arena, &path, kind), "no room for the boss of level {level}");
    arena.know_the_boss();
    arena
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
    /// Hull points added to the full hull (the Konami code, one found on the way):
    /// kept when the player comes back.
    extra_hull: u32,
    /// The gifts of the path taken, in the same order.
    taken: Vec<bool>,
    stuck: stuck::Stuck,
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
    /// A gift was taken, or a hull point given back in the room before the boss.
    pub gift: Option<GiftKind>,
    pub mended: bool,
}

impl Adventure {
    /// Level `level` (from 1, up to `LEVELS`) drawn from `seed`.
    pub fn new(seed: u64, level: u32) -> Self {
        let level = level.clamp(1, LEVELS);
        let path = path_of(seed, level);
        let mut arena = Arena::from_map(&path.map);
        if let Some(kind) = boss_of(level) {
            // Without room for it (never seen), the level ends like one that
            // has no boss.
            put_boss(&mut arena, &path, kind);
        }
        if path.gifts.iter().any(|g| g.kind == GiftKind::Bomb) {
            arena.boss_leaves_no_bomb();
        }
        Self {
            seed,
            level,
            checkpoints: checkpoints(&path),
            taken: vec![false; path.gifts.len()],
            path,
            arena,
            reached: 0,
            died_at: None,
            completed: false,
            extra_hull: 0,
            stuck: stuck::Stuck::default(),
        }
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

    /// What still waits to be taken.
    pub fn gifts(&self) -> impl Iterator<Item = Gift> + '_ {
        self.path.gifts.iter().zip(&self.taken).filter(|(_, taken)| !**taken).map(|(gift, _)| *gift)
    }

    /// Whether the end of the path was reached.
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Doors open, and how many there are.
    pub fn doors(&self) -> (usize, usize) {
        let open = |door: usize| self.arena.structures()[door].is_open();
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

    /// Breaks the parts of the boss of this name at once, to look at it later in its fight.
    pub fn wear_the_boss(&mut self, name: &str) {
        let boss = self.arena.boss().into_iter();
        let parts = boss.flat_map(|b| b.parts.iter().filter(|p| p.name == name).map(|p| p.number));
        for i in parts.collect::<Vec<_>>() {
            if !self.arena.structures()[i].is_destroyed() {
                self.arena.break_part(i);
            }
        }
    }

    /// Puts the player in this room of the path at once, its doors as they are (to look
    /// at it without the way there): false if there is none.
    pub fn go_to_room(&mut self, room: usize) -> bool {
        let Some(center) = self.path.rooms.get(room).map(|r| r.center) else { return false };
        self.arena.put_player(center);
        true
    }

    /// The boss fights as soon as the player comes in, without waking up first.
    pub fn skip_introduction(&mut self) {
        self.arena.know_the_boss();
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> (Events, Progress) {
        let events = self.arena.step(input);
        let mut progress = Progress::default();
        let tick = self.arena.tick();
        if self.arena.is_over() {
            if self.died_at.is_none() {
                self.arena.remember_who_fell();
            }
            let at = *self.died_at.get_or_insert(tick);
            if tick >= at + RESPAWN_PAUSE {
                self.come_back();
                progress.came_back = true;
            }
            return (events, progress);
        }
        let (x, y) = (self.arena.player().x, self.arena.player().y);
        self.take_what_is_near(&mut progress, tick);
        self.count_how_long_one_is_stuck();
        // Any one further on: going back never moves it back.
        let passed = (self.reached + 1..self.checkpoints.len()).rev().find(|&k| self.is_in_room(self.checkpoints[k]));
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

    /// Takes the gifts the player touches; in the room before the boss, the hull comes
    /// back, a point after the other.
    fn take_what_is_near(&mut self, progress: &mut Progress, tick: u64) {
        let (x, y) = (self.arena.player().x, self.arena.player().y);
        for (gift, taken) in self.path.gifts.iter().zip(&mut self.taken) {
            if *taken || (gift.at.0 - x).hypot(gift.at.1 - y) > GIFT_RADIUS {
                continue;
            }
            match gift.kind {
                GiftKind::Hull => {
                    self.arena.add_hull(1);
                    self.extra_hull += 1;
                }
                // With all one can hold, it stays there.
                GiftKind::Bomb if !self.arena.win_a_bomb() => continue,
                GiftKind::Bomb => {}
            }
            *taken = true;
            progress.gift = Some(gift.kind);
        }
        let hurt = self.arena.player().hull() < PLAYER_HULL + self.extra_hull;
        let mends = self.path.buffer.is_some_and(|b| self.is_in_room(b.room));
        // No charge goes to the boss.
        if mends {
            self.arena.put_out_the_charge();
        }
        if hurt && mends && tick.is_multiple_of(MENDS_EVERY) {
            self.arena.add_hull(1);
            progress.mended = true;
        }
    }

    fn is_in_room(&self, room: usize) -> bool {
        let (x, y) = (self.arena.player().x, self.arena.player().y);
        let (left, top, right, bottom) = self.path.rooms[room].bounds;
        (left as f32..right as f32).contains(&x) && (top as f32..bottom as f32).contains(&y)
    }
}

/// Puts a boss in the last room, its back to the wall opposite to the way
/// in, facing it; one that never moves, in the middle.
fn put_boss(arena: &mut Arena, path: &PathMap, kind: BossKind) -> bool {
    let (number, room) = path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).expect("an end");
    let gate = path.passages.iter().find(|p| p.to == number).expect("a way in").gate;
    let facing = kind.drawn_facing(way_in(room, gate));
    let (w, h) = kind.size(facing);
    let (left, top, right, bottom) = room.bounds;
    if right - left < w || bottom - top < h {
        return false;
    }
    let (out_x, out_y) = outward(facing);
    // The middle of the room, or that of a mesh of its net.
    let (cx, cy) = if kind.has_a_net() { first_mesh(room.bounds) } else { room.center };
    let (px, py) =
        kind.pivots(facing).first().copied().filter(|_| kind.has_a_net()).unwrap_or((w as f32 / 2.0, h as f32 / 2.0));
    // Places in the room, the farthest from the way in first, then the
    // nearest to its middle.
    let columns = (left..=right - w).step_by(PLACES);
    let mut places: Vec<(usize, usize)> =
        columns.flat_map(|x| (top..=bottom - h).step_by(PLACES).map(move |y| (x, y))).collect();
    places.sort_by(|a, b| {
        let key = |&(x, y): &(usize, usize)| {
            let (x, y) = (x as f32 + px - cx, y as f32 + py - cy);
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
    if kind.has_plates() {
        furnish(arena, room.bounds, way_in(room, gate));
    }
    if kind.has_a_net() {
        arena.lay_a_net(room.bounds);
    }
    if kind.has_masts() {
        plant_the_masts(arena, room.bounds, gate);
    }
    if kind.has_lamps() {
        put_lamps(arena, room.bounds);
    }
    if kind.waits_far() {
        let ((cx, cy), (gx, gy)) = (room.center, crate::structure::middle(gate));
        // Along the way the gate is the farther on.
        let across = (gx - cx).abs() / (right - left) as f32 > (gy - cy).abs() / (bottom - top) as f32;
        let far = if across { ((gx - cx).signum() * -1000.0, 0.0) } else { (0.0, (gy - cy).signum() * -1000.0) };
        arena.wait_there((cx + far.0, cy + far.1));
    }
    pile_the_heaps(arena, room.center, kind.heaps());
    arena.fill_the_pools(room.bounds, kind.waters());
    arena.heap_the_sands(room.bounds, kind.sands());
    arena.lay_the_strips(room.bounds, kind.laid());
    if kind.is_of_the_fair() {
        arena.hang_lamps(room.bounds);
    }
    arena.lay_the_brakes(room.bounds, kind.brakes());
    arena.fall_the_night(room.bounds);
    if let Some(radius) = kind.hole() {
        arena.dig_a_pool(room.bounds, radius);
    }
    if let Some(radius) = kind.hill() {
        arena.raise_a_hill(room.bounds, radius);
    }
    if let Some(y) = kind.glass() {
        arena.lay_the_glass(room.bounds, y);
    }
    true
}

/// Plants a mast where the boss holds one already, and others in the corners, with room to go round
/// each; and hangs mirrors all along the two long walls, but by the way in.
fn plant_the_masts(arena: &mut Arena, (left, top, right, bottom): Rect, gate: Rect) {
    const HALF: usize = 7;
    const IN: usize = 69;
    const THICK: usize = 4;
    const LONG: usize = 24;
    let (held, _) = arena.boss_body(0).expect("a boss");
    let corners = [(left + IN, top + IN), (right - IN, top + IN), (right - IN, bottom - IN), (left + IN, bottom - IN)];
    for (x, y) in std::iter::once((held.0 as usize, held.1 as usize)).chain(corners) {
        let cells = (0..=2 * HALF).flat_map(|j| (0..=2 * HALF).map(move |i| (i, j)));
        let round = cells.filter(|&(i, j)| (i.abs_diff(HALF)).pow(2) + (j.abs_diff(HALF)).pow(2) <= HALF * HALF + 3);
        let shape = Footprint::from_cells(round).expect("a mast has cells").0;
        if arena.add_furniture(Structure::scenery_shaped((x - HALF, y - HALF), shape)) {
            arena.plant_a_mast((x as f32 + 0.5, y as f32 + 0.5));
        }
    }
    let across = right - left >= bottom - top;
    let (from, to) = if across { (left, right) } else { (top, bottom) };
    for at in (from..=to - LONG).step_by(LONG) {
        let walls = if across {
            [(at, top, at + LONG, top + THICK), (at, bottom - THICK, at + LONG, bottom)]
        } else {
            [(left, at, left + THICK, at + LONG), (right - THICK, at, right, at + LONG)]
        };
        for wall in walls {
            let apart = |a0: usize, a1: usize, b0: usize, b1: usize| b0.saturating_sub(a1).max(a0.saturating_sub(b1));
            let off = apart(wall.0, wall.2, gate.0, gate.2).max(apart(wall.1, wall.3, gate.1, gate.3));
            if off > 30 {
                let cells = (0..wall.3 - wall.1).flat_map(|y| (0..wall.2 - wall.0).map(move |x| (x, y)));
                let shape = Footprint::from_cells(cells).expect("a mirror has cells").0;
                arena.add_furniture(Structure::mirror_shaped((wall.0, wall.1), shape));
            }
        }
    }
}

/// Piles snow there, in blocks from the middle of the room.
fn pile_the_heaps(arena: &mut Arena, (cx, cy): (f32, f32), heaps: &[(f32, f32)]) {
    const DRAWN: &str = include_str!("../../../art/monsters/boss-snowman/shape-heap.txt");
    let shape = crate::waves::drawn(DRAWN.lines().filter(|l| !l.starts_with(';') && !l.is_empty())).0;
    let (w, h) = shape.size();
    for &(x, y) in heaps {
        let at = (cx + x * path_gen::BLOCK as f32, cy + y * path_gen::BLOCK as f32);
        let corner = ((at.0 - w as f32 / 2.0) as usize, (at.1 - h as f32 / 2.0) as usize);
        if arena.add_furniture(Structure::scenery_shaped(corner, shape.clone())) {
            arena.pile_a_heap(at);
        }
    }
}

/// Puts a lamp of each color of the cannons in three corners of a boss's room, as
/// near them as the rock lets it.
fn put_lamps(arena: &mut Arena, (left, top, right, bottom): Rect) {
    const HALF: usize = 9;
    const IN: usize = 34;
    let corners = [(left + IN, top + IN), (right - IN, top + IN), (right - IN, bottom - IN), (left + IN, bottom - IN)];
    let mut colors = SHOT_LEVELS.into_iter().peekable();
    for (x, y) in corners {
        let Some(&color) = colors.peek() else { return };
        let lamp = Structure::trigger((x - HALF, y - HALF, x + HALF, y + HALF), color, LAMPS);
        if arena.add_furniture(lamp) {
            colors.next();
        }
    }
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
    // A moth in the way is a door too.
    let has_a_moth = |room: usize| path.map.moths.iter().any(|m| m.room == path.rooms[room].bounds);
    let after_a_door = |room: usize| {
        path.locks.iter().any(|l| path.passages[l.passage].to == room)
            || path.passages.iter().any(|p| p.to == room && has_a_moth(p.from))
    };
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
mod tests;
