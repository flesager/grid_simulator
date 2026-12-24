// SPDX-License-Identifier: GPL-3.0-or-later
//! Locks on the path: doors across some passages, and the triggers that open
//! them, each in a room the player reaches before the door, with a place to
//! fire from checked when it is put there.

use std::f32::consts::TAU;

use super::{BLOCK, Passage, Point, Rock, Room, RoomKind, add};
use crate::footprint::Side;
use crate::rng::Rng;
use crate::structure::{Rect, Structure, outward, rects_overlap};
use crate::tuning::{SHOT_LEVELS, VIOLET};

/// Side of a trigger, in blocks.
const TRIGGER: i64 = 4;
/// Size of an exchanger, in blocks: along its face, and across it.
const EXCHANGER: (i64, i64) = (16, 4);
/// Open ground in front of an exchanger's face, in blocks: its most slanted
/// beams start about 50 cells ahead.
const AHEAD: i64 = 9;
/// How far off a mirror's normal the player is asked to fire at an
/// exchanger, in degrees: enough for its answer to go elsewhere.
const SLANT: (f32, f32) = (22.0, 48.0);
/// How far the player fires from, in cells: what is hit is then in view.
const RANGE: (f32, f32) = (60.0, 150.0);
/// Half-width of what must be clear on the way of a shot, in cells.
const SIGHT: f32 = 9.0;
/// Levels from which a lock can ask for violet, and for several triggers.
const VIOLET_FROM: usize = 5;
const SEVERAL_FROM: usize = 3;
/// How many rooms before the one of its door a trigger can be: farther, it
/// would be forgotten.
const FAR_BACK: usize = 3;
/// How many places are tried for a trigger in a room.
const TRIES: usize = 300;

/// A door of the path and what opens it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lock {
    /// The passage it closes (its number in `PathMap::passages`).
    pub passage: usize,
    /// The door (its number in `Map::structures`).
    pub door: usize,
    /// Its triggers, after those of a door that hides them.
    pub triggers: Vec<TriggerPlace>,
}

/// A trigger, and one way to set it off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriggerPlace {
    /// The trigger (its number in `Map::structures`).
    pub trigger: usize,
    /// The room it is in (its number in `PathMap::rooms`).
    pub room: usize,
    /// A place to fire from (map cells) that the player can reach...
    pub from: (f32, f32),
    /// ...where to fire (map cells): at the trigger, or at the exchanger
    /// that answers toward it...
    pub at: (f32, f32),
    /// ...and the color to fire.
    pub color: f32,
}

/// What locks add to a map.
#[derive(Default)]
pub(super) struct Locks {
    pub(super) structures: Vec<Structure>,
    /// Structures numbered from the first of `structures`.
    pub(super) locks: Vec<Lock>,
    /// The lines of fire to keep clear (from, to: map cells).
    sights: Vec<((f32, f32), (f32, f32))>,
    /// The places to fire from, with their rooms' numbers.
    spots: Vec<(usize, (f32, f32))>,
}

impl Locks {
    /// Whether something at `cells` would be in the way of a lock.
    pub(super) fn in_the_way(&self, cells: Rect) -> bool {
        let center = ((cells.0 + cells.2) as f32 / 2.0, (cells.1 + cells.3) as f32 / 2.0);
        let radius = ((cells.2 - cells.0) as f32).hypot((cells.3 - cells.1) as f32) / 2.0;
        let taken = |s: &Structure| {
            // An exchanger needs open ground in front of its face.
            [Some(s.bounds()), s.face_room()].into_iter().flatten().any(|r| rects_overlap(r, cells))
        };
        self.structures.iter().any(taken) || self.sights.iter().any(|&(a, b)| distance(center, a, b) < radius + SIGHT)
    }
}

/// How far a point is from the segment from `a` to `b`.
fn distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let along = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6);
    let t = along.clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// The map cells of a rectangle of blocks.
fn cells((x0, y0, x1, y1): (i64, i64, i64, i64)) -> Rect {
    let c = |v: i64| v as usize * BLOCK;
    (c(x0), c(y0), c(x1), c(y1))
}

/// Puts doors on the path and what opens them: the one of the boss's room
/// always, others with the level. An exchanger may be set in the rock, which
/// is dug for it.
pub(super) fn place(rng: &mut Rng, rock: &mut Rock, level: usize, rooms: &[Room], passages: &[Passage]) -> Locks {
    let mut placed = Locks::default();
    let on_way = rooms.iter().filter(|r| r.kind != RoomKind::Side).count();
    let last = on_way - 2;
    // The last passage, and others drawn among those before.
    let mut chosen = vec![last];
    while chosen.len() < (1 + (level + 1) / 3).min(last + 1) {
        let passage = rng.below(last);
        if !chosen.contains(&passage) {
            chosen.push(passage);
        }
    }
    chosen.sort_unstable();
    // The first room after the last door: the player has just come through.
    let mut since = 0;
    for passage in chosen {
        let here = passages[passage].from;
        since = since.max(here.saturating_sub(FAR_BACK));
        // The rooms the player comes through before the door.
        let mut around: Vec<usize> = (since..here).collect();
        around.extend(passages[on_way - 1..].iter().filter(|p| (since..=here).contains(&p.from)).map(|p| p.to));
        let count = if level >= SEVERAL_FROM { rng.range(1, 3 + level / 7) } else { 1 };
        let lock = placed.locks.len();
        let mut triggers = Vec::new();
        for k in 0..count {
            let violet = k == 0 && level >= VIOLET_FROM && rng.chance(0.45);
            // In front of the door, or in another room, a dead end if any.
            let away = (!around.is_empty() && rng.chance(0.6)).then(|| around[rng.below(around.len())]);
            let try_in = away.into_iter().chain([here]).chain(around.iter().copied());
            triggers.extend(try_in.into_iter().find_map(|room| {
                let color = SHOT_LEVELS[rng.below(SHOT_LEVELS.len())];
                let exchanged = violet.then(|| by_exchanger(rng, rock, &placed, rooms, room)).flatten();
                let placement = exchanged.or_else(|| in_sight(rng, rock, &placed, rooms, room, color))?;
                Some(placed.add(rock, placement, lock))
            }));
        }
        if triggers.is_empty() {
            continue;
        }
        placed.structures.push(Structure::door(passages[passage].gate, lock));
        placed.locks.push(Lock { passage, door: placed.structures.len() - 1, triggers });
        since = here + 1;
    }
    placed
}

/// A trigger that can be put in a room, with its exchanger if it needs one.
struct Placement {
    /// The trigger's cells, and its color.
    trigger: Rect,
    color: f32,
    exchanger: Option<Structure>,
    sights: Vec<((f32, f32), (f32, f32))>,
    room: usize,
    from: (f32, f32),
    at: (f32, f32),
    /// The color to fire.
    fire: f32,
}

impl Locks {
    /// Whether a room already has an exchanger. It must then have no other
    /// trigger: the violet would hide what it waits for.
    fn has_exchanger(&self, room: &Room) -> bool {
        self.structures.iter().any(|s| s.exchange().is_some() && rects_overlap(s.bounds(), room.bounds))
    }

    /// Whether the player still gets from the center of room number `room`
    /// to all its places to fire from, this one included, with these
    /// structures added.
    fn stays_reachable(&self, rock: &Rock, rooms: &[Room], room: usize, from: (f32, f32), added: &[Structure]) -> bool {
        let all: Vec<&Structure> = self.structures.iter().chain(added).collect();
        let reached = reached(rock, &all, &rooms[room]);
        self.spots.iter().filter(|&&(at, _)| at == room).map(|&(_, spot)| spot).chain([from]).all(|p| reached(block(p)))
    }

    /// Puts a trigger of lock number `lock` where it was found to fit. An
    /// exchanger's place is dug in the rock.
    fn add(&mut self, rock: &mut Rock, p: Placement, lock: usize) -> TriggerPlace {
        if let Some(e) = p.exchanger {
            let (x0, y0, x1, y1) = e.bounds();
            let b = |v: usize| (v / BLOCK) as i64;
            rock.fill((b(x0), b(y0), b(x1), b(y1)), false);
            self.structures.push(e);
        }
        self.structures.push(Structure::trigger(p.trigger, p.color, lock));
        self.sights.extend(p.sights);
        self.spots.push((p.room, p.from));
        TriggerPlace { trigger: self.structures.len() - 1, room: p.room, from: p.from, at: p.at, color: p.fire }
    }
}

/// A place for a trigger in sight of a room's center, where the passages
/// lead.
fn in_sight(
    rng: &mut Rng,
    rock: &Rock,
    placed: &Locks,
    rooms: &[Room],
    number: usize,
    color: f32,
) -> Option<Placement> {
    let room = &rooms[number];
    if placed.has_exchanger(room) {
        return None;
    }
    let from = room.center;
    for _ in 0..TRIES {
        let angle = rng.unit() * TAU;
        let far = RANGE.0 + rng.unit() * (RANGE.1 - RANGE.0);
        let to = (from.0 + far * angle.cos(), from.1 + far * angle.sin());
        let Some(trigger) = trigger_at(rock, placed, room, to) else { continue };
        let at = middle(trigger);
        if clear(rock, placed, from, at, TRIGGER as f32 * BLOCK as f32 / 2.0)
            && placed.stays_reachable(rock, rooms, number, from, &[Structure::trigger(trigger, color, 0)])
        {
            let sights = vec![(from, at)];
            return Some(Placement { trigger, color, exchanger: None, sights, room: number, from, at, fire: color });
        }
    }
    None
}

/// A place in a room for an exchanger and a violet trigger where it
/// answers, with a place to fire from.
fn by_exchanger(rng: &mut Rng, rock: &Rock, placed: &Locks, rooms: &[Room], number: usize) -> Option<Placement> {
    let room = &rooms[number];
    if placed.has_exchanger(room) || placed.spots.iter().any(|&(at, _)| at == number) {
        return None;
    }
    for _ in 0..TRIES * 4 {
        let face = [Side::Top, Side::Bottom, Side::Left, Side::Right][rng.below(4)];
        let (out_x, out_y) = outward(face);
        let (w, h) = if out_x == 0.0 { EXCHANGER } else { (EXCHANGER.1, EXCHANGER.0) };
        // Its box may reach a little into the rock around the room.
        let b = BLOCK as i64;
        let (left, top) = (room.bounds.0 as i64 / b - 2, room.bounds.1 as i64 / b - 2);
        let (right, bottom) = (room.bounds.2 as i64 / b + 2 - w, room.bounds.3 as i64 / b + 2 - h);
        if right <= left || bottom <= top {
            return None;
        }
        let (x, y) =
            (left + rng.below((right - left) as usize) as i64, top + rng.below((bottom - top) as usize) as i64);
        let body = (x, y, x + w, y + h);
        if (y..y + h).any(|y| (x..x + w).any(|x| rock.on_a_passage((x, y)))) || placed.in_the_way(cells(body)) {
            continue;
        }
        let (cx, cy) = middle(cells(body));
        let front = ((cx + out_x * w as f32 * 3.0), (cy + out_y * h as f32 * 3.0));
        // Open ground all along its face, as far as its beams start: a rock
        // there would smother them.
        let ahead = match face {
            Side::Top => (x, y - AHEAD, x + w, y),
            Side::Bottom => (x, y + h, x + w, y + h + AHEAD),
            Side::Left => (x - AHEAD, y, x, y + h),
            Side::Right => (x + w, y, x + w + AHEAD, y + h),
        };
        if !(ahead.1..ahead.3).all(|y| (ahead.0..ahead.2).all(|x| open(rock, placed, (x, y)))) {
            continue;
        }
        let slant =
            (SLANT.0 + rng.unit() * (SLANT.1 - SLANT.0)).to_radians() * if rng.chance(0.5) { 1.0 } else { -1.0 };
        let toward = |slant: f32, far: f32| {
            let (sin, cos) = slant.sin_cos();
            // Across the normal: a quarter turn.
            (front.0 + far * (cos * out_x - sin * out_y), front.1 + far * (cos * out_y + sin * out_x))
        };
        let far = |rng: &mut Rng| RANGE.0 + rng.unit() * (RANGE.1 - RANGE.0);
        let from = toward(slant, far(rng));
        let to = toward(-slant, far(rng));
        let Some(trigger) = trigger_at(rock, placed, room, to) else { continue };
        let at = middle(trigger);
        if !clear(rock, placed, from, front, 0.0)
            || !clear(rock, placed, front, at, TRIGGER as f32 * BLOCK as f32 / 2.0)
        {
            continue;
        }
        // Red only: held on an exchanger, blue or green waves pile up over the
        // violet ones and hide them (a trigger in four then never goes on).
        let fire = SHOT_LEVELS[2];
        let exchanger = Structure::exchanger(cells(body), fire, VIOLET, face);
        let added = [exchanger, Structure::trigger(trigger, VIOLET, 0)];
        if placed.stays_reachable(rock, rooms, number, from, &added) {
            let [exchanger, _] = added;
            let sights = vec![(from, front), (front, at)];
            let (exchanger, room) = (Some(exchanger), number);
            return Some(Placement { trigger, color: VIOLET, exchanger, sights, room, from, at: front, fire });
        }
    }
    None
}

/// The block a point is in.
fn block((x, y): (f32, f32)) -> Point {
    ((x / BLOCK as f32).floor() as i64, (y / BLOCK as f32).floor() as i64)
}

/// The middle of a rectangle of cells.
fn middle((x0, y0, x1, y1): Rect) -> (f32, f32) {
    ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
}

/// Whether a block is open ground, with nothing on it.
fn open(rock: &Rock, placed: &Locks, at: Point) -> bool {
    !rock.is_solid(at) && !covered(placed.structures.iter(), at)
}

/// Whether one of these structures is on a block.
fn covered<'a>(mut structures: impl Iterator<Item = &'a Structure>, (x, y): Point) -> bool {
    structures.any(|s| rects_overlap(s.bounds(), cells((x, y, x + 1, y + 1))))
}

/// The cells of a trigger around `to`, if there is room for one in this
/// room, open ground around it and off the passages.
fn trigger_at(rock: &Rock, placed: &Locks, room: &Room, to: (f32, f32)) -> Option<Rect> {
    let (x, y) = add(block(to), (-TRIGGER / 2, -TRIGGER / 2));
    let rect = (x, y, x + TRIGGER, y + TRIGGER);
    let b = BLOCK as i64;
    let (left, top, right, bottom) = room.bounds;
    if x * b < left as i64 || y * b < top as i64 || rect.2 * b > right as i64 || rect.3 * b > bottom as i64 {
        return None;
    }
    let around = (y - 1..rect.3 + 1).all(|y| (x - 1..rect.2 + 1).all(|x| open(rock, placed, (x, y))));
    let on_passage = (y..rect.3).any(|y| (x..rect.2).any(|x| rock.on_a_passage((x, y))));
    (around && !on_passage && !placed.in_the_way(cells(rect))).then(|| cells(rect))
}

/// Whether a shot goes from `a` to `b` with nothing in its way, but for the
/// last `but` cells.
fn clear(rock: &Rock, placed: &Locks, a: (f32, f32), b: (f32, f32), but: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy);
    let (dx, dy) = (dx / length, dy / length);
    let steps = ((length - but) / 3.0) as usize;
    (0..=steps).all(|k| {
        let r = k as f32 * 3.0;
        [-SIGHT, 0.0, SIGHT].iter().all(|&side| {
            let at = (a.0 + r * dx - side * dy, a.1 + r * dy + side * dx);
            open(rock, placed, block(at))
        })
    })
}

/// The blocks of a room the ship can get to from its center, with room to
/// spare around it, given what is on the ground.
fn reached(rock: &Rock, structures: &[&Structure], room: &Room) -> impl Fn(Point) -> bool + use<> {
    let b = BLOCK as i64;
    let (x0, y0) = (room.bounds.0 as i64 / b, room.bounds.1 as i64 / b);
    let (w, h) = (room.bounds.2 as i64 / b - x0, room.bounds.3 as i64 / b - y0);
    let inside = move |(x, y): Point| (0..w).contains(&(x - x0)) && (0..h).contains(&(y - y0));
    let index = move |(x, y): Point| ((y - y0) * w + x - x0) as usize;
    let free_block = |at: Point| !rock.is_solid(at) && !covered(structures.iter().copied(), at);
    let free = |at: Point| (-1..=1).all(|y| (-1..=1).all(|x| free_block(add(at, (x, y)))));
    let mut seen = vec![false; (w * h) as usize];
    let mut todo = vec![block(room.center)];
    while let Some(at) = todo.pop() {
        if inside(at) && !seen[index(at)] && (free(at) || at == block(room.center)) {
            seen[index(at)] = true;
            todo.extend(super::DIRECTIONS.iter().map(|&d| add(at, d)));
        }
    }
    move |at| inside(at) && seen[index(at)]
}

#[cfg(test)]
mod tests {
    use super::super::tests::reached;
    use super::super::{MAX_LEVEL, PathMap, RoomKind, generate};
    use super::*;
    use crate::arena::{Arena, Input};
    use crate::map::Map;

    #[test]
    fn every_door_opens_in_its_turn() {
        // Followed from the start: with the doors before it open, the player
        // gets to where to fire from for all the triggers of a lock, but not
        // past its door; with all open, to the boss's room.
        let (mut violet, mut several, mut away) = (0, 0, 0);
        for level in 1..=MAX_LEVEL {
            for seed in 0..12 {
                let PathMap { mut map, rooms, passages, locks, .. } = generate(seed, level);
                let name = format!("seed {seed}, level {level}");
                assert_eq!(map.check(), Ok(()), "{name}");
                let boss = rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
                let end = locks.last().unwrap_or_else(|| panic!("{name}: no door"));
                assert_eq!(rooms[passages[end.passage].to].kind, RoomKind::End, "{name}: the boss's room is open");
                for lock in &locks {
                    let reached = reached(&map);
                    assert!(!reached(rooms[passages[lock.passage].to].center), "{name}: a way round {lock:?}");
                    for t in &lock.triggers {
                        // Not far back; a dead end counts as where it opens.
                        let opens = passages.iter().find(|p| p.to == t.room && rooms[t.room].kind == RoomKind::Side);
                        let (room, door) = (opens.map_or(t.room, |p| p.from), passages[lock.passage].from);
                        assert!((door.saturating_sub(FAR_BACK)..=door).contains(&room), "{name}: {t:?} for {lock:?}");
                        assert!(reached(t.from), "{name}: {t:?} is out of reach");
                        violet += (map.structures[t.trigger].as_trigger().unwrap().color == VIOLET) as u32;
                        away += (t.room != passages[lock.passage].from) as u32;
                    }
                    several += (lock.triggers.len() > 1) as u32;
                    // Opened: out of the way, its number kept.
                    map.structures[lock.door] = Structure::scenery((0, 0, 1, 1));
                }
                assert!(reached(&map)(boss), "{name}: no way to the boss");
            }
        }
        assert!(violet > 10 && several > 20 && away > 30, "{violet} violet, {several} with several, {away} away");
    }

    #[test]
    fn the_first_level_asks_for_one_trigger_and_no_violet() {
        for seed in 0..20 {
            let path = generate(seed, 1);
            let triggers: Vec<_> = path.map.structures.iter().filter_map(|s| s.as_trigger()).collect();
            assert!(triggers.len() == 1 && triggers[0].color != VIOLET, "seed {seed}: {triggers:?}");
        }
    }

    #[test]
    fn triggers_go_on_from_where_the_generator_says() {
        // Played: the ship put there fires as told, a few seconds at most.
        // The second map once had a rock in front of an exchanger, which
        // smothered it: its door never opened.
        for (seed, level) in [(2, 5), (1031679, 10)] {
            let path = generate(seed, level);
            let color = |t: &TriggerPlace| path.map.structures[t.trigger].as_trigger().unwrap().color;
            let (violet, direct): (Vec<_>, Vec<_>) =
                path.locks.iter().flat_map(|l| &l.triggers).partition(|t| color(t) == VIOLET);
            assert!(!violet.is_empty(), "seed {seed}, level {level}: no violet trigger to try");
            for t in violet.into_iter().chain(direct.into_iter().take(1)) {
                let when = seconds_to_set_off(&path.map, t);
                assert!(when.is_some_and(|s| s < 8.0), "seed {seed}, level {level}: {t:?} in {when:?} s");
            }
        }
    }

    #[test]
    fn nothing_is_put_where_it_would_cut_off_a_place_to_fire_from() {
        // A room of 40 by 12 blocks, its center on the left, a place to fire
        // from on the right: a trigger in between leaves a way round, an
        // exchanger across the room does not.
        let mut rock = Rock::new(60, 30);
        rock.fill((5, 5, 45, 17), false);
        let bounds = cells((5, 5, 45, 17));
        let rooms = [Room { kind: RoomKind::Way, center: middle(cells((8, 10, 9, 11))), bounds }];
        let far = middle(cells((40, 10, 41, 11)));
        let mut placed = Locks::default();
        let trigger = Structure::trigger(cells((24, 8, 28, 12)), VIOLET, 0);
        let across = Structure::exchanger(cells((24, 5, 28, 15)), SHOT_LEVELS[2], VIOLET, Side::Left);
        assert!(placed.stays_reachable(&rock, &rooms, 0, far, &[trigger]));
        assert!(!placed.stays_reachable(&rock, &rooms, 0, far, std::slice::from_ref(&across)));
        // Nor for the sake of another trigger, in reach itself.
        placed.spots.push((0, far));
        assert!(!placed.stays_reachable(&rock, &rooms, 0, rooms[0].center, &[across]));
    }

    fn seconds_to_set_off(map: &Map, t: &TriggerPlace) -> Option<f32> {
        let mut a = Arena::from_map(&Map { start: t.from, ..map.clone() });
        let aim = (t.at.0 - t.from.0, t.at.1 - t.from.1);
        let fire = [t.color != SHOT_LEVELS[2], t.color != SHOT_LEVELS[0]];
        let input = Input { fire, aim, ..Input::default() };
        (0..3600).find(|_| a.step(input).triggered.contains(&t.trigger)).map(|tick| tick as f32 / 180.0)
    }
}
