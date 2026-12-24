// SPDX-License-Identifier: GPL-3.0-or-later
//! The boss in play (see `boss`): what all of them share. Their parts move
//! as one, they wake, turn to the player, lose their armor, mend, go home.
//! How each one fights is in a file of its own.

use super::projectiles::around;
use super::{Arena, Events, UNIT_RADIUS, Zone};
use crate::boss::drawing::{POSES, turned_by};
use crate::boss::ullikummi::{COLUMN, Column};
use crate::boss::{Act, Body, Boss, BossKind, Cut, Memory, Mood, Part, Role};
use crate::footprint::Side;
use crate::structure::{Absorbed, Rect, Structure, outward, rects_overlap};
use crate::tuning::{
    BLENDED, BLENDS_FOR, BOMBS_PER_BOSS, BOSS_HOME_SPEED, BOSS_HURRY, BOSS_MENDING, BOSS_SHOVES, BOSS_SNAP, BOSS_SPEED,
    BOSS_TURNS_AFTER, BOSS_TURNS_EVERY, BOSS_TURNS_FROM, BOSS_WAKES, FALLS_AFTER, FLEES_AT, FLEES_FOR, HOLLOWS_EVERY,
    HOLLOWS_KEEP, PLANTED_LEANS, SAFE_AFTER_HIT, SHOT_LEVELS, SHOTS_MAKE, STRIKE_RADIUS, THROWN_SPEED, TURNING_BITES,
    ULLIKUMMI_COOLING,
};

mod ammout;
mod bakunawa;
mod bonnacon;
mod carcinos;
mod eagle;
pub(super) mod flock;
mod ghost_net;
mod great_ear;
mod humbaba;
pub(super) mod kit;
pub(super) mod necks;
pub(super) mod rails;
mod sampo;
mod ullikummi;

/// How far from a point of it a boss still is at most, in cells, and how far
/// out of it what it fires can start.
const BOSS_REACHES: u32 = 120;
const OUT_OF_IT: u32 = 12;

/// How far a boss that cannot turn where it is shifts at once, in cells, twice
/// at most.
const BOSS_SHIFTS: usize = 8;

/// How deep the niches worn in the rock around a room are at most, in cells
/// (see `path_gen`).
const NICHES: f32 = 12.0;

/// A boss as it was put on the map, to put it back.
pub(super) struct Lair {
    boss: Boss,
    structures: Vec<Structure>,
    /// The room it keeps to, and fights in.
    room: Rect,
    /// The boss facing each way, its box starting at (0, 0), and the size of
    /// that box: worked out once, cutting the drawing takes several ticks. None
    /// for one that never turns.
    ways: Vec<(Side, (usize, usize), Vec<Structure>)>,
}

impl Lair {
    fn way(&self, side: Side) -> &(Side, (usize, usize), Vec<Structure>) {
        self.ways.iter().find(|w| w.0 == side).expect("four sides")
    }
}

impl Arena {
    /// The boss of the map, if there is one.
    pub fn boss(&self) -> Option<&Boss> {
        self.boss.as_ref()
    }

    /// Puts a boss on the map, asleep, its box starting at the first of these
    /// places in `room` with room for it: false, and nothing done, if there is
    /// none.
    pub(crate) fn add_boss(
        &mut self,
        kind: BossKind,
        places: impl IntoIterator<Item = (usize, usize)>,
        facing: Side,
        room: Rect,
    ) -> bool {
        // Cut once, away from the edges: some parts are out of its box.
        const FROM: usize = 256;
        let cuts = kind.parts((FROM, FROM), facing);
        let (w, h) = kind.size(facing);
        let moved = |at: (usize, usize)| -> Option<Vec<Structure>> {
            let shifted = |s: &Structure| {
                let (x, y) = s.position();
                let mut s = s.clone();
                s.move_to(((x + at.0).checked_sub(FROM)?, (y + at.1).checked_sub(FROM)?));
                // One can fly behind what comes later and serves the player: it
                // may fall before the door.
                let way =
                    s.exchange().is_none() || self.has_room(&Structure::scenery(with_room_behind(&s, WAY_BEHIND)));
                (way && self.has_room(&s)).then_some(s)
            };
            let on_map = at.0 + w <= self.width && at.1 + h <= self.height;
            if on_map { cuts.iter().map(|p| shifted(&p.structure)).collect() } else { None }
        };
        let Some((at, structures)) = places.into_iter().find_map(|at| Some((at, moved(at)?))) else { return false };
        let first = self.structures.len();
        let part = |(k, p): (usize, &Cut)| Part {
            role: p.role,
            name: p.name,
            hangs_on: p.hangs_on,
            beside: p.beside,
            body: p.body,
            number: first + k,
        };
        let parts = cuts.iter().enumerate().map(part).collect();
        // One turns round the middle of its drawing; several, each round its own.
        let count = 1 + cuts.iter().map(|p| p.body).max().unwrap_or(0);
        let pivot = |body: usize| {
            let of_it = cuts.iter().filter(|p| p.body == body && !p.beside).map(|p| p.structure.bounds());
            let (x, y) = of_it.reduce(around_both).map_or((0.0, 0.0), middle);
            if let Some(&pivot) = kind.pivots(facing).get(body) {
                return pivot;
            }
            if count == 1 { (w as f32 / 2.0, h as f32 / 2.0) } else { (x - FROM as f32, y - FROM as f32) }
        };
        let bodies = (0..count)
            .map(|b| Body { corner: (at.0 as i64, at.1 as i64), travel: 0.0, pose: 0, pivot: pivot(b) })
            .collect();
        let boss = Boss {
            kind,
            facing,
            parts,
            mood: Mood::Asleep,
            bodies,
            flanked: 0,
            turns_from: 0,
            memory: kind.first_memory(),
            bombed: 0,
            gone_at: 0,
        };
        structures.iter().for_each(|s| self.add_structure(s.clone()));
        let sides = [Side::Top, Side::Bottom, Side::Left, Side::Right].into_iter().filter(|_| kind.turns());
        let ways = sides.map(|side| {
            let parts = kind.parts((0, 0), side).into_iter().map(|p| p.structure).collect();
            (side, kind.size(side), parts)
        });
        self.lair = Some(Lair { boss: boss.clone(), structures, room, ways: ways.collect() });
        self.boss = Some(boss);
        true
    }

    /// Puts something in a boss's room: false, and nothing done, if it does not
    /// fit there, or an exchanger's face not in the open.
    pub(crate) fn add_furniture(&mut self, structure: Structure) -> bool {
        let clear = |(x0, y0, x1, y1): Rect| self.has_room(&Structure::scenery((x0, y0, x1, y1)));
        let fits = self.has_room(&structure) && structure.face_room().is_none_or(clear);
        if fits {
            self.add_structure(structure);
        }
        fits
    }

    /// The boss does not take its time to wake up, as if the player had met it.
    pub(crate) fn know_the_boss(&mut self) {
        self.knows_the_boss = true;
    }

    /// Whether the player is in the boss's room, the niches of its walls
    /// included: nobody hides there from a boss gone home.
    pub fn in_the_lair(&self) -> bool {
        self.is_in_the_lair(self.player.x, self.player.y)
    }

    fn is_in_the_lair(&self, x: f32, y: f32) -> bool {
        let Some(Lair { room: (left, top, right, bottom), .. }) = self.lair else { return false };
        let within = |v: f32, low: usize, high: usize| v >= low as f32 - NICHES && v < high as f32 + NICHES;
        within(x, left, right) && within(y, top, bottom)
    }

    /// Whether this move, in cells, would throw the player out of the room of a
    /// boss they fight, not going there by themselves (`dir`): a blow does not
    /// end the fight.
    pub(super) fn is_thrown_out(&self, (dx, dy): (f32, f32), dir: (f32, f32)) -> bool {
        let thrown = dx * dir.0 + dy * dir.1 <= 0.0;
        let fights = self.boss.as_ref().is_some_and(|b| b.is_awake());
        thrown && fights && self.in_the_lair() && !self.is_in_the_lair(self.player.x + dx, self.player.y + dy)
    }

    /// Puts the boss back as it was before the fight, unless it is beaten.
    /// The walls are the caller's to put back (see `put_player`).
    pub(super) fn restore_boss(&mut self) {
        let Some(lair) = self.lair.as_ref().filter(|_| self.boss.as_ref().is_some_and(|b| !b.is_beaten())) else {
            return;
        };
        for (p, s) in lair.boss.parts.iter().zip(&lair.structures) {
            self.structures[p.number] = s.clone();
        }
        self.boss = Some(lair.boss.clone());
        (self.rails, self.flock, self.necks) = (None, None, None);
        for lamp in self.lamps() {
            self.structures[lamp].switch_off();
        }
    }

    /// Parts of the boss just broke, or none: what hangs on a limb falls with
    /// it, the plate once all the limbs are gone, and all of it once its core
    /// is.
    pub(super) fn wear_boss(&mut self, events: &mut Events) {
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_awake()) else { return };
        let beaten = self.all_broken(boss.parts(Role::Core));
        let falls = |p: &&Part| {
            beaten
                || (p.role == Role::Plate && self.all_broken(boss.parts(Role::Limb)))
                || p.hangs_on.is_some_and(|limb| self.all_broken(boss.named(limb)))
        };
        let flees = beaten && boss.kind.flees();
        let falling: Vec<usize> = boss.parts.iter().filter(falls).map(|p| p.number).filter(|_| !flees).collect();
        if flees {
            (0..self.body_count()).for_each(|b| self.leave_the_ground(b));
            self.boss.as_mut().expect("a boss").gone_at = self.tick + FLEES_FOR;
        }
        for i in falling {
            if !self.structures[i].is_broken() {
                self.structures[i].fall();
                self.break_structure(i, events);
            }
        }
        if beaten {
            self.projectiles.clear();
            self.strikes.clear();
            self.winds.clear();
            (self.rails, self.flock, self.necks) = (None, None, None);
            self.boss.as_mut().expect("a boss").mood = Mood::Beaten;
            events.boss_beaten = true;
            self.win_bombs(BOMBS_PER_BOSS, events);
        }
    }

    /// The boss acts for one tick.
    pub(super) fn run_boss(&mut self, tick: u64, events: &mut Events) {
        let inside = self.in_the_lair();
        if let Some(b) = self.boss.as_mut() {
            let up = match b.mood {
                Mood::Asleep if inside && !self.knows_the_boss => {
                    self.knows_the_boss = true;
                    b.mood = Mood::Waking { from: tick, until: tick + BOSS_WAKES };
                    events.boss_met = true;
                    false
                }
                Mood::Asleep => inside,
                Mood::Waking { until, .. } => tick >= until,
                Mood::Fighting(_) | Mood::Beaten => false,
            };
            if up {
                b.mood = Mood::Fighting(b.kind.first_act(tick));
                events.boss_woke = true;
            }
        }
        self.run_away_beaten(tick);
        if self.boss.as_ref().is_some_and(|b| b.is_awake()) && tick.is_multiple_of(HOLLOWS_EVERY) {
            // One that stays still has some too, shut on all sides.
            self.calm_hollows();
        }
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_awake()) else { return };
        if !inside {
            for p in &boss.parts {
                self.structures[p.number].mend(BOSS_MENDING);
            }
            // Nobody to fight: home, once its strike is over.
            if !boss.is_striking() {
                for b in 0..self.body_count() {
                    if self.is_body_aloft(b) {
                        self.land(b);
                    }
                }
                // Nothing comes down any more where it was called.
                self.strikes.clear();
                self.winds.clear();
                for lamp in self.lamps() {
                    self.structures[lamp].switch_off();
                }
                let boss = self.boss.as_mut().expect("a boss");
                boss.mood = Mood::Fighting(boss.kind.first_act(tick));
                self.go_home(events);
                return;
            }
        }
        let act = match boss.mood {
            Mood::Fighting(act) => act,
            Mood::Asleep | Mood::Waking { .. } | Mood::Beaten => return,
        };
        let act = match act {
            Act::Carcinos(act) => Act::Carcinos(self.run_carcinos(act, tick, inside, events)),
            Act::Bonnacon(act) => Act::Bonnacon(self.run_bonnacon(act, tick, events)),
            Act::Ammout(act) => Act::Ammout(self.run_ammout(act, tick, inside, events)),
            Act::GhostNet(act) => Act::GhostNet(self.run_ghost_net(act, tick, events)),
            Act::Eagle(act) => Act::Eagle(self.run_eagle(act, tick, events)),
            Act::Sampo(act) => Act::Sampo(self.run_sampo(act, tick)),
            Act::GreatEar(act) => Act::GreatEar(self.run_great_ear(act, tick, events)),
            Act::Bakunawa(act) => Act::Bakunawa(self.run_bakunawa(act, tick, events)),
            Act::Humbaba(act) => Act::Humbaba(self.run_humbaba(act, tick, events)),
            Act::Kit(play) => match boss.kind {
                BossKind::Kit(recipe) => Act::Kit(self.run_kit(recipe, play, tick, events)),
                _ => act,
            },
            Act::Ullikummi(act) => Act::Ullikummi(self.run_ullikummi(act, tick)),
        };
        self.boss.as_mut().expect("a boss").mood = Mood::Fighting(act);
    }

    fn all_broken(&self, mut parts: impl Iterator<Item = usize>) -> bool {
        parts.all(|i| self.structures[i].is_broken())
    }

    /// Whether waves do nothing for now to this structure, a part of a boss.
    pub fn is_sheltered(&self, i: usize) -> bool {
        if self.structures[i].is_aloft() {
            return true;
        }
        self.boss.as_ref().is_some_and(|b| match b.kind {
            BossKind::Carcinos | BossKind::Bonnacon | BossKind::GhostNet => false,
            // In flight, its body is out of reach; so is the heart of the
            // station in its ring.
            BossKind::Eagle | BossKind::GreatEar | BossKind::Bakunawa => {
                self.limbs_left() > 0 && b.parts(Role::Core).any(|c| c == i)
            }
            BossKind::Kit(_) => b.to_break().any(|c| c == i) && !self.is_open_now(i),
            BossKind::Ammout => self.too_hurt() == Some(i),
            // All that is not lit; not his trunks, which are the player's.
            BossKind::Humbaba => b.to_break().any(|c| c == i) && !self.is_lit(i),
            BossKind::Ullikummi => b.to_break().any(|c| c == i) && !self.is_burning(i),
            // Its stones at rest.
            BossKind::Sampo => {
                b.parts(Role::Core).any(|c| c == i) && !self.grinding().is_some_and(|s| b.named(s).any(|n| n == i))
            }
        })
    }

    /// Whether this structure is a part of a boss that is dark for now: to hurt
    /// later, a core out of reach or a radiance that is not lit.
    pub fn is_dark(&self, i: usize) -> bool {
        self.boss.as_ref().filter(|b| b.is_awake()).is_some_and(|b| {
            let lights_up = matches!(b.kind, BossKind::Humbaba | BossKind::Ullikummi | BossKind::Kit(_))
                && b.parts(Role::Limb).any(|l| l == i);
            (lights_up || b.parts(Role::Core).any(|c| c == i)) && self.is_sheltered(i)
        })
    }

    /// Whether this structure is about to harden: a stone or a column of Ullikummi
    /// that does not burn for long any more.
    pub fn is_cooling(&self, i: usize) -> bool {
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_awake()) else { return false };
        let Memory::Growth(growth) = boss.memory else { return false };
        let soon = |until: u64| until.saturating_sub(self.tick) < ULLIKUMMI_COOLING;
        let column = boss.named(COLUMN).position(|c| c == i);
        match column.map(|k| growth.columns[k]) {
            Some(Column::Burning(until)) => soon(until),
            Some(_) => false,
            None => boss.parts(Role::Limb).any(|l| l == i) && self.is_burning(i) && soon(growth.changes),
        }
    }

    /// What the boss does to the player's flight: the share of their speed they
    /// keep, and how far it pushes them, in cells per tick.
    pub(super) fn flight(&self) -> (f32, (f32, f32)) {
        match self.boss.as_ref().map(|b| b.kind) {
            Some(BossKind::GhostNet) => (self.drag(), (0.0, 0.0)),
            Some(BossKind::Eagle) => (1.0, self.gust().unwrap_or_default()),
            Some(BossKind::Kit(_)) => (1.0, self.blown()),
            Some(
                BossKind::Carcinos
                | BossKind::Bonnacon
                | BossKind::Ammout
                | BossKind::Sampo
                | BossKind::GreatEar
                | BossKind::Bakunawa
                | BossKind::Humbaba
                | BossKind::Ullikummi,
            )
            | None => (1.0, (0.0, 0.0)),
        }
    }

    /// Whether any part of this name still stands.
    pub(crate) fn stands(&self, name: &'static str) -> bool {
        self.boss.as_ref().is_some_and(|b| b.named(name).any(|i| !self.structures[i].is_broken()))
    }

    /// The way the boss's front is: one cell that way.
    fn forward(&self) -> (i64, i64) {
        let (x, y) = outward(self.boss.as_ref().expect("a boss").facing);
        (x as i64, y as i64)
    }

    /// How many of its limbs the boss has left.
    fn limbs_left(&self) -> usize {
        let boss = self.boss.as_ref().expect("a boss");
        boss.parts(Role::Limb).filter(|&i| !self.structures[i].is_broken()).count()
    }

    /// What stands of the boss itself: not what fell or grew beside it.
    fn standing_parts(&self) -> impl Iterator<Item = &Structure> + '_ {
        let boss = self.boss.as_ref().expect("a boss");
        boss.parts.iter().filter(|p| !p.beside).map(|p| &self.structures[p.number]).filter(|s| !s.is_broken())
    }

    /// The box around the boss's standing parts.
    fn boss_box(&self) -> Rect {
        let all = self.standing_parts().map(Structure::bounds).reduce(around_both);
        all.expect("a boss that fights has parts")
    }

    /// How many bodies it has, broken ones included.
    fn body_count(&self) -> usize {
        self.boss.as_ref().map_or(0, |b| b.bodies.len())
    }

    /// The parts of one of its bodies that stand, by number.
    fn numbers_of(&self, body: usize) -> Vec<usize> {
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(|p| p.body == body);
        parts.map(|p| p.number).filter(|&i| !self.structures[i].is_broken()).collect()
    }

    /// The same, without what fell or grew beside the boss.
    fn parts_of(&self, body: usize) -> impl Iterator<Item = &Structure> + '_ {
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(move |p| p.body == body && !p.beside);
        parts.map(|p| &self.structures[p.number]).filter(|s| !s.is_broken())
    }

    /// The box around what stands of one of its bodies, if anything does.
    fn body_box(&self, body: usize) -> Option<Rect> {
        self.parts_of(body).map(Structure::bounds).reduce(around_both)
    }

    /// The same, or that of the whole boss for one wholly broken.
    fn box_or_all(&self, body: usize) -> Rect {
        self.body_box(body).unwrap_or_else(|| self.boss_box())
    }

    fn body_middle(&self, body: usize) -> (f32, f32) {
        middle(self.box_or_all(body))
    }

    /// The first of its bodies that stands.
    fn first_body(&self) -> usize {
        (0..self.body_count()).find(|&b| self.body_box(b).is_some()).unwrap_or(0)
    }

    /// Whether one of its bodies is off the ground.
    fn is_body_aloft(&self, body: usize) -> bool {
        self.parts_of(body).any(Structure::is_aloft)
    }

    /// How far the player is beyond each side of the boss's box (below 0:
    /// not beyond it).
    fn sides(&self) -> [(Side, f32); 4] {
        let (x0, y0, x1, y1) = self.boss_box();
        let (x, y) = (self.player.x, self.player.y);
        [
            (Side::Left, x0 as f32 - x),
            (Side::Right, x - x1 as f32),
            (Side::Top, y0 as f32 - y),
            (Side::Bottom, y - y1 as f32),
        ]
    }

    /// Which side of the boss the player is on, and how far from its box
    /// (below 0: between its legs).
    fn player_side(&self) -> (Side, f32) {
        // In front of it when in doubt: at a corner.
        let facing = self.boss.as_ref().expect("a boss").facing;
        let front = self.sides().into_iter().find(|a| a.0 == facing).expect("four sides");
        let most = self.sides().into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("four sides");
        if front.1 >= BOSS_TURNS_FROM { front } else { most }
    }

    /// Whether the player is in front of the boss: beyond it that way, not
    /// between its limbs.
    fn is_in_front(&self, (side, away): (Side, f32)) -> bool {
        side == self.boss.as_ref().expect("a boss").facing && away >= 0.0
    }

    /// The flank of the boss the player is the nearest to.
    fn player_flank(&self) -> Side {
        let (cx, cy) = middle(self.boss_box());
        if matches!(self.boss.as_ref().expect("a boss").facing, Side::Top | Side::Bottom) {
            if self.player.x < cx { Side::Left } else { Side::Right }
        } else if self.player.y < cy {
            Side::Top
        } else {
            Side::Bottom
        }
    }

    /// The player is on this other side of the boss, `away` cells from it: it
    /// moves off to leave room, then, a moment later, turns to that side.
    fn face_player(&mut self, side: Side, away: f32, events: &mut Events) {
        self.face_player_after(BOSS_TURNS_AFTER, side, away, events);
    }

    /// `face_player`, for a boss that takes this many ticks to react.
    fn face_player_after(&mut self, ticks: u32, side: Side, away: f32, events: &mut Events) {
        let boss = self.boss.as_mut().expect("a boss");
        boss.flanked += 1;
        let due = boss.flanked >= ticks;
        let near = away < BOSS_TURNS_FROM;
        // Someone against its back does not keep it from turning, if it fits
        // around them; someone between its limbs is shoved off first.
        let facing = self.boss.as_ref().expect("a boss").facing;
        if due && away >= 0.0 && side != facing && self.turn_boss(side) {
            return;
        }
        let boss = self.boss.as_mut().expect("a boss");
        // Against it for long, or so near that it cannot turn: shoved off,
        // unhurt.
        let in_the_way = boss.flanked >= 2 * ticks && away < BOSS_SHOVES;
        if (near && due) || in_the_way {
            boss.flanked = 0;
            self.shove(side);
        }
        if near || due {
            self.make_room(side, near, events);
        }
    }

    /// Strikes the ground round a point, in so many ticks: a claw, a fist.
    fn strike_at(&mut self, at: (f32, f32), after: u64) {
        self.call_strike(Zone::Disc { at, radius: STRIKE_RADIUS }, after);
    }

    /// An exchanger of the boss, by name, falls where the ground showed it, at
    /// tick `falls` once called; when it falls now. Someone under it, or just
    /// behind, where it would shut them in, is hit, and it waits for them to leave.
    fn drop_from_above(&mut self, name: &'static str, falls: Option<u64>, tick: u64) -> Option<u64> {
        let i = self.boss.as_ref().expect("a boss").named(name).next().expect("it is drawn");
        if !self.structures[i].is_broken() || falls.is_some_and(|at| tick < at) {
            return falls;
        }
        let taken = rects_overlap(with_room_behind(&self.structures[i], WAY_BEHIND), self.player_cells());
        if falls.is_some() && !taken {
            self.structures[i].grow_back(0.0);
            self.fill_cells(i);
            return falls;
        }
        // Where it is about to fall.
        let (x0, y0, x1, y1) = self.structures[i].bounds();
        let ((x, y), (w, h)) = (self.structures[i].center(), ((x1 - x0) as f32, (y1 - y0) as f32));
        // Its length, and behind it too.
        let half = w.min(h) / 2.0 + WAY_BEHIND as f32 + 2.0;
        let (dx, dy) = if w > h { (w / 2.0 + 4.0, 0.0) } else { (0.0, h / 2.0 + 4.0) };
        self.call_strike(Zone::Lane { from: (x - dx, y - dy), to: (x + dx, y + dy), half }, FALLS_AFTER);
        Some(tick + FALLS_AFTER + 1)
    }

    /// Where the player will be in so many ticks if they go on round the boss as
    /// they do now: as far from it, farther along their circle.
    fn player_soon(&self, ticks: u64) -> (f32, f32) {
        self.player_round(middle(self.boss_box()), ticks)
    }

    /// The same, round another point.
    fn player_round(&self, (cx, cy): (f32, f32), ticks: u64) -> (f32, f32) {
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        let (vx, vy) = self.player.velocity;
        let far = dx.hypot(dy).max(1.0);
        // How fast they go round, in radians per tick.
        let turn = (dx * vy - dy * vx) / (far * far) * ticks as f32;
        let (sin, cos) = turn.sin_cos();
        (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
    }

    /// The standing parts of a body, its middle there, at this step of its turn; and where
    /// its drawing starts then.
    fn body_at(&self, body: usize, (x, y): (f32, f32), pose: u32) -> (Vec<(usize, Structure)>, (i64, i64)) {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let (now, home) = (&boss.bodies[body], &lair.boss.bodies[body]);
        let of_it = |p: &&Part| p.body == body && !self.structures[p.number].is_broken();
        let to = |v: f32, pivot: f32| (v - pivot).round() as i64;
        let corner = (to(x, now.pivot.0), to(y, now.pivot.1));
        if pose == now.pose {
            // Only farther on.
            let moved = |p: &Part| (p.number, moved_with(&self.structures[p.number], now.corner, corner));
            return (boss.parts.iter().filter(of_it).map(moved).collect(), corner);
        }
        // Turned where it is drawn, then moved: at its place its drawing may start off the
        // map.
        let drawn = boss.parts.iter().zip(&lair.structures).filter(|(p, _)| of_it(p));
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = drawn.map(|(p, s)| (p.number, s.clone())).unzip();
        let pivot = (home.corner.0 as f32 + now.pivot.0, home.corner.1 as f32 + now.pivot.1);
        let turned = turned_by(&drawn, pivot, pose).into_iter().map(|s| moved_with(&s, home.corner, corner));
        (numbers.into_iter().zip(turned).collect(), corner)
    }

    /// Whether these parts, as they would be, are in the room of the boss and off all that
    /// is not it: the corners of a room are not all open.
    fn is_off_the_rock(&self, parts: &[(usize, Structure)]) -> bool {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let mut rock = self.structures.iter().filter(|o| !o.is_of_a_boss() && !o.is_broken());
        let inside = parts.iter().all(|(_, s)| {
            let (x0, y0, x1, y1) = s.bounds();
            x0 >= room.0 && y0 >= room.1 && x1 <= room.2 && y1 <= room.3
        });
        inside && !rock.any(|o| parts.iter().any(|(_, s)| o.overlaps(s)))
    }

    /// Puts bodies there, their middle and the step of their turn, all at once; the player
    /// in their way is pushed by the first of these that does. False, and nothing done, if
    /// none does, or rock is in the way.
    fn place_bodies(
        &mut self,
        places: &[(usize, (f32, f32), u32)],
        pushes: impl IntoIterator<Item = (f32, f32)>,
    ) -> bool {
        let mut parts = Vec::new();
        let mut bodies = Vec::new();
        for &(body, at, pose) in places {
            let (moved, corner) = self.body_at(body, at, pose);
            parts.extend(moved);
            bodies.push((body, corner, pose));
        }
        if !pushes.into_iter().any(|push| self.place_parts(parts.clone(), Some(push))) {
            return false;
        }
        let boss = self.boss.as_mut().expect("a boss");
        for (body, corner, pose) in bodies {
            (boss.bodies[body].corner, boss.bodies[body].pose) = (corner, pose);
        }
        true
    }

    /// Turns the parts of one of its bodies of these names round a point, to this step
    /// of a whole turn from how it is drawn. The player in the way is swept along;
    /// some of its parts bite. Nothing done if rock is in the way.
    fn turn_round(
        &mut self,
        body: usize,
        (cx, cy): (f32, f32),
        pose: u32,
        turns: impl Fn(&str) -> bool,
        bites: Option<&[&'static str]>,
        events: &mut Events,
    ) {
        let (Some(boss), Some(lair)) = (self.boss.as_ref(), self.lair.as_ref()) else { return };
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = (boss.parts.iter().zip(&lair.structures))
            .filter(|(p, _)| p.body == body && turns(p.name) && !self.structures[p.number].is_broken())
            .map(|(p, s)| (p.number, moved_with(s, lair.boss.bodies[body].corner, boss.bodies[body].corner)))
            .unzip();
        let parts: Vec<(usize, Structure)> = numbers.into_iter().zip(turned_by(&drawn, (cx, cy), pose)).collect();
        // Rock in its way, never seen: it waits.
        if !self.is_clear(&parts) {
            return;
        }
        // The way it goes where the player is, and away from the middle: the shorter one
        // from the step it was at.
        let clockwise = (pose + POSES - boss.bodies[body].pose) % POSES < POSES / 2;
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        let far = dx.hypot(dy).max(1.0);
        let way = if clockwise { 1.0 } else { -1.0 };
        let (out, along) = ((dx / far, dy / far), (-dy / far * way, dx / far * way));
        let near = self.box_around_player(TURNING_BITES);
        let bitten = |i: usize| bites.is_some_and(|names| names.iter().any(|name| boss.named(name).any(|n| n == i)));
        if parts.iter().any(|(i, s)| bitten(*i) && s.covers_any(near)) {
            self.hit_player((out.0 * 0.6 + along.0 * 0.8, out.1 * 0.6 + along.1 * 0.8), events);
        }
        // Along with it, or aside, a little more each time.
        let pushes = [2.0f32, 3.0, 4.0, 6.0].into_iter().flat_map(|by| {
            [(1.0f32, 0.0f32), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7)]
                .map(|(a, o)| (by * (a * along.0 + o * out.0), by * (a * along.1 + o * out.1)))
        });
        let moved = pushes.into_iter().any(|push| self.place_parts(parts.clone(), Some(push)));
        if moved {
            self.boss.as_mut().expect("a boss").bodies[body].pose = pose;
        } else {
            // Held against the rock by its body: thrown back over it.
            self.hit_player((-along.0, -along.1), events);
        }
    }

    /// Moves a body that is aloft so many cells at once: false, and nothing done, if
    /// that is off the map.
    fn shift_body(&mut self, body: usize, (dx, dy): (i64, i64)) -> bool {
        if (dx, dy) == (0, 0) {
            return true;
        }
        // On the ground, its walls would stay behind.
        if !self.parts_of(body).all(Structure::is_aloft) {
            return false;
        }
        let moved = |i: usize| {
            let mut s = self.structures[i].clone();
            let (x, y) = s.position();
            s.move_to((x.checked_add_signed(dx as isize)?, y.checked_add_signed(dy as isize)?));
            Some((i, s))
        };
        let Some(moved) = self.numbers_of(body).into_iter().map(moved).collect::<Option<Vec<_>>>() else {
            return false;
        };
        // Over what stands there: only the ground it comes down on is asked for.
        for (i, part) in moved {
            self.structures[i].turn_into(part);
        }
        self.carry(body, (dx, dy));
        true
    }

    /// The drawing of a body goes with it, that moved so many cells.
    fn carry(&mut self, body: usize, (dx, dy): (i64, i64)) {
        let corner = &mut self.boss.as_mut().expect("a boss").bodies[body].corner;
        *corner = (corner.0 + dx, corner.1 + dy);
    }

    /// The nearest place to a point where a body could come down, its middle there, that
    /// far at least from the walls: `None` if there is none in reach.
    fn ground_near(&self, body: usize, (x, y): (f32, f32), apart: f32) -> Option<(f32, f32)> {
        let parts: Vec<(usize, Structure)> =
            self.numbers_of(body).into_iter().map(|i| (i, self.structures[i].clone())).collect();
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let b = self.body_box(body)?;
        let (cx, cy) = middle(b);
        let there = ((x - cx).round() as i64, (y - cy).round() as i64);
        // Room to fly between it and the others.
        const BETWEEN: usize = 16;
        let others = (0..self.body_count()).filter(|&o| o != body && !self.is_body_aloft(o));
        let others: Vec<Rect> = others.filter_map(|o| self.body_box(o)).collect();
        let between = |dx: i64, dy: i64| {
            let to = |v: usize, by: i64| v.saturating_add_signed(by as isize);
            let (x0, y0, x1, y1) = (to(b.0, dx), to(b.1, dy), to(b.2, dx), to(b.3, dy));
            let wide = (x0.saturating_sub(BETWEEN), y0.saturating_sub(BETWEEN), x1 + BETWEEN, y1 + BETWEEN);
            others.iter().all(|&o| !rects_overlap(wide, o))
        };
        let free = |&(dx, dy): &(i64, i64)| {
            let on = |v: usize, d: i64, low: usize, high: usize| {
                (v as i64 + d) >= low as i64 - NICHES as i64 && (v as i64 + d) <= high as i64 + NICHES as i64
            };
            let inside = on(b.0, dx, room.0, room.2) && on(b.2, dx, room.0, room.2);
            let inside = inside && on(b.1, dy, room.1, room.3) && on(b.3, dy, room.1, room.3);
            // As far as the room lets it.
            let clear = |v: f32, low: usize, high: usize| {
                let apart = apart.min((high - low) as f32 / 2.0) - 1.0;
                apart <= 0.0 || (v >= low as f32 + apart && v <= high as f32 - apart)
            };
            let inside = inside && clear(cx + dx as f32, room.0, room.2) && clear(cy + dy as f32, room.1, room.3);
            inside && between(dx, dy) && {
                let moved = parts.iter().filter_map(|(i, s)| {
                    let (mut s, (x, y)) = (s.clone(), s.position());
                    s.move_to((x.checked_add_signed(dx as isize)?, y.checked_add_signed(dy as isize)?));
                    Some((*i, s))
                });
                self.is_clear(&moved.collect::<Vec<_>>())
            }
        };
        let around = (0..32).flat_map(|far| {
            (0..16).map(move |k| {
                let (sin, cos) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                let far = far as f32 * 4.0;
                (there.0 + (far * cos).round() as i64, there.1 + (far * sin).round() as i64)
            })
        });
        around.into_iter().find(free).map(|(dx, dy)| (cx + dx as f32, cy + dy as f32))
    }

    /// A boss that fled is a shadow that goes away from the player, over the rock,
    /// and is gone.
    fn run_away_beaten(&mut self, tick: u64) {
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_beaten() && b.kind.flees()) else { return };
        let (gone, standing) = (tick >= boss.gone_at, self.standing_numbers());
        if standing.is_empty() {
            return;
        }
        let (cx, cy) = middle(self.boss_box());
        let (dx, dy) = (cx - self.player.x, cy - self.player.y);
        let far = dx.hypot(dy).max(1.0);
        let by = |v: f32| (v / far * FLEES_AT).round() as isize;
        for i in standing {
            let (x, y) = self.structures[i].position();
            match (x.checked_add_signed(by(dx)), y.checked_add_signed(by(dy))) {
                (Some(x), Some(y)) if !gone => self.structures[i].move_to((x, y)),
                _ => self.structures[i].fall(),
            }
        }
    }

    /// What a part of a boss of the kit takes in: both cannons at once make green,
    /// and little of the two colors it is made of. Else holding both would do for
    /// everything.
    pub(super) fn felt_by_the_boss(&self, i: usize, absorbed: Absorbed) -> Absorbed {
        let of_the_kit = self.boss.as_ref().is_some_and(|b| matches!(b.kind, BossKind::Kit(_)));
        let pure = self.structures[i].color().is_some_and(|c| c == SHOT_LEVELS[0] || c == SHOT_LEVELS[2]);
        if !of_the_kit || !pure || !self.structures[i].is_of_a_boss() {
            return absorbed;
        }
        let lately = |k: usize| self.player.cannons()[k].fired_at().is_some_and(|at| self.tick < at + BLENDS_FOR);
        let share = if lately(0) && lately(1) { BLENDED } else { 1.0 };
        Absorbed { energy: absorbed.energy * share, ..absorbed }
    }

    /// The parts of the boss that stand, by number.
    fn standing_numbers(&self) -> Vec<usize> {
        let boss = self.boss.as_ref().expect("a boss");
        boss.every_part().filter(|&i| !self.structures[i].is_broken()).collect()
    }

    /// A body leaves the ground: neither the waves nor the player meet it.
    fn leave_the_ground(&mut self, body: usize) {
        for i in self.numbers_of(body) {
            if !self.structures[i].is_aloft() {
                self.clear_cells(i);
                self.structures[i].lift(true);
            }
        }
    }

    /// A body comes down where it is. Someone still under it is moved to the
    /// nearest free place: the blow was the strike's to give.
    fn land(&mut self, body: usize) {
        // Where it is, or beside if something stands there.
        let (cx, cy) = self.body_middle(body);
        let ground = self.ground_near(body, (cx, cy), 0.0);
        debug_assert!(ground.is_some() || self.numbers_of(body).is_empty(), "no ground to come down on");
        if let Some((x, y)) = ground {
            self.shift_body(body, ((x - cx).round() as i64, (y - cy).round() as i64));
        }
        // Those broken on the way too.
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(|p| p.body == body);
        let all: Vec<usize> = parts.map(|p| p.number).collect();
        all.into_iter().for_each(|i| self.structures[i].lift(false));
        self.numbers_of(body).into_iter().for_each(|i| self.fill_cells(i));
        let (x, y) = (self.player.x, self.player.y);
        // Nobody under it, or not in its room any more.
        if self.fits(x, y) {
            return;
        }
        let around =
            (0..100).flat_map(|far| (0..24).map(move |k| (far as f32, k as f32 * std::f32::consts::TAU / 24.0)));
        let mut places = around.map(|(far, angle)| (x + far * angle.cos(), y + far * angle.sin()));
        if let Some(at) = places.find(|&(x, y)| self.fits(x, y) && self.is_in_the_lair(x, y)) {
            (self.player.x, self.player.y) = at;
        }
    }

    /// Throws the player off, away from this side of the boss, unhurt.
    fn shove(&mut self, side: Side) {
        let (x, y) = outward(side);
        self.player.velocity = (x * THROWN_SPEED, y * THROWN_SPEED);
    }

    /// Whether the player leans on the boss's box, or hides between its limbs.
    fn is_by_its_box(&self) -> bool {
        self.sides().into_iter().all(|(_, away)| away < PLANTED_LEANS)
    }

    /// The box around the player, this many cells beyond it.
    fn box_around_player(&self, beyond: f32) -> Rect {
        let (x, y, r) = (self.player.x, self.player.y, UNIT_RADIUS + beyond);
        ((x - r).max(0.0) as usize, (y - r).max(0.0) as usize, (x + r) as usize + 1, (y + r) as usize + 1)
    }

    /// Whether the player is this near to one of its parts, in cells.
    fn is_by_its_parts(&self, near: f32) -> bool {
        let around = self.box_around_player(near);
        self.standing_parts().any(|s| !s.is_aloft() && s.covers_any(around))
    }

    /// For one that never moves, nor makes room: someone who stays `near` it is
    /// thrown off, unhurt.
    fn shake_off(&mut self, near: bool) {
        let boss = self.boss.as_mut().expect("a boss");
        boss.flanked = if near { boss.flanked + 1 } else { 0 };
        if boss.flanked >= BOSS_TURNS_AFTER {
            boss.flanked = 0;
            let (side, _) = self.player_side();
            self.shove(side);
        }
    }

    /// Turns to this side, where the player is out of its reach, making room
    /// for that first: true once done.
    fn come_from(&mut self, side: Side, events: &mut Events) -> bool {
        let away = self.sides().into_iter().find(|s| s.0 == side).expect("four sides").1;
        if away >= BOSS_TURNS_FROM && self.turn_boss(side) {
            return true;
        }
        self.make_room(side, true, events);
        false
    }

    /// Moves the boss off the player, who is on this side of it: straight
    /// away from them when `near`, else toward the middle of its room, where
    /// it can turn. Never onto them.
    fn make_room(&mut self, side: Side, near: bool, events: &mut Events) {
        let facing = self.boss.as_ref().expect("a boss").facing;
        let (cx, cy) = middle(self.boss_box());
        let (rx, ry) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let sign = |v: f32| if v.abs() < 1.0 { 0 } else { v.signum() as i64 };
        let step = |side| {
            let (x, y) = outward(side);
            (x as i64, y as i64)
        };
        let (px, py) = step(side);
        let off = (-px, -py);
        let ways = [(sign(rx - cx), 0), (0, sign(ry - cy))];
        let ways = if near { [off, ways[0], ways[1], step(facing)] } else { [ways[0], ways[1], off, step(facing)] };
        for way in ways.into_iter().filter(|&w| w != (0, 0) && w != (px, py)) {
            if self.move_boss(way, BOSS_SPEED * BOSS_HURRY, false, events) != Moved::Blocked {
                return;
            }
        }
    }

    /// Turns the boss to face `side`, around its middle (as near as its room
    /// lets it): false, and nothing done, if something is in the way.
    fn turn_boss(&mut self, side: Side) -> bool {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        // Not back and forth.
        if self.tick < boss.turns_from {
            return false;
        }
        let (parts, (left, top), (w, h)) = (boss.parts.clone(), boss.corner(), lair.way(boss.facing).1);
        let (_, (nw, nh), way) = lair.way(side);
        let (room, nw, nh) = (lair.room, *nw, *nh);
        if room.2 - room.0 < nw || room.3 - room.1 < nh {
            return false;
        }
        let x = (left + w / 2).saturating_sub(nw / 2).clamp(room.0, room.2 - nw);
        let y = (top + h / 2).saturating_sub(nh / 2).clamp(room.1, room.3 - nh);
        // Held there, by the rock or the player: a little nearer the middle of
        // the room.
        let (mx, my) = ((room.0 + room.2 - nw) / 2, (room.1 + room.3 - nh) / 2);
        let nearer = |v: usize, middle: usize, by: usize| {
            if v < middle { (v + by).min(middle) } else { v.saturating_sub(by).max(middle) }
        };
        let places = [0, 1, 2].map(|k| (nearer(x, mx, k * BOSS_SHIFTS), nearer(y, my, k * BOSS_SHIFTS)));
        let way = way.clone();
        let turned = |(x, y): (usize, usize)| {
            let shifted = |s: &Structure| {
                let (mut s, at) = (s.clone(), s.position());
                s.move_to((at.0 + x, at.1 + y));
                s
            };
            parts.iter().map(|p| p.number).zip(way.iter().map(shifted)).collect::<Vec<_>>()
        };
        let there = places.into_iter().find(|&at| {
            let (_, standing): (Vec<_>, Vec<_>) =
                turned(at).into_iter().partition(|&(i, _)| self.structures[i].is_broken());
            self.place_parts(standing, None)
        });
        let Some((x, y)) = there else { return false };
        // The broken ones follow, to grow back in their place.
        for (i, s) in turned((x, y)) {
            if self.structures[i].is_broken() {
                self.structures[i].turn_into(s);
            }
        }
        let boss = self.boss.as_mut().expect("a boss");
        (boss.facing, boss.bodies[0].corner, boss.flanked) = (side, (x as i64, y as i64), 0);
        boss.turns_from = self.tick + BOSS_TURNS_EVERY;
        boss.memory.faced_anew();
        true
    }

    /// Whether these parts of the boss, as they would be, are on the map and
    /// on nothing else than themselves.
    fn is_clear(&self, parts: &[(usize, Structure)]) -> bool {
        let moves = |j: usize| parts.iter().any(|p| p.0 == j);
        let others = || self.structures.iter().enumerate().filter(|&(j, o)| !o.is_broken() && !moves(j));
        parts.iter().all(|(_, s)| {
            let (_, _, right, bottom) = s.bounds();
            right <= self.width && bottom <= self.height && !others().any(|(_, o)| o.overlaps(s))
        })
    }

    /// Gives standing parts of the boss, by number, a new place or shape, all
    /// at once. The player in their way is pushed along by `push`, in cells.
    /// False, and nothing done, if something is in the way, or the player and
    /// they cannot be pushed.
    fn place_parts(&mut self, parts: Vec<(usize, Structure)>, push: Option<(f32, f32)>) -> bool {
        if !self.is_clear(&parts) {
            return false;
        }
        // Aloft, it goes over them.
        let touches = |player: Rect| parts.iter().any(|(_, s)| !s.is_aloft() && s.covers_any(player));
        if touches(self.player_cells()) {
            let Some((dx, dy)) = push else { return false };
            let was = (self.player.x, self.player.y);
            let (x, y) = (was.0 + dx, was.1 + dy);
            // Nor out of the room: that would end the fight.
            if !self.fits(x, y) || (self.in_the_lair() && !self.is_in_the_lair(x, y)) {
                return false;
            }
            (self.player.x, self.player.y) = (x, y);
            if touches(self.player_cells()) {
                (self.player.x, self.player.y) = was;
                return false;
            }
        }
        let of_the_boss = &self.boss.as_ref().expect("a boss").parts;
        let has_moved = |b: usize| of_the_boss.iter().any(|p| p.body == b && parts.iter().any(|m| m.0 == p.number));
        let moved: Vec<usize> = (0..self.body_count()).filter(|&b| has_moved(b)).collect();
        // Their old cells first: one may take the place of another.
        parts.iter().for_each(|&(i, _)| self.clear_cells(i));
        for (i, s) in parts {
            self.structures[i].turn_into(s);
            self.fill_cells(i);
        }
        moved.into_iter().for_each(|b| self.calm_hollows_of(b));
        true
    }

    /// Takes a little of the waves in the hollows of the boss, each time it moves.
    /// Between walls that go back and forth, a wave caught there is pushed as a
    /// swing is: it would grow for ever, by itself. Never of a shot: only once a wave
    /// is higher than they make, or long after the last one.
    fn calm_hollows(&mut self) {
        (0..self.body_count()).for_each(|b| self.calm_hollows_of(b));
    }

    /// Those of one of its bodies: the room lies between two of them.
    fn calm_hollows_of(&mut self, body: usize) {
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return };
        // From the first to the last cell of it in each row, and in each column.
        let (mut rows, mut columns) = (vec![(usize::MAX, 0); y1 - y0], vec![(usize::MAX, 0); x1 - x0]);
        for part in self.parts_of(body).filter(|s| !s.is_aloft()) {
            for (y, a, b) in part.spans_in((x0, y0, x1, y1)) {
                let row = &mut rows[y - y0];
                *row = (row.0.min(a), row.1.max(b));
                for column in &mut columns[a - x0..b - x0] {
                    *column = (column.0.min(y), column.1.max(y + 1));
                }
            }
        }
        let mut hollows = Vec::new();
        for (y, &(from, to)) in (y0..y1).zip(&rows) {
            // The row's own hollow, then those that columns shut above and below.
            let shut = |x: usize| (from..to).contains(&x) || (columns[x - x0].0..columns[x - x0].1).contains(&y);
            let mut x = x0;
            while x < x1 {
                let start = x;
                while x < x1 && shut(x) == shut(start) {
                    x += 1;
                }
                if shut(start) {
                    hollows.push((y, (start, x)));
                }
            }
        }
        let grows = || hollows.iter().any(|&(y, xs)| self.medium.highest(y, xs) > SHOTS_MAKE);
        if self.medium.is_long_after_shots() || grows() {
            hollows.into_iter().for_each(|(y, xs)| self.medium.calm(y, xs, HOLLOWS_KEEP));
        }
    }

    /// Puts a broken part of the boss where it would be now, whole.
    fn bring_part(&mut self, i: usize) {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let k = boss.every_part().position(|p| p == i).expect("a part of the boss");
        let corner = boss.bodies[boss.parts[k].body].corner;
        let mut part = lair.way(boss.facing).2[k].clone();
        let (x, y) = part.position();
        part.move_to((on_map(x as i64 + corner.0), on_map(y as i64 + corner.1)));
        self.structures[i].turn_into(part);
    }

    /// Whether the boss could go so many cells that way: no rock nearer.
    fn has_way(&self, (dx, dy): (i64, i64), far: i64) -> bool {
        let boss = self.boss.as_ref().expect("a boss");
        let standing = || boss.every_part().map(|i| &self.structures[i]).filter(|s| !s.is_broken());
        standing().all(|s| {
            let (x, y) = s.position();
            let at = (x.checked_add_signed((dx * far) as isize), y.checked_add_signed((dy * far) as isize));
            let (Some(x), Some(y)) = at else { return false };
            let mut others = self.structures.iter().filter(|o| !o.is_of_a_boss() && !o.is_broken());
            !others.any(|o| s.overlaps_at((x, y), o))
        })
    }

    /// The part the boss strikes the player with: the nearest limb to the
    /// side, or its core once it has none.
    fn striking_part(&self) -> usize {
        let boss = self.boss.as_ref().expect("a boss");
        let off = |&i: &usize| self.player_from(i).0.abs();
        let limbs = boss.parts(Role::Limb).filter(|&i| !self.structures[i].is_broken());
        limbs.min_by(|a, b| off(a).total_cmp(&off(b))).or(boss.parts(Role::Core).next()).expect("a boss has a core")
    }

    /// Whether the player is within the width of a part of the boss.
    fn lined_up(&self, part: usize) -> bool {
        let (w, h) = self.structures[part].shape().size();
        let facing = self.boss.as_ref().expect("a boss").facing;
        let wide = if matches!(facing, Side::Top | Side::Bottom) { w } else { h };
        self.player_from(part).0.abs() < wide as f32 / 2.0
    }

    /// Whether a standing part of this body of the boss is there.
    fn is_in_the_body(&self, body: usize, (x, y): (f32, f32)) -> bool {
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let (x, y) = (x as usize, y as usize);
        self.parts_of(body).any(|s| s.covers_any((x, y, x + 1, y + 1)))
    }

    /// Where a projectile of this radius, going that way from a point of the
    /// boss, is clear of it for good: `None` if a wall is there.
    fn way_out(&self, from: (f32, f32), angle: f32, radius: f32) -> Option<(f32, f32)> {
        self.way_out_of(0, from, angle, radius)
    }

    /// The same, from one of its bodies: clear of that one.
    fn way_out_of(&self, body: usize, (x, y): (f32, f32), angle: f32, radius: f32) -> Option<(f32, f32)> {
        let place = |far: u32| (x + far as f32 * angle.cos(), y + far as f32 * angle.sin());
        // The whole of it, not its middle alone: a root may stick out beside.
        let touches = |far: &u32| around(place(*far), radius).into_iter().any(|p| self.is_in_the_body(body, p));
        let out = (0..BOSS_REACHES).rev().find(touches).map_or(0, |far| far + 1);
        (out..out + OUT_OF_IT).map(place).find(|&at| self.has_room_for(at, radius))
    }

    /// Goes sideways to bring its core in front of the player: `None` once it
    /// is.
    fn sidle(&mut self, speed: f32, events: &mut Events) -> Option<Moved> {
        let core = self.boss.as_ref().expect("a boss").parts(Role::Core).next().expect("a boss has a core");
        let (off, _) = self.player_from(core);
        if off.abs() <= 2.0 {
            return None;
        }
        let step = off.signum() as i64;
        let way = if self.forward().0 == 0 { (step, 0) } else { (0, step) };
        Some(self.move_boss(way, speed, false, events))
    }

    /// Goes back where it was at first, facing the way in. Several bodies would block
    /// one another: they are there at once.
    fn go_home(&mut self, events: &mut Events) {
        if self.body_count() > 1 {
            self.put_home();
            return;
        }
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let (home, facing) = (lair.boss.corner(), lair.boss.facing);
        if self.boss.as_ref().expect("a boss").facing != facing && self.turn_boss(facing) {
            return;
        }
        let boss = self.boss.as_ref().expect("a boss");
        let (turned, here) = (boss.facing == facing, boss.corner());
        // Turned another way still, for want of room: toward the middle.
        let (to, from) = if turned {
            ((home.0 as f32, home.1 as f32), (here.0 as f32, here.1 as f32))
        } else {
            (middle(self.lair.as_ref().expect("a lair").room), middle(self.boss_box()))
        };
        let sign = |v: f32| if v.abs() < 1.0 { 0 } else { v.signum() as i64 };
        for way in [(sign(to.0 - from.0), 0), (0, sign(to.1 - from.1))] {
            if way == (0, 0) {
                continue;
            }
            if self.move_boss(way, BOSS_HOME_SPEED, false, events) != Moved::Blocked {
                return;
            }
        }
    }

    /// Its bodies are where they were at first, as they were drawn: at once, the player
    /// is not there to see it.
    fn put_home(&mut self) {
        (self.rails, self.flock, self.necks) = (None, None, None);
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let boss = self.boss.as_ref().expect("a boss");
        let is_away = |b: usize| {
            let (now, first) = (&boss.bodies[b], &lair.boss.bodies[b]);
            (now.corner, now.pose) != (first.corner, first.pose)
        };
        let (homes, parts) = (lair.boss.bodies.clone(), boss.parts.iter().zip(&lair.structures));
        let moved = parts.filter(|(p, _)| is_away(p.body)).map(|(p, s)| (p.number, s.clone()));
        let moved: Vec<(usize, Structure)> = moved.collect();
        if moved.is_empty() {
            return;
        }
        // Their old cells first: one may have been where another goes. What only came
        // later is gone again.
        for (i, first) in &moved {
            if !self.structures[*i].is_broken() {
                self.clear_cells(*i);
            }
            if first.is_broken() {
                self.structures[*i].fall();
            }
        }
        for (i, s) in moved {
            self.structures[i].turn_into(s);
            if !self.structures[i].is_broken() {
                self.fill_cells(i);
            }
        }
        self.boss.as_mut().expect("a boss").bodies = homes;
    }

    /// Where the player is from a part of the boss: how far to the side of
    /// its middle, and how far ahead of its front.
    fn player_from(&self, part: usize) -> (f32, f32) {
        let facing = self.boss.as_ref().expect("a boss").facing;
        let (x0, y0, x1, y1) = self.structures[part].bounds();
        let (px, py) = (self.player.x, self.player.y);
        let (cx, cy) = self.structures[part].center();
        match facing {
            Side::Top => (px - cx, y0 as f32 - py),
            Side::Bottom => (px - cx, py - y1 as f32),
            Side::Left => (py - cy, x0 as f32 - px),
            Side::Right => (py - cy, px - x1 as f32),
        }
    }

    /// `move_body`, for a boss that is a single one.
    fn move_boss(&mut self, way: (i64, i64), speed: f32, strikes: bool, events: &mut Events) -> Moved {
        self.move_body(0, way, speed, strikes, events)
    }

    /// Moves a whole body toward `(dx, dy)` (one cell) at `speed` cells per
    /// tick. The player in its way is pushed along, or hit and thrown when
    /// it `strikes`; anything else blocks it.
    fn move_body(
        &mut self,
        body: usize,
        (dx, dy): (i64, i64),
        speed: f32,
        strikes: bool,
        events: &mut Events,
    ) -> Moved {
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return Moved::Blocked };
        let moving = &mut self.boss.as_mut().expect("a boss").bodies[body];
        // Never more than a step ahead: held by a wall, it gathers no speed.
        // That step stays due, for another way.
        moving.travel = (moving.travel + speed).min(1.0 + speed);
        if moving.travel < 1.0 {
            return Moved::Not;
        }
        let parts = self.numbers_of(body);
        // It never leaves its room, even by a way in as wide as itself.
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let deep = NICHES as i64;
        let out = (dx < 0 && x0 as i64 + dx < room.0 as i64 - deep)
            || (dx > 0 && x1 as i64 + dx > room.2 as i64 + deep)
            || (dy < 0 && y0 as i64 + dy < room.1 as i64 - deep)
            || (dy > 0 && y1 as i64 + dy > room.3 as i64 + deep);
        if out {
            return Moved::Blocked;
        }
        let step = |v: usize, by: i64| v.checked_add_signed(by as isize);
        let moved = |i: usize| {
            let mut s = self.structures[i].clone();
            let (x, y) = s.position();
            s.move_to((step(x, dx)?, step(y, dy)?));
            Some((i, s))
        };
        let Some(moved) = parts.into_iter().map(moved).collect::<Option<Vec<_>>>() else { return Moved::Blocked };
        // A strike snaps a little around it; not through a wall.
        let player = self.player_cells();
        let by = BOSS_SNAP;
        let around = (player.0.saturating_sub(by), player.1.saturating_sub(by), player.2 + by, player.3 + by);
        let hit = strikes && moved.iter().any(|(_, s)| s.covers_any(around)) && self.is_clear(&moved);
        if hit {
            self.hit_player((dx as f32, dy as f32), events);
        }
        if !self.place_parts(moved, Some((dx as f32, dy as f32))) {
            return Moved::Blocked;
        }
        self.boss.as_mut().expect("a boss").bodies[body].travel -= 1.0;
        self.carry(body, (dx, dy));
        Moved::Step
    }

    /// The player takes a hit and is thrown that way, unless it was hit just
    /// before.
    pub(super) fn hit_player(&mut self, (dx, dy): (f32, f32), events: &mut Events) {
        if self.tick < self.safe_until {
            return;
        }
        self.safe_until = self.tick + SAFE_AFTER_HIT;
        self.player.velocity = (dx * THROWN_SPEED, dy * THROWN_SPEED);
        self.player.hull = self.player.hull.saturating_sub(1);
        events.hit = true;
        events.game_over = self.player.hull == 0;
    }
}

/// The way left behind an exchanger of a boss, in cells: the ship is 8 wide.
const WAY_BEHIND: usize = 12;

/// The box of an exchanger and this many cells behind it, away from its face.
fn with_room_behind(exchanger: &Structure, cells: usize) -> Rect {
    let (x0, y0, x1, y1) = exchanger.bounds();
    match exchanger.exchange().expect("an exchanger").face {
        Side::Top => (x0, y0, x1, y1 + cells),
        Side::Bottom => (x0, y0.saturating_sub(cells), x1, y1),
        Side::Left => (x0, y0, x1 + cells, y1),
        Side::Right => (x0.saturating_sub(cells), y0, x1, y1),
    }
}

/// A part of a boss as it is drawn, its box starting there instead.
fn moved_with(part: &Structure, from: (i64, i64), to: (i64, i64)) -> Structure {
    let mut part = part.clone();
    let (x, y) = part.position();
    part.move_to((on_map(x as i64 + to.0 - from.0), on_map(y as i64 + to.1 - from.1)));
    part
}

/// A place on the map, from the left or the top: never before it.
fn on_map(v: i64) -> usize {
    v.max(0) as usize
}

/// The box around two.
fn around_both(a: Rect, b: Rect) -> Rect {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// The middle of a rectangle.
fn middle((x0, y0, x1, y1): Rect) -> (f32, f32) {
    ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
}

/// What came of a move of the boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// Less than a cell for now.
    Not,
    Step,
    Blocked,
}
