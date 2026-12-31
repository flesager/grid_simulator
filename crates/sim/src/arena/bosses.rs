// SPDX-License-Identifier: GPL-3.0-or-later
//! The boss in play (see `boss`): what all of them share. Their parts move
//! as one, they wake, turn to the player, lose their armor, mend, go home.
//! How each one fights is in a file of its own.

use super::{Arena, Events, UNIT_RADIUS, Zone};

use crate::boss::ullikummi::{COLUMN, Column};
use crate::boss::{Act, Body, Boss, BossKind, Cut, Memory, Mood, Part, Role};
use crate::footprint::Side;
use crate::structure::{Absorbed, Rect, Structure, middle, outward, rects_overlap};
use crate::tuning::{
    BLENDED, BLENDS_FOR, BOMBS_PER_BOSS, BOSS_HOME_SPEED, BOSS_HURRY, BOSS_MENDING, BOSS_SHOVES, BOSS_SPEED,
    BOSS_TURNS_AFTER, BOSS_TURNS_EVERY, BOSS_TURNS_FROM, BOSS_WAKES, FALLS_AFTER, FLEES_AT, FLEES_FOR, HOLLOWS_EVERY,
    PLANTED_LEANS, SAFE_AFTER_HIT, SHOT_LEVELS, STRIKE_RADIUS, THROWN_SPEED, ULLIKUMMI_COOLING,
};
use bodies::on_map;

mod ammout;
mod bakunawa;
mod ball;
pub(super) mod bells;
mod bodies;
mod bonnacon;
mod carcinos;
pub(super) mod cart;
mod clouds;
mod colossi;
mod dunes;
mod eagle;
pub(super) mod fair;
pub(super) mod flock;
mod gallop;
pub(super) mod garden;
mod ghost_net;
mod great_ear;
mod halves;
pub(super) mod holds;
mod humbaba;
pub(super) mod kit;
pub(super) mod kite;
pub(super) mod laid;
pub(super) mod lantern;
mod masts;
mod mirage;
pub(super) mod necks;
pub(super) mod net;
pub(super) mod porters;
pub(super) mod rails;
mod rank;
pub(super) mod runs;
mod sampo;
mod shells;
pub(super) mod silence;
pub(super) mod simoom;
mod spines;
pub(super) mod stinger;
pub(super) mod storms;
mod swims;
pub(super) mod tails;
mod ullikummi;
mod waters;
pub(super) mod wood;

/// How far from a point of it a boss still is at most, in cells, and how far
/// out of it what it fires can start.
const BOSS_REACHES: u32 = 120;
const OUT_OF_IT: u32 = 12;

/// How far a boss that cannot turn where it is shifts at once, in cells, twice
/// at most.
const BOSS_SHIFTS: usize = 8;

use super::winds::NICHES;

/// What a boss of several bodies keeps as it moves them, from the first time it does until
/// it is put back, goes home or is beaten.
#[derive(Clone, Debug)]
pub(super) enum Moving {
    Train(rails::Rails),
    Flock(flock::Flock),
    Necks(necks::Necks),
    /// Ruts, a point every cell, and how far along them it is.
    Cart(Vec<(f32, f32)>, f32),
    Swim(swims::Swim),
    /// Where each head that drags a tail went.
    Tails(tails::Trails),
}

/// A drawing of a body, where the boss was put: its parts in order, and the point it turns round.
#[derive(Clone)]
struct Drawn {
    body: usize,
    parts: Vec<Structure>,
    pivot: (f32, f32),
}

/// A boss as it was put on the map, to put it back.
pub(super) struct Lair {
    boss: Boss,
    structures: Vec<Structure>,
    /// All the drawings of its bodies: those `structures` starts from, one for each body, then the
    /// others.
    drawings: Vec<Drawn>,
    /// Which of them each body is drawn as now, in `structures` too.
    drawn_as: Vec<usize>,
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
        let first = |body: usize| {
            let parts = cuts.iter().zip(&structures).filter(|(c, _)| c.body == body).map(|(_, s)| s.clone());
            Drawn { body, parts: parts.collect(), pivot: boss.bodies[body].pivot }
        };
        let others = kind.other_drawings().into_iter().map(|(body, other)| {
            let there = |s: Structure| bodies::moved_with(&s, (0, 0), (at.0 as i64, at.1 as i64));
            let parts = other.parts((0, 0), facing).into_iter().map(|p| there(p.structure)).collect();
            Drawn { body, parts, pivot: other.pivots(facing)[0] }
        });
        let drawings: Vec<Drawn> = (0..count).map(first).chain(others).collect();
        let ways = ways.collect();
        self.lair = Some(Lair { boss: boss.clone(), structures, drawings, drawn_as: (0..count).collect(), room, ways });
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

    /// The room a boss keeps to, if there is one.
    pub(super) fn lair_room(&self) -> Option<Rect> {
        self.lair.as_ref().map(|lair| lair.room)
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
        self.lair.as_ref().is_some_and(|lair| super::winds::is_in_or_its_niches(lair.room, (x, y)))
    }

    /// Whether this move, in cells, would throw the player out of the room of a
    /// boss they fight, or of enemies that live there, not going there by themselves
    /// (`dir`): a blow does not end the fight.
    pub(super) fn is_thrown_out(&self, (dx, dy): (f32, f32), dir: (f32, f32)) -> bool {
        let thrown = dx * dir.0 + dy * dir.1 <= 0.0;
        let fights = self.boss.as_ref().is_some_and(|b| b.is_awake());
        let (x, y) = (self.player.x + dx, self.player.y + dy);
        let leaves_the_boss = fights && self.in_the_lair() && !self.is_in_the_lair(x, y);
        thrown && (leaves_the_boss || self.leaves_a_den((x, y)))
    }

    /// Puts the boss back as it was before the fight, unless it is beaten.
    /// The walls are the caller's to put back (see `put_player`).
    pub(super) fn restore_boss(&mut self) {
        self.take_its_first_shape();
        self.mend_the_net();
        let Some(lair) = self.lair.as_ref().filter(|_| self.boss.as_ref().is_some_and(|b| !b.is_beaten())) else {
            return;
        };
        for (p, s) in lair.boss.parts.iter().zip(&lair.structures) {
            self.structures[p.number] = s.clone();
        }
        self.boss = Some(lair.boss.clone());
        self.moving = None;
        for lamp in self.lamps() {
            self.structures[lamp].switch_off();
        }
        self.let_the_waters_be();
        self.let_the_sand_be();
        self.let_the_storm_be();
        self.dismiss_the_porters();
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
            self.strikes.retain(|s| s.is_a_look());
            self.calm_the_winds_of(self.lair.as_ref().expect("a boss has a lair").room);
            self.moving = None;
            self.dismiss_the_porters();
            self.boss.as_mut().expect("a boss").mood = Mood::Beaten;
            // Its rule no longer says so: the lamps burn, the glass is whole.
            self.light_the_fair(true);
            self.crack_the_glass(false);
            events.boss_beaten = true;
            if self.boss_leaves_a_bomb {
                self.win_bombs(BOMBS_PER_BOSS, events);
            }
        }
    }

    /// The boss acts for one tick.
    pub(super) fn run_boss(&mut self, tick: u64, events: &mut Events) {
        // It holds them again this tick, or lets them go.
        self.whirl = None;
        // So does what it has made of glass.
        self.panes.clear();
        let was_held = self.held.take().is_some();
        self.boss_acts(tick, events);
        if was_held && self.held.is_none() {
            self.find_room_for_the_player();
        }
    }

    fn boss_acts(&mut self, tick: u64, events: &mut Events) {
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
                        // Several are all put back where they were at first: wherever this is.
                        if self.body_count() > 1 { self.come_down_there(b) } else { self.land(b) }
                    }
                }
                // Nothing comes down any more where it was called; eyes of other rooms go on.
                self.strikes.retain(|s| s.is_a_look());
                // What it took of the ship is the ship's again.
                self.give_the_voices_back();
                self.calm_the_winds_of(self.lair.as_ref().expect("a boss has a lair").room);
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
        parts.all(|i| self.structures[i].is_destroyed())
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
        let kind = self.boss.as_ref().map(|b| b.kind);
        // In a room, whoever a hand of those who live there holds.
        if let Some((kept, (dx, dy))) = self.held_by_a_hand() {
            let water = self.carried_by_the_water();
            return (kept, (dx + water.0, dy + water.1));
        }
        let kept = if kind == Some(BossKind::GhostNet) { self.drag() } else { 1.0 };
        let gust = if kind == Some(BossKind::Eagle) { self.gust() } else { None };
        let (wind, water) = (self.blown(), self.carried_by_the_water());
        (kept, gust.unwrap_or((wind.0 + water.0, wind.1 + water.1)))
    }

    /// Whether any part of this name stands there, on the map: not one that is only away either.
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
        // Gone for a while: where it was.
        let every = || self.boss.as_ref().expect("a boss").parts.iter().map(|p| self.structures[p.number].bounds());
        all.or_else(|| every().reduce(around_both)).expect("a boss that fights has parts")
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
    pub(crate) fn player_round(&self, (cx, cy): (f32, f32), ticks: u64) -> (f32, f32) {
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        let (vx, vy) = self.player.velocity;
        let far = dx.hypot(dy).max(1.0);
        // How fast they go round, in radians per tick.
        let turn = (dx * vy - dy * vx) / (far * far) * ticks as f32;
        let (sin, cos) = turn.sin_cos();
        (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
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

    /// How much more this part of the boss takes now, if its trick just worked (see `Recipe::helpless`).
    fn how_helpless(&self, i: usize) -> f32 {
        let boss = self.boss.as_ref().filter(|_| self.structures[i].is_of_a_boss());
        boss.map_or(1.0, |b| match (b.kind, b.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) if play.aside() == Some(0) => recipe.helpless,
            _ => 1.0,
        })
    }

    /// What a part of a boss of the kit takes in: both cannons at once make green,
    /// and little of the two colors it is made of. Else holding both would do for
    /// everything.
    pub(super) fn felt_by_the_boss(&self, i: usize, absorbed: Absorbed) -> Absorbed {
        let of_the_kit = self.boss.as_ref().is_some_and(|b| matches!(b.kind, BossKind::Kit(_)));
        let pure = self.structures[i].color().is_some_and(|c| c == SHOT_LEVELS[0] || c == SHOT_LEVELS[2]);
        let absorbed = Absorbed { energy: absorbed.energy * self.how_helpless(i), ..absorbed };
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
    /// one another, as what stands in its room would: they are there at once.
    fn go_home(&mut self, events: &mut Events) {
        self.take_its_first_shape();
        self.dismiss_the_porters();
        self.let_the_waters_be();
        self.let_the_sand_be();
        self.let_the_storm_be();
        // Nor one that is not there now: its rule brings it back.
        if self.body_count() > 1 || self.body_box(0).is_none() || !self.masts.is_empty() || !self.net().0.is_empty() {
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

/// The box around two.
fn around_both(a: Rect, b: Rect) -> Rect {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// What came of a move of the boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// Less than a cell for now.
    Not,
    Step,
    Blocked,
}
