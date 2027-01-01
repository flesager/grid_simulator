// SPDX-License-Identifier: GPL-3.0-or-later
//! The grounds of the survival mode: the field of each land, one large room drawn as the others
//! are (`fields/*.txt`), that nobody leaves; and the pit, where a boss comes back: its own room,
//! alone in the rock, with a short way in.

use super::drawing::Drawing;
use super::levels::{LAIR, plan};
use super::made::Made;
use super::pose::Pose;
use super::{BLOCK, BORDER, Box, LARGER, PathMap, Rock, Room, RoomKind, cells};
use crate::map::{Map, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::path_gen::{DIRECTIONS, Passage};
use crate::rng::Rng;
use crate::structure::middle;
use crate::survival::LANDS;

/// How many drawings each land has.
pub(crate) const DRAWINGS: usize = 2;
/// The fields of each land, in the order of the chapters.
const FIELDS: [[&str; DRAWINGS]; LANDS as usize] = [
    [include_str!("../fields/village.txt"), include_str!("../fields/village_2.txt")],
    [include_str!("../fields/forge.txt"), include_str!("../fields/forge_2.txt")],
    [include_str!("../fields/shore.txt"), include_str!("../fields/shore_2.txt")],
    [include_str!("../fields/north.txt"), include_str!("../fields/north_2.txt")],
    [include_str!("../fields/city.txt"), include_str!("../fields/city_2.txt")],
    [include_str!("../fields/storm.txt"), include_str!("../fields/storm_2.txt")],
    [include_str!("../fields/fair.txt"), include_str!("../fields/fair_2.txt")],
    [include_str!("../fields/wood.txt"), include_str!("../fields/wood_2.txt")],
    [include_str!("../fields/garden.txt"), include_str!("../fields/garden_2.txt")],
    [include_str!("../fields/silence.txt"), include_str!("../fields/silence_2.txt")],
];
/// How long the way into the pit is, and half of its width, in blocks.
const HALL: i64 = 10;
const HALF_HALL: i64 = 2;

/// The field of a land, from 1: one of its drawings, in one of its four positions. None if there is no
/// such land.
pub(crate) fn field(land: u32, seed: u64) -> Option<Map> {
    let mut rng = Rng::new(seed);
    let (turned, mirrored) = (!rng.chance(0.5), rng.chance(0.5));
    ground(land, rng.below(DRAWINGS), turned, mirrored)
}

/// The same, always on the first drawing: for the tests that know what stands there.
#[cfg(test)]
pub(crate) fn first_field(land: u32, seed: u64) -> Option<Map> {
    let mut rng = Rng::new(seed);
    ground(land, 0, !rng.chance(0.5), rng.chance(0.5))
}

/// That drawing of a land, turned by a half or not, in a mirror or not: the view is wide, and so is the
/// field, that no quarter turn suits.
pub(crate) fn ground(land: u32, drawing: usize, turned: bool, mirrored: bool) -> Option<Map> {
    let drawing = Drawing::read(FIELDS.get(land.checked_sub(1)? as usize)?[drawing]);
    let mut pose = Pose::new(drawing.size(), if turned { (-1, 0) } else { (1, 0) }, mirrored);
    pose.corner = (BORDER as i64 - 1, BORDER as i64 - 1);
    let (w, h) = drawing.size();
    let around = 2 * (BORDER - 1);
    let mut rock = Rock::new(w as usize + around, h as usize + around);
    for (at, letter) in drawing.blocks() {
        if !matches!(letter, '%' | 'n') {
            let (x, y) = pose.block(at);
            rock.dig((x, y, x + 1, y + 1));
        }
    }
    let mut made = Made::default();
    made.map.structures = rock.structures();
    made.furnish(0, &drawing, &pose, (&[], 1.0));
    let (width, height) = (rock.width * BLOCK, rock.height * BLOCK);
    let is_a_garden = !made.map.leaves.is_empty();
    Some(Map { width, height, start: made.rooms[0].center, is_a_garden, ..made.map })
}

/// The way in, then the room of the boss of a level, as large as it wants it, in the middle of
/// their map.
pub(crate) fn pit(level: u32, large: bool) -> PathMap {
    let plan = plan(level);
    let heading = DIRECTIONS.into_iter().find(|h| !plan.shuns.contains(h)).expect("one always gets in some way");
    let more = if large && plan.lair == LAIR { LARGER } else { (0, 0) };
    let (w, h) = (plan.lair.0 + more.0 * heading.0.abs(), plan.lair.1 + more.1 * heading.1.abs());
    let (across, down) = ((w / 2 - HALF_HALL, w / 2 + HALF_HALL), (h / 2 - HALF_HALL, h / 2 + HALF_HALL));
    // The way in, the room, and what would shut it.
    let (hall, lair, gate): (Box, Box, Box) = match heading {
        (1, 0) => ((0, down.0, HALL, down.1), (HALL, 0, HALL + w, h), (HALL - 1, down.0, HALL, down.1)),
        (-1, 0) => ((w, down.0, w + HALL, down.1), (0, 0, w, h), (w, down.0, w + 1, down.1)),
        (0, 1) => ((across.0, 0, across.1, HALL), (0, HALL, w, HALL + h), (across.0, HALL - 1, across.1, HALL)),
        _ => ((across.0, h, across.1, h + HALL), (0, 0, w, h), (across.0, h, across.1, h + 1)),
    };
    let border = BORDER as i64;
    let least = (SCREEN_WIDTH.div_ceil(BLOCK) as i64, SCREEN_HEIGHT.div_ceil(BLOCK) as i64);
    let (wide, high) = (hall.2.max(lair.2), hall.3.max(lair.3));
    let (all_w, all_h) = ((wide + 2 * border).max(least.0), (high + 2 * border).max(least.1));
    let (left, top) = ((all_w - wide) / 2, (all_h - high) / 2);
    let moved = |b: Box| (b.0 + left, b.1 + top, b.2 + left, b.3 + top);
    let mut rock = Rock::new(all_w as usize, all_h as usize);
    rock.dig(moved(hall));
    rock.dig(moved(lair));
    let (hall, lair, gate) = (cells(moved(hall)), cells(moved(lair)), cells(moved(gate)));
    let is_dark = plan.stops.iter().any(|s| Drawing::read(s.drawn).dark);
    let map = Map {
        width: rock.width * BLOCK,
        height: rock.height * BLOCK,
        start: middle(hall),
        structures: rock.structures(),
        is_a_garden: plan.coats,
        nights: if is_dark { vec![hall] } else { Vec::new() },
        ..Map::default()
    };
    let room = |kind, bounds| Room { kind, center: middle(bounds), bounds };
    PathMap {
        map,
        rooms: vec![room(RoomKind::Start, hall), room(RoomKind::End, lair)],
        passages: vec![Passage { from: 0, to: 1, gate }],
        locks: Vec::new(),
        gifts: Vec::new(),
        buffer: None,
    }
}
