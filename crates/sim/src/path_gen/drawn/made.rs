// SPDX-License-Identifier: GPL-3.0-or-later
//! What the rooms hold, on the map.

use super::drawing::{Drawing, Fire, Thing};
use super::pose::Pose;
use super::{Box, Buffer, FOR_A_DETOUR, Gift, GiftKind, LOCKS, NOTHING, WAY_OUT, cells};
use crate::arena::{
    Burrow, Chimes, Conch, Crane, Cricket, Current, Den, Dust, Ember, Eye, Flock, Forgotten, ForgottenKind, Furnace,
    Glass, Hammers, HandLamp, Hollow, Hush, Jaws, Knocker, Lantern, Lead, Leaves, LeavesKind, Moth, Pack, Post, Rings,
    Sand, SandState, Step, Stone, Storm, Temper, Train, Vane, VaneKind, Vat, Vine, Wagon, Water, Well, smooth,
};
use crate::footprint::{Footprint, Side};
use crate::map::Map;
use crate::path_gen::{BLOCK, Lock, Passage, Point, Room, RoomKind, TriggerPlace, add};
use crate::structure::{Rect, Structure, middle, outward};
use crate::tuning::{LEAVES_COLORS, SHOT_LEVELS, VIOLET};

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

    /// The place of a block on the map, counted in blocks.
    fn on_the_map(&self, at: Point) -> (usize, usize) {
        let (x, y) = self.pose.block(at);
        let (x0, y0, ..) = cells((x, y, x + 1, y + 1));
        (x0 / BLOCK, y0 / BLOCK)
    }

    /// The map cells around each group of blocks of this letter.
    fn boxes_of(&self, letter: char) -> impl Iterator<Item = Rect> + '_ {
        self.drawing.groups(letter).into_iter().map(|g| cells(self.pose.rect(box_around(&g))))
    }
}

impl Made {
    /// Puts all that a room holds, and its way out; its packs come with how fast they are.
    pub(super) fn furnish(&mut self, k: usize, drawing: &Drawing, pose: &Pose, (packs, pace): (&[Pack], f32)) {
        let (w, h) = drawing.size();
        let here = Here { k, drawing, pose, inside: cells(pose.rect((1, 1, w - 1, h - 1))) };
        self.put_walls(&here);
        self.map.structures.extend(here.boxes_of('k').map(Structure::moss));
        let set_by = self.put_triggers(&here);
        self.put_plates(&here);
        self.put_eyes(&here);
        self.put_furnaces(&here);
        self.put_trains(&here);
        self.put_vats(&here);
        self.put_jaws(&here);
        self.put_vines(&here);
        self.put_moths(&here, &set_by);
        self.put_a_crane(&here);
        self.put_chimes(&here, &set_by);
        self.put_hammers(&here);
        self.put_stones(&here);
        self.put_posts(&here);
        self.put_flocks(&here);
        self.put_lanterns(&here);
        self.put_conches(&here);
        self.put_embers(&here);
        for c in drawing.things(&["current"]) {
            self.map.currents.push(Current { bounds: here.box_from(c.at), way: pose.side(c.way()) });
        }
        self.put_water(&here);
        self.put_sand(&here);
        if !drawing.is_a_field {
            self.put_doors(&here, &set_by);
        }
        self.put_dens(&here, packs, pace);
        let middle_of = |at| pose.middle(at);
        for (letter, kind) in [('h', GiftKind::Hull), ('b', GiftKind::Bomb)] {
            self.gifts.extend(drawing.find(letter).map(|at| Gift { at: middle_of(at), kind }));
        }
        self.map.wells.extend(here.boxes_of('w').map(|b| Well { at: middle(b), color: VIOLET }));
        self.put_a_storm(&here);
        self.put_the_wood(&here);
        self.put_the_garden(&here);
        self.map.fairs.extend(drawing.lamps.then_some(here.inside));
        if let Some(row) = drawing.glass {
            // Its middle, whichever way the room is turned.
            let (a, b) = (pose.middle((1, row)), pose.middle((w - 2, row)));
            let lies = (a.1 - b.1).abs() < 1.0;
            let line = if lies { a.1 } else { a.0 };
            self.map.glasses.push(Glass { room: here.inside, line, lies });
        }
        for s in drawing.things(&["step"]) {
            self.map.steps.push(Step { room: here.inside, at: here.box_from(s.at), lock: here.lock(s.lock) });
        }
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

    /// What is only there when it is called; hollow trees, those that knock, the lantern.
    fn put_the_wood(&mut self, here: &Here) {
        let room = here.inside;
        for (letter, kind) in [('|', ForgottenKind::Trunk), (',', ForgottenKind::Log), ('/', ForgottenKind::Mirror)] {
            for (x0, y0, x1, y1) in here.boxes_of(letter) {
                let (at, shape, body) = ((x0, y0), Footprint::rect(x1 - x0, y1 - y0), self.map.structures.len());
                self.map.structures.push(match kind {
                    ForgottenKind::Trunk => Structure::scenery_shaped(at, shape),
                    // The piece of the brook it lies over.
                    ForgottenKind::Log => Structure::ditch_shaped(at, shape),
                    ForgottenKind::Mirror => Structure::mirror_shaped(at, shape),
                });
                self.map.forgotten.push(Forgotten { room, kind, body });
            }
        }
        for (x0, y0, x1, y1) in here.boxes_of('@') {
            self.map.hollows.push(Hollow { room, body: self.map.structures.len() });
            self.map.structures.push(Structure::ditch_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0)));
        }
        for k in here.drawing.things(&["knocker"]) {
            let (body, lock) = (self.map.structures.len(), here.lock(k.lock));
            self.map.knockers.push(Knocker { room, body, times: k.times, lock });
            self.map.structures.push(Structure::scenery(here.box_from(k.at)));
        }
        self.map.hand_lamps.extend(here.boxes_of('!').map(|b| HandLamp { room, hook: middle(b) }));
        self.map.nights.extend(here.drawing.dark.then_some(room));
    }

    /// Trees and hedges, tubs, crickets, and hushes: nobody bumps into them.
    fn put_the_garden(&mut self, here: &Here) {
        let room = here.inside;
        for (letters, kind) in [("1234", LeavesKind::Loose), ("5678", LeavesKind::Clipped)] {
            for (letter, color) in letters.chars().zip(LEAVES_COLORS) {
                self.map.leaves.extend(here.boxes_of(letter).map(|at| Leaves { room, at, color, kind }));
            }
        }
        for t in here.drawing.things(&["tub"]) {
            let (at, color) = (here.box_from(t.at), t.color());
            self.map.leaves.push(Leaves { room, at, color, kind: LeavesKind::Tub });
        }
        self.map.hushes.extend(here.boxes_of('0').map(|at| Hush { room, at, is_the_dark: false }));
        self.map.crickets.extend(here.boxes_of('$').map(|b| Cricket { room, at: middle(b) }));
    }

    fn put_water(&mut self, here: &Here) {
        let of = |letter, frozen| here.drawing.groups(letter).into_iter().flatten().map(move |at| (at, frozen));
        let blocks: Vec<_> =
            of('W', false).chain(of('K', true)).map(|(at, frozen)| (here.on_the_map(at), frozen)).collect();
        if !blocks.is_empty() {
            self.map.waters.push(Water { room: here.inside, blocks });
        }
    }

    fn put_sand(&mut self, here: &Here) {
        let kinds = [
            ('D', Dust::Plain, SandState::Heap),
            ('R', Dust::Red, SandState::Heap),
            ('U', Dust::Blue, SandState::Heap),
            ('X', Dust::Red, SandState::Window),
            ('Y', Dust::Blue, SandState::Window),
            ('Z', Dust::Plain, SandState::Mirage),
        ];
        let all = kinds.into_iter().flat_map(|(letter, dust, ground)| {
            here.drawing.groups(letter).into_iter().flatten().map(move |at| (here.on_the_map(at), dust, ground))
        });
        let blocks: Vec<_> = all.collect();
        if !blocks.is_empty() {
            self.map.sands.push(Sand { room: here.inside, blocks });
        }
    }

    /// Hollow ground, wires and earths; the rods, that no lock waits for; horns and jars.
    fn put_a_storm(&mut self, here: &Here) {
        let kinds = [
            ('-', Lead::Gutter { wet: false }),
            ('=', Lead::Gutter { wet: true }),
            (':', Lead::Wire),
            ('_', Lead::Earth),
        ];
        let all = kinds.into_iter().flat_map(|(letter, lead)| {
            here.drawing.groups(letter).into_iter().flatten().map(move |at| (here.on_the_map(at), lead))
        });
        let mut storm = Storm { room: here.inside, leads: all.collect(), ..Storm::default() };
        for rod in here.boxes_of('^') {
            storm.rods.push(self.map.structures.len());
            self.map.structures.push(Structure::trigger(rod, SHOT_LEVELS[1], here.lock(NOTHING)));
        }
        for h in here.drawing.things(&["horn"]) {
            let (x0, y0, x1, y1) = here.box_from(h.at);
            storm.horns.push((self.map.structures.len(), h.color()));
            // On a foot: waves go over it, ships do not.
            self.map.structures.push(Structure::ditch_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0)));
        }
        for jar in here.boxes_of('J') {
            storm.jars.push(self.map.wells.len());
            self.map.wells.push(Well { at: middle(jar), color: VIOLET });
        }
        if storm != (Storm { room: here.inside, ..Storm::default() }) {
            self.map.storms.push(storm);
        }
    }

    /// Triggers, gauges and vanes, in the order of the `fire` lines: the lock each is
    /// for, as drawn, and its number.
    fn put_triggers(&mut self, here: &Here) -> Vec<(usize, usize)> {
        let mut set_by = Vec::new();
        for t in here.drawing.things(&["trigger", "gauge", "thick", "half"]) {
            set_by.push((t.lock, self.map.structures.len()));
            let (at, lock) = (here.box_from(t.at), here.lock(t.lock));
            self.map.structures.push(match t.word {
                "gauge" => Structure::gauge(at, t.color(), lock),
                "thick" => Structure::thick_trigger(at, lock),
                "half" => Structure::half_mask(at, t.color(), lock),
                _ => Structure::trigger(at, t.color(), lock),
            });
        }
        for v in here.drawing.things(&["vane"]) {
            set_by.push((v.lock, self.put_a_vane(here, v)));
        }
        for r in here.drawing.things(&["rings"]) {
            let body = self.map.structures.len();
            // One for each ring: a `fire` line tells of each.
            set_by.extend(r.colors.iter().map(|_| (r.lock, body)));
            self.map.structures.push(Structure::ring(here.box_from(r.at), r.color(), here.lock(r.lock)));
            let sings = here.drawing.song == Some(r.lock);
            self.map.rings.push(Rings { room: here.inside, body, colors: r.colors.clone(), sings });
        }
        for v in here.drawing.things(&["arrow", "perch", "shy", "hut"]) {
            self.put_a_vane(here, v);
        }
        set_by
    }

    /// Puts a vane, or who sits on a perch: the number of its tail.
    fn put_a_vane(&mut self, here: &Here, v: &Thing) -> usize {
        let (at, (dx, dy)) = (here.pose.middle(v.at), outward(here.pose.side(v.way())));
        let angle = dy.atan2(dx);
        let fin = self.map.structures.len();
        let color = v.colors.first().copied().unwrap_or(SHOT_LEVELS[1]);
        self.map.structures.extend(Vane::parts(at, angle, color, here.lock(v.lock)));
        if v.is_bare() {
            self.map.structures[fin + 1].fall();
        }
        let kind = match v.word {
            "perch" => VaneKind::Bird,
            "shy" => VaneKind::Lion,
            "hut" => VaneKind::Hut { legs: here.lock(v.legs.expect("a hut has legs")) },
            _ => VaneKind::Arrow,
        };
        self.map.vanes.push(Vane { at, angle, room: here.inside, fin, tail: fin + 1, kind });
        fin + 1
    }

    fn put_plates(&mut self, here: &Here) {
        for p in here.drawing.things(&["exchanger"]) {
            let (rect, face) = (here.box_from(p.at), here.pose.side(p.way()));
            self.map.structures.push(Structure::exchanger(rect, p.colors[0], p.colors[1], face));
        }
    }

    fn put_eyes(&mut self, here: &Here) {
        for e in here.drawing.things(&["eye"]) {
            let (iris, looks) = (self.map.structures.len(), here.pose.side(e.way()));
            self.map.eyes.push(Eye { room: here.inside, iris, looks, lock: here.lock(e.lock) });
            self.map.structures.push(Eye::iris(here.box_from(e.at)));
        }
    }

    fn put_furnaces(&mut self, here: &Here) {
        for f in here.drawing.things(&["furnace"]) {
            self.map.furnaces.push(Furnace {
                room: here.inside,
                body: self.map.structures.len(),
                spits: here.pose.side(f.way()),
                colors: f.colors.clone(),
                lock: here.lock(f.lock),
            });
            self.map.structures.push(Structure::scenery(here.box_from(f.at)));
        }
    }

    fn put_trains(&mut self, here: &Here) {
        for t in here.drawing.things(&["train", "wagons"]) {
            let turns = here.drawing.rails(t.at, t.way()).expect("checked");
            let corners: Vec<(f32, f32)> = turns.into_iter().map(|p| here.pose.middle(p)).collect();
            let mut rails = smooth(&corners);
            // From where the engine starts.
            let (x, y) = here.pose.middle(t.at);
            let far = |p: &(f32, f32)| (p.0 - x).hypot(p.1 - y);
            let first = (0..rails.len()).min_by(|&a, &b| far(&rails[a]).total_cmp(&far(&rails[b]))).unwrap_or(0);
            rails.rotate_left(first);
            let engine = self.map.structures.len();
            self.map.structures.extend(Train::parts(&rails, &t.colors, here.lock(t.lock)));
            let wagons = (0..t.colors.len()).map(|k| Wagon { hull: engine + 1 + 2 * k, trigger: engine + 2 + 2 * k });
            let wagons: Vec<Wagon> = wagons.collect();
            if t.is_bare() {
                wagons.iter().for_each(|w| self.map.structures[w.trigger].fall());
            }
            self.map.trains.push(Train { room: here.inside, rails, engine, wagons });
        }
    }

    fn put_vats(&mut self, here: &Here) {
        for v in here.drawing.things(&["vat"]) {
            // One without marks only spills.
            let marks = Some(v.marks).filter(|m| *m != [0.0; 2]);
            self.map.vats.push(Vat { body: self.map.structures.len(), marks, lock: here.lock(v.lock) });
            self.map.structures.push(Structure::vat(here.box_from(v.at)));
        }
    }

    fn put_jaws(&mut self, here: &Here) {
        for j in here.drawing.things(&["jaws"]) {
            let (a, b) = (here.drawing.box_from(j.at), here.drawing.box_from(j.to()));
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
                lock: here.lock(j.lock),
            });
        }
    }

    fn put_vines(&mut self, here: &Here) {
        for v in here.drawing.things(&["vine"]) {
            let body = self.map.structures.len();
            self.map.structures.push(Structure::breakable(here.box_from(v.at), SHOT_LEVELS[0]));
            let mut trigger = Structure::trigger(here.box_from(v.to()), v.color(), here.lock(v.lock));
            trigger.listens(false);
            self.map.structures.push(trigger);
            self.map.vines.push(Vine { room: here.inside, body, root: body + 1 });
        }
    }

    fn put_moths(&mut self, here: &Here, set_by: &[(usize, usize)]) {
        let all = ['s', 'z'].into_iter().flat_map(|c| here.boxes_of(c).map(move |sits| (sits, c == 'z')));
        for (sits, sleeps) in all {
            let lamps = set_by.iter().filter(|s| s.0 == NOTHING).map(|s| s.1).collect();
            self.map.moths.push(Moth { room: here.inside, body: self.map.structures.len(), lamps, sleeps });
            self.map.structures.push(Structure::moth(sits));
        }
    }

    fn put_a_crane(&mut self, here: &Here) {
        let pads = here.drawing.things(&["pad"]).map(|p| (here.box_from(p.at), here.lock(p.lock)));
        let pads: Vec<_> = pads.collect();
        let Some(&(first, _)) = pads.first() else { return };
        self.map.cranes.push(Crane { room: here.inside, stone: self.map.structures.len(), pads });
        self.map.structures.push(Crane::stone(middle(first)));
    }

    fn put_chimes(&mut self, here: &Here, set_by: &[(usize, usize)]) {
        let Some(lock) = here.drawing.turns else { return };
        let triggers = set_by.iter().filter(|s| s.0 == lock).map(|s| s.1).collect();
        self.map.chimes.push(Chimes { room: here.inside, triggers });
    }

    fn put_stones(&mut self, here: &Here) {
        let count = here.drawing.things(&["stone"]).count();
        for (k, s) in here.drawing.things(&["stone"]).enumerate() {
            let (body, lock) = (self.map.structures.len(), here.lock(s.lock));
            self.map.stones.push(Stone { room: here.inside, body, lock, ahead: Stone::ahead(k, count) });
            self.map.structures.push(Stone::body(here.box_from(s.at)));
        }
    }

    fn put_posts(&mut self, here: &Here) {
        for p in here.drawing.things(&["ear"]) {
            self.map.posts.push(Post { room: here.inside, body: self.map.structures.len(), lock: here.lock(p.lock) });
            self.map.structures.push(Structure::scenery(here.box_from(p.at)));
        }
    }

    fn put_flocks(&mut self, here: &Here) {
        for f in here.drawing.things(&["flock"]) {
            let (at, first) = (here.pose.middle(f.at), self.map.structures.len());
            self.map.flocks.push(Flock { room: here.inside, at, first, lock: here.lock(f.lock) });
            self.map.structures.extend(Flock::birds(at, f.color()));
        }
    }

    /// On floats: waves go over them, ships do not.
    fn put_lanterns(&mut self, here: &Here) {
        for l in here.drawing.things(&["lantern", "aurora"]) {
            let (float, lock) = (here.box_from(l.at), Some(l.lock).filter(|&l| l != NOTHING));
            let lock = lock.map(|l| here.lock(l));
            self.map.lanterns.push(Lantern {
                room: here.inside,
                at: middle(float),
                color: l.color(),
                lock,
                turns: (l.word == "aurora").then(|| [l.colors[0], l.colors[1], l.colors[2]]),
            });
            let shape = Footprint::rect(float.2 - float.0, float.3 - float.1);
            self.map.structures.push(Structure::ditch_shaped((float.0, float.1), shape));
        }
    }

    fn put_conches(&mut self, here: &Here) {
        for c in here.drawing.things(&["conch"]) {
            let mouth = here.pose.side(c.way());
            self.map.conches.push(Conch { body: self.map.structures.len(), mouth });
            self.map.structures.push(Structure::conch(here.box_from(c.at), mouth));
        }
    }

    /// Lamps and irons: red burns, blue does not. In the order their door shows them, which is
    /// that of the map, whatever the position of the room: along the door if they are spread that
    /// way, across it if not.
    fn put_embers(&mut self, here: &Here) {
        let mut all: Vec<(&Thing, (f32, f32))> =
            here.drawing.things(&["lamp", "iron"]).map(|e| (e, middle(here.box_from(e.at)))).collect();
        let door = here.drawing.things(&["door"]).find(|d| all.iter().any(|(e, _)| e.lock == d.lock));
        let is_upright = door.is_none_or(|d| {
            let (x0, y0, x1, y1) = here.box_from(d.at);
            y1 - y0 >= x1 - x0
        });
        let along = |at: (f32, f32)| if is_upright { (at.1, at.0) } else { at };
        let spread = |of: fn((f32, f32)) -> f32| {
            let of = all.iter().map(|&(_, at)| of(along(at)));
            of.clone().fold(f32::MIN, f32::max) - of.fold(f32::MAX, f32::min)
        };
        let is_along = spread(|at| at.0) > 4.0 * BLOCK as f32;
        let place = |at: (f32, f32)| if is_along { along(at).0 } else { along(at).1 };
        all.sort_by(|a, b| place(a.1).total_cmp(&place(b.1)));
        for (e, _) in all {
            let burns = |k: usize| match e.colors[k] {
                red if red == SHOT_LEVELS[2] => true,
                blue if blue == SHOT_LEVELS[0] => false,
                _ => panic!("a lamp burns, `r`, or not, `b`: {e:?}"),
            };
            let temper = match e.word {
                "lamp" => Temper::Lamp { lit: burns(0), wanted: burns(1) },
                _ => Temper::Iron,
            };
            let (body, lock) = (self.map.structures.len(), here.lock(e.lock));
            self.map.embers.push(Ember { room: here.inside, body, lock, temper });
            self.map.structures.push(Structure::vat(here.box_from(e.at)));
        }
    }

    fn put_hammers(&mut self, here: &Here) {
        for h in here.drawing.things(&["hammer"]) {
            let first = self.map.structures.len();
            for (at, &color) in [h.at, h.to()].into_iter().zip(&h.colors) {
                self.map.structures.push(Structure::trigger(here.box_from(at), color, here.lock(h.lock)));
            }
            self.map.structures[first + 1].fall();
            self.map.hammers.push(Hammers { room: here.inside, heads: [first, first + 1] });
        }
    }

    /// Its doors, and its way out, as thick as two walls: the door fills it.
    fn put_doors(&mut self, here: &Here, set_by: &[(usize, usize)]) {
        let Here { k, drawing, pose, .. } = *here;
        let place = |(&(lock, trigger), fire): (&(usize, usize), &Option<Fire>)| {
            let fire = fire.as_ref()?;
            let (from, at) = (pose.middle(fire.from), pose.middle(fire.at));
            Some((lock, TriggerPlace { trigger, from, at, color: fire.color }))
        };
        let places: Vec<(usize, TriggerPlace)> = set_by.iter().zip(&drawing.fires).filter_map(place).collect();
        let (w, _) = drawing.size();
        let (top, bottom) = drawing.way(w - 1).expect("a room has a way out");
        let gong = drawing.find('G').map(|at| here.box_from(at));
        let gate = gong.unwrap_or_else(|| cells(pose.rect((w - 1, top, w + 1, bottom))));
        for door in drawing.things(&["door"]) {
            let is_out = door.at == (w - 1, top);
            let rect = if is_out { gate } else { here.box_from(door.at) };
            self.map.structures.push(Structure::door(rect, here.lock(door.lock)));
            if is_out {
                // As they are drawn, those of the way out last: the others uncover them.
                let mut asked: Vec<_> = places.iter().filter(|p| p.0 < FOR_A_DETOUR).collect();
                asked.sort_by_key(|p| p.0 == WAY_OUT);
                let triggers = asked.into_iter().map(|p| p.1).collect();
                self.locks.push(Lock { passage: k, door: self.map.structures.len() - 1, triggers });
            }
        }
        if gong.is_some() {
            self.map.structures.push(Structure::gong(gate));
            self.locks.push(Lock { passage: k, door: self.map.structures.len() - 1, triggers: Vec::new() });
        }
        self.passages.push(Passage { from: k, to: k + 1, gate });
    }

    fn put_dens(&mut self, here: &Here, packs: &[Pack], pace: f32) {
        let Some(lock) = here.drawing.den else { return };
        let mouths = |letter| {
            here.drawing.groups(letter).into_iter().map(move |g| mouth(&g, letter == 'u', here.drawing, here.pose))
        };
        let burrows = mouths('n').chain(mouths('u')).collect();
        self.map.dens.push(Den { room: here.inside, burrows, packs: packs.to_vec(), lock: here.lock(lock), pace });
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
