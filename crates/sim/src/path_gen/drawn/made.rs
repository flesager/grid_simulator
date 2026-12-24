// SPDX-License-Identifier: GPL-3.0-or-later
//! What the rooms hold, on the map.

use super::drawing::{Drawing, Fire};
use super::pose::Pose;
use super::{Box, Buffer, Gift, GiftKind, HALF_WAY, cells, middle};
use crate::arena::{Burrow, Den, Eye, Furnace, Jaws, Moth, Pack, Train, Vane, Vat, Vine, Wagon, Well, smooth};
use crate::footprint::{Footprint, Side};
use crate::map::Map;
use crate::path_gen::{BLOCK, Lock, Passage, Point, Room, RoomKind, TriggerPlace, add};
use crate::structure::{Rect, Structure, outward};
use crate::tuning::{SHOT_LEVELS, VIOLET};

/// What is in the rooms, as they are dug one after the other.
#[derive(Default)]
pub(super) struct Made {
    /// All but its size and where one starts.
    pub(super) map: Map,
    pub(super) rooms: Vec<Room>,
    pub(super) passages: Vec<Passage>,
    pub(super) locks: Vec<Lock>,
    pub(super) gifts: Vec<Gift>,
    pub(super) buffer: Option<Buffer>,
}

/// So many locks a room at most: they are numbered in the whole map.
pub(super) const LOCKS: usize = 10;
/// The lock that shuts nothing: a moth's lamps, enemies one may leave behind. That of a
/// detour is the next one: one may leave without either.
const NOTHING: usize = 8;

/// A room being furnished: its number, its drawing and its position, and its bounds
/// without the walls.
struct Here<'a> {
    k: usize,
    drawing: &'a Drawing,
    pose: &'a Pose,
    inside: Rect,
}

impl Here<'_> {
    /// The number of a lock of this room in the whole map.
    fn lock(&self, lock: usize) -> usize {
        LOCKS * self.k + lock
    }

    /// The map cells of the box of letters that starts there.
    fn box_from(&self, at: Point) -> Rect {
        cells(self.pose.rect(self.drawing.box_from(at)))
    }

    /// The map cells around each group of blocks of this letter.
    fn boxes_of(&self, letter: char) -> impl Iterator<Item = Rect> + '_ {
        self.drawing.groups(letter).into_iter().map(|g| cells(self.pose.rect(box_around(&g))))
    }
}

impl Made {
    /// Puts all that a room holds, and its way out.
    pub(super) fn furnish(&mut self, k: usize, drawing: &Drawing, pose: &Pose, packs: &[Pack]) {
        let (w, h) = drawing.size();
        let here = Here { k, drawing, pose, inside: cells(pose.rect((1, 1, w - 1, h - 1))) };
        self.put_walls(&here);
        let set_by = self.put_triggers(&here);
        self.put_eyes(&here);
        self.put_furnaces(&here);
        self.put_trains(&here);
        self.put_vats(&here);
        self.put_jaws(&here);
        self.put_vines(&here);
        self.put_moths(&here, &set_by);
        self.put_doors(&here, &set_by);
        self.put_dens(&here, packs);
        let middle_of = |at| pose.middle(at);
        for (letter, kind) in [('h', GiftKind::Hull), ('b', GiftKind::Bomb)] {
            self.gifts.extend(drawing.find(letter).map(|at| Gift { at: middle_of(at), kind }));
        }
        self.map.wells.extend(here.boxes_of('w').map(|b| Well { at: middle(b), color: VIOLET }));
        if let (Some(nest), Some(medal)) = (drawing.find('N'), drawing.find('M')) {
            self.buffer = Some(Buffer { room: k, nest: middle_of(nest), medal: middle_of(medal) });
        }
        let kind = if k == 0 { RoomKind::Start } else { RoomKind::Way };
        self.rooms.push(Room { kind, center: middle_of(drawing.stand()), bounds: here.inside });
    }

    /// Plain walls, mirrors, ditches: each group of blocks in one piece.
    fn put_walls(&mut self, here: &Here) {
        for (letter, make) in [
            ('#', Structure::scenery_shaped as fn((usize, usize), Footprint) -> Structure),
            ('m', Structure::mirror_shaped),
            ('~', Structure::ditch_shaped),
        ] {
            for group in here.drawing.groups(letter) {
                let all = group.into_iter().map(|at| here.pose.block(at)).flat_map(|(x, y)| {
                    let (x0, y0, x1, y1) = cells((x, y, x + 1, y + 1));
                    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)))
                });
                let (shape, at) = Footprint::from_cells(all).expect("a group has blocks");
                self.map.structures.push(make(at, shape));
            }
        }
    }

    /// Triggers, gauges and vanes, in the order of the `fire` lines: the lock each is
    /// for, as drawn, and its number.
    fn put_triggers(&mut self, here: &Here) -> Vec<(usize, usize)> {
        let mut set_by = Vec::new();
        for &(at, color, lock, leaks) in &here.drawing.triggers {
            let make = if leaks { Structure::gauge } else { Structure::trigger };
            set_by.push((lock, self.map.structures.len()));
            self.map.structures.push(make(here.box_from(at), color, here.lock(lock)));
        }
        for &(at, side, color, lock) in &here.drawing.vanes {
            set_by.push((lock, self.put_a_vane(here, at, side, color, lock)));
        }
        for &(at, side, color, lock) in &here.drawing.perches {
            self.put_a_vane(here, at, side, color, lock);
            self.map.vanes.last_mut().expect("just put").is_a_bird = true;
        }
        set_by
    }

    /// Puts a vane, or a bird: the number of its tail.
    fn put_a_vane(&mut self, here: &Here, at: Point, side: Side, color: f32, lock: usize) -> usize {
        let (at, (dx, dy)) = (here.pose.middle(at), outward(here.pose.side(side)));
        let angle = dy.atan2(dx);
        let fin = self.map.structures.len();
        self.map.structures.extend(Vane::parts(at, angle, color, here.lock(lock)));
        self.map.vanes.push(Vane { at, angle, room: here.inside, fin, tail: fin + 1, is_a_bird: false });
        fin + 1
    }

    fn put_eyes(&mut self, here: &Here) {
        for &(at, side, lock) in &here.drawing.eyes {
            let (iris, looks) = (self.map.structures.len(), here.pose.side(side));
            self.map.eyes.push(Eye { room: here.inside, iris, looks, lock: here.lock(lock) });
            self.map.structures.push(Eye::iris(here.box_from(at)));
        }
    }

    fn put_furnaces(&mut self, here: &Here) {
        for (at, side, colors, lock) in &here.drawing.furnaces {
            self.map.furnaces.push(Furnace {
                room: here.inside,
                body: self.map.structures.len(),
                spits: here.pose.side(*side),
                colors: colors.clone(),
                lock: here.lock(*lock),
            });
            self.map.structures.push(Structure::scenery(here.box_from(*at)));
        }
    }

    fn put_trains(&mut self, here: &Here) {
        for (at, side, colors, lock) in &here.drawing.trains {
            let turns = here.drawing.rails(*at, *side).expect("checked");
            let corners: Vec<(f32, f32)> = turns.into_iter().map(|p| here.pose.middle(p)).collect();
            let mut rails = smooth(&corners);
            // From where the engine starts.
            let (x, y) = here.pose.middle(*at);
            let far = |p: &(f32, f32)| (p.0 - x).hypot(p.1 - y);
            let first = (0..rails.len()).min_by(|&a, &b| far(&rails[a]).total_cmp(&far(&rails[b]))).unwrap_or(0);
            rails.rotate_left(first);
            let engine = self.map.structures.len();
            self.map.structures.extend(Train::parts(&rails, colors, here.lock(*lock)));
            let wagons = (0..colors.len()).map(|k| Wagon { hull: engine + 1 + 2 * k, trigger: engine + 2 + 2 * k });
            self.map.trains.push(Train { room: here.inside, rails, engine, wagons: wagons.collect() });
        }
    }

    fn put_vats(&mut self, here: &Here) {
        for &(at, marks, lock) in &here.drawing.vats {
            self.map.vats.push(Vat { body: self.map.structures.len(), marks, lock: here.lock(lock) });
            self.map.structures.push(Structure::vat(here.box_from(at)));
        }
    }

    fn put_jaws(&mut self, here: &Here) {
        for &(one, other, lock) in &here.drawing.jaws {
            let (a, b) = (here.drawing.box_from(one), here.drawing.box_from(other));
            // Between the two, then all that shuts the way.
            let slit = (a.2.min(b.2), a.1.max(b.1), a.0.max(b.0), a.3.min(b.3));
            let wall = (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3));
            let entry = here.drawing.way_in().expect("a way in");
            let sides = [(slit.0, slit.1 - 1), (slit.0, slit.3)];
            let holds = |b: Box| b.0 <= entry.0 && b.1 <= entry.1 && b.3 > entry.1;
            let pocket = sides.into_iter().map(|p| here.drawing.pocket(p, wall)).find(|&b| !holds(b));
            let pocket = pocket.expect("jaws shut something");
            // Out of them, on the other side, in the middle of the slit.
            let up = pocket.1 >= wall.3;
            let out = (slit.0 + (slit.2 - slit.0) / 2, if up { wall.1 - 4 } else { wall.3 + 4 });
            let corner = |p: Point| {
                let (x, y) = here.pose.point(p);
                (x as f32 * BLOCK as f32, y as f32 * BLOCK as f32)
            };
            let (from, to) = (corner((out.0, if up { wall.1 } else { wall.3 })), corner(out));
            let far = (to.0 - from.0).hypot(to.1 - from.1);
            let first = self.map.structures.len();
            for leaf in [a, b] {
                self.map.structures.push(Structure::scenery(cells(here.pose.rect(leaf))));
            }
            let mut tongue = Structure::scenery(cells(here.pose.rect(slit)));
            tongue.fall();
            self.map.structures.push(tongue);
            self.map.jaws.push(Jaws {
                inside: cells(here.pose.rect(pocket)),
                leaves: [first, first + 1],
                tongue: first + 2,
                out: to,
                way: ((to.0 - from.0) / far, (to.1 - from.1) / far),
                lock: here.lock(lock),
            });
        }
    }

    fn put_vines(&mut self, here: &Here) {
        for &(vine, root, color, lock) in &here.drawing.vines {
            let body = self.map.structures.len();
            self.map.structures.push(Structure::breakable(here.box_from(vine), SHOT_LEVELS[0]));
            let mut trigger = Structure::trigger(here.box_from(root), color, here.lock(lock));
            trigger.listens(false);
            self.map.structures.push(trigger);
            self.map.vines.push(Vine { room: here.inside, body, root: body + 1 });
        }
    }

    fn put_moths(&mut self, here: &Here, set_by: &[(usize, usize)]) {
        for sits in here.boxes_of('s') {
            let lamps = set_by.iter().filter(|s| s.0 == NOTHING).map(|s| s.1).collect();
            self.map.moths.push(Moth { room: here.inside, body: self.map.structures.len(), lamps });
            self.map.structures.push(Structure::moth(sits));
        }
    }

    /// Its doors, and its way out, as thick as two walls: the door fills it.
    fn put_doors(&mut self, here: &Here, set_by: &[(usize, usize)]) {
        let Here { k, drawing, pose, .. } = *here;
        let place = |(&(lock, trigger), fire): (&(usize, usize), &Option<Fire>)| {
            let fire = fire.as_ref()?;
            let (from, at) = (pose.middle(fire.from), pose.middle(fire.at));
            Some((lock, TriggerPlace { trigger, room: k, from, at, color: fire.color }))
        };
        let places: Vec<(usize, TriggerPlace)> = set_by.iter().zip(&drawing.fires).filter_map(place).collect();
        let (w, _) = drawing.size();
        let (top, bottom) = drawing.way(w - 1).expect("a room has a way out");
        let gong = drawing.find('G').map(|at| here.box_from(at));
        let gate = gong.unwrap_or_else(|| cells(pose.rect((w - 1, top, w + 1, bottom))));
        for &(at, lock) in &drawing.doors {
            let is_out = at == (w - 1, top);
            let rect = if is_out { gate } else { here.box_from(at) };
            self.map.structures.push(Structure::door(rect, here.lock(lock)));
            if is_out {
                // Those that uncover the others first.
                let mut asked: Vec<_> = places.iter().filter(|p| p.0 < NOTHING).collect();
                asked.sort_by_key(|p| std::cmp::Reverse(p.0));
                let triggers = asked.into_iter().map(|p| p.1).collect();
                self.locks.push(Lock { passage: k, door: self.map.structures.len() - 1, triggers });
            }
        }
        if gong.is_some() {
            self.map.structures.push(Structure::gong(gate));
            self.locks.push(Lock { passage: k, door: self.map.structures.len() - 1, triggers: Vec::new() });
        }
        self.passages.push(Passage {
            from: k,
            to: k + 1,
            gate,
            narrowest: ((bottom - top) as usize * BLOCK).min(2 * HALF_WAY as usize * BLOCK),
        });
    }

    fn put_dens(&mut self, here: &Here, packs: &[Pack]) {
        let Some(lock) = here.drawing.den else { return };
        let mouths = |letter| {
            here.drawing.groups(letter).into_iter().map(move |g| mouth(&g, letter == 'u', here.drawing, here.pose))
        };
        let burrows = mouths('n').chain(mouths('u')).collect();
        self.map.dens.push(Den { room: here.inside, burrows, packs: packs.to_vec(), lock: here.lock(lock) });
    }
}

/// The box around some blocks.
pub(super) fn box_around(group: &[Point]) -> Box {
    group
        .iter()
        .fold((i64::MAX, i64::MAX, 0, 0), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0 + 1), b.3.max(p.1 + 1)))
}

/// A burrow, its mouth on the wall.
fn mouth(group: &[Point], behind: bool, drawing: &Drawing, pose: &Pose) -> Burrow {
    let (left, top, right, bottom) = box_around(group);
    let ways = [(Side::Left, (-1, 0)), (Side::Right, (1, 0)), (Side::Top, (0, -1)), (Side::Bottom, (0, 1))];
    let out = ways.into_iter().find(|&(_, d)| drawing.at(add(group[0], d)) == '.').expect("a burrow opens").0;
    let edge = match out {
        Side::Left => (left, top, left, bottom),
        Side::Right => (right, top, right, bottom),
        Side::Top => (left, top, right, top),
        Side::Bottom => (left, bottom, right, bottom),
    };
    Burrow { at: middle(cells(pose.rect(edge))), out: pose.side(out), behind }
}
