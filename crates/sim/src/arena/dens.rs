// SPDX-License-Identifier: GPL-3.0-or-later
//! The enemies that live in a room: they come out of their burrows as the player comes
//! in, a pack after the other, never leave the room, and keep its door shut to the last
//! one. Those that are killed stay dead; the others go back if the player falls.
//!
//! In a trio, each has its part: the red one shoves and does not wound, the blue one
//! wounds, the green one stays back and mends the other two. An egg comes in three layers,
//! each to its color: as one breaks, the next one comes out of it.

mod jerboa;

use super::{Arena, Events};
use crate::footprint::Side;
use crate::structure::{Rect, Structure, outward, rects_overlap};
use crate::tuning::{
    BEAST_SPEED, DEN_APART, DEN_CROWD, DEN_PACK, DEN_PACK_EVERY, DEN_SPARES, DEN_WAKES, DEN_WARNS, EGG_COLORS,
    EGG_PACK, EGG_SPEED, ENEMY_SPEED, ERMINE_COAT, ERMINE_PACK, FASTEST_ENEMY, GUARDED_PACK, HUNT_RUNS, JERBOA_SPEED,
    SHIELD_MOVING, SHIELD_RESTING, SHOT_LEVELS, SPRATS_HURRY, SPRATS_PACK, TOAD_PACK, TOAD_WALKS,
};
use crate::tuning::{TRIO_BACK, TRIO_MENDS, TRIO_REACH, TRIO_RESTS, TRIO_SHOVE, VIOLET, VIOLET_ONE, VIOLET_WALKS};
use crate::waves::{self, EnemyKind};
use jerboa::Hops;

/// A hole in the wall of a room, where they come out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burrow {
    /// The middle of its mouth, in map cells, and the way out of it.
    pub at: (f32, f32),
    pub out: Side,
    /// Whether every second pack comes from there, and not the others.
    pub behind: bool,
}

/// Those who come out together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pack {
    /// All of this color.
    Same(f32),
    /// One of each color, each with its part.
    Trio,
    /// Koschei's eggs: three layers each, one in the other.
    Eggs,
    /// So many ahuizotls, each with its hand (see `hands`).
    Hands(usize),
    /// One weasel, of this color.
    Alone(f32),
    /// Sprats, the smallest ships, all of this color: many, quick and frail.
    Sprats(f32),
    /// One behind a shield, of the first color, and two sprats of the other.
    Guarded(f32, f32),
    /// A bell toad and three weasels, all of this color (see `hunt`).
    Toad(f32),
    /// Those of one land, three of this color, each with its own way (see `Doing`).
    Of(EnemyKind, f32),
    /// Two ermines, the first in this coat, the other in the next one (see `hunt`).
    Ermines(f32),
}

impl Pack {
    /// The color of one of them, by its place in the pack.
    fn color_of(self, member: usize) -> f32 {
        match self {
            Pack::Same(color) | Pack::Alone(color) | Pack::Of(_, color) => color,
            Pack::Trio => TRIO[member],
            Pack::Eggs => EGG_COLORS[0],
            Pack::Hands(_) => SHOT_LEVELS[1],
            Pack::Sprats(color) => color,
            Pack::Guarded(shielded, sprats) => [shielded, sprats][member.min(1)],
            Pack::Toad(color) => color,
            Pack::Ermines(color) => (0..member).fold(color, |coat, _| next_coat(coat)),
        }
    }

    /// What one of them is, by its place in the pack, and its layer for an egg.
    fn kind_of(self, member: usize, layer: usize) -> EnemyKind {
        match self {
            Pack::Of(kind, _) => kind,
            Pack::Eggs => EnemyKind::Egg(layer),
            Pack::Hands(_) => EnemyKind::Beast,
            Pack::Sprats(_) => EnemyKind::Ship,
            Pack::Guarded(..) if member > 0 => EnemyKind::Ship,
            Pack::Guarded(..) => EnemyKind::Shielded,
            Pack::Toad(_) if member == RINGS => EnemyKind::Toad,
            Pack::Ermines(_) => EnemyKind::Ermine,
            Pack::Same(_) | Pack::Alone(_) | Pack::Trio | Pack::Toad(_) => EnemyKind::Weasel,
        }
    }

    /// How many they are.
    fn count(self) -> usize {
        match self {
            Pack::Eggs => EGG_PACK,
            Pack::Hands(count) => count,
            Pack::Alone(_) => 1,
            Pack::Sprats(_) => SPRATS_PACK,
            Pack::Guarded(..) => GUARDED_PACK,
            Pack::Toad(_) => TOAD_PACK,
            Pack::Ermines(_) => ERMINE_PACK,
            Pack::Same(_) | Pack::Trio | Pack::Of(..) => DEN_PACK,
        }
    }

    /// How tough one of them is, next to what it would be: only what a plate sends breaks a violet one, and
    /// one has to bring it before the plate.
    fn tough(self) -> f32 {
        match self {
            Pack::Alone(VIOLET) => VIOLET_ONE,
            _ => 1.0,
        }
    }

    /// The color of the last of them to go, as a rule: in a trio, the one that mends.
    fn last_color(self) -> f32 {
        match self {
            Pack::Eggs => EGG_COLORS[LAST_LAYER],
            // They change, and the last one wears any: that of the first as it comes.
            Pack::Ermines(color) => color,
            pack => pack.color_of(MENDS),
        }
    }
}

/// The coat an ermine has after this one.
pub(super) fn next_coat(color: f32) -> f32 {
    let k = SHOT_LEVELS.iter().position(|&l| l == color).expect("a coat is one of the three colors");
    SHOT_LEVELS[(k + 1) % SHOT_LEVELS.len()]
}

/// A trio, in the order they come: who shoves, who wounds, who mends.
const TRIO: [f32; DEN_PACK] = [SHOT_LEVELS[2], SHOT_LEVELS[0], SHOT_LEVELS[1]];
const SHOVES: usize = 0;
const MENDS: usize = 2;
/// The bell toad among its weasels: the last to come out go first, so one is before it, two behind.
const RINGS: usize = 2;
/// The egg itself, in the hare, in the chest.
const LAST_LAYER: usize = EGG_COLORS.len() - 1;

/// Who lives in a room, and what they keep shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Den {
    /// The room, without its walls: they stay in it.
    pub room: Rect,
    pub burrows: Vec<Burrow>,
    /// The packs, in the order they come.
    pub packs: Vec<Pack>,
    /// The lock they keep shut.
    pub lock: usize,
    /// How fast weasels are there, against those of the first levels.
    pub pace: f32,
}

/// How those of a den come out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tempo {
    /// How many are out at once, at most.
    pub crowd: usize,
    /// The ticks before the first pack, and between a pack and the next one; the next one comes
    /// early once so few are left.
    pub wakes: u64,
    pub every: u64,
    pub few: usize,
    /// How long ahead their burrow says so, in ticks.
    pub warns: u64,
    /// How fast and how tough they are, against those of the rooms.
    pub pace: f32,
    pub tough: f32,
}

impl Default for Tempo {
    /// That of the rooms.
    fn default() -> Self {
        Self {
            crowd: DEN_CROWD,
            wakes: DEN_WAKES,
            every: DEN_PACK_EVERY,
            few: 0,
            warns: DEN_WARNS,
            pace: 1.0,
            tough: 1.0,
        }
    }
}

impl Tempo {
    /// How fast one goes that would go at `speed` in a room.
    pub(super) fn speed(self, speed: f32) -> f32 {
        // Never as fast as the ship, but for who already was in the rooms.
        (speed * self.pace).min(FASTEST_ENEMY.max(speed))
    }

    /// One of the rooms, as it is with this tempo.
    fn change(self, enemy: Structure, speed: f32) -> Structure {
        let strength = enemy.strength().expect("an enemy breaks");
        enemy.with_speed(self.speed(speed)).with_strength(strength * self.tough)
    }
}

/// What one that came out is about, if its kind has a way of its own: each in its file, in `dens/`.
#[derive(Clone, Copy, Debug)]
enum Doing {
    Runs,
    Hops(Hops),
}

impl Doing {
    /// What one of this kind does as it comes out.
    fn new(kind: EnemyKind, member: usize, tick: u64) -> Self {
        match kind {
            EnemyKind::Jerboa => Doing::Hops(Hops::new(tick, member)),
            _ => Doing::Runs,
        }
    }
}

/// One that came out: its number in the arena, its pack and its place there, whether it
/// threw itself on the ship, and the tick it goes on at after it shoved it.
#[derive(Clone, Copy, Debug)]
struct Out {
    i: usize,
    pack: usize,
    member: usize,
    /// Its layer, for an egg.
    layer: usize,
    rammed: bool,
    rests_until: u64,
    /// The tick it came out at.
    came: u64,
    does: Doing,
}

/// A den in the arena.
#[derive(Clone, Debug)]
pub(super) struct Lived {
    pub(super) den: Den,
    pub(super) tempo: Tempo,
    /// The burrow the next pack comes out of, if it is to be one alone (see `hunt`).
    pub(super) mouth: Option<usize>,
    /// For each pack, who is still in the burrows: their places in it.
    inside: Vec<Vec<usize>>,
    /// Those that came out.
    out: Vec<Out>,
    /// The tick the next ones come out at: none while nobody is there.
    pub(super) next_at: Option<u64>,
}

impl Lived {
    pub(super) fn new(den: Den) -> Self {
        Self {
            inside: den.packs.iter().map(|p| (0..p.count()).collect()).collect(),
            den,
            tempo: Tempo::default(),
            mouth: None,
            out: Vec::new(),
            next_at: None,
        }
    }

    /// More packs, after those that are left, come with this tempo.
    pub(super) fn deal(&mut self, packs: &[Pack], tempo: Tempo) {
        if self.next_pack().is_none() {
            // The first of them glows as long ahead as any, whoever is left.
            (self.mouth, self.next_at) = (None, None);
        }
        self.inside.extend(packs.iter().map(|p| (0..p.count()).collect::<Vec<_>>()));
        self.den.packs.extend(packs);
        self.tempo = tempo;
    }

    /// Forgets the packs that came: they are all dead.
    pub(super) fn bury(&mut self) {
        self.inside.clear();
        self.den.packs.clear();
        self.out.clear();
        (self.mouth, self.next_at) = (None, None);
    }

    /// What structure `i` is, or was as it broke, if it came from there, and whether it rammed
    /// the ship.
    pub(super) fn who_is(&self, i: usize) -> Option<(EnemyKind, bool)> {
        let one = self.out.iter().find(|o| o.i == i)?;
        Some((self.den.packs[one.pack].kind_of(one.member, one.layer), one.rammed))
    }

    /// The ermines that came out: their number, and how long they have worn coats by that tick. Those of
    /// a pack are apart on that clock, so that they never change together: one would hide the sign of
    /// the other.
    pub(super) fn ermines(&self, tick: u64) -> impl Iterator<Item = (usize, u64)> + '_ {
        const APART: u64 = ERMINE_COAT / ERMINE_PACK as u64;
        let is_one = |o: &&Out| self.den.packs[o.pack].kind_of(o.member, o.layer) == EnemyKind::Ermine;
        self.out.iter().filter(is_one).map(move |o| (o.i, tick - o.came + o.member as u64 * APART))
    }

    /// Those that came with structure `i`.
    pub(super) fn company_of(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let pack = self.out.iter().find(|o| o.i == i).map(|o| o.pack);
        self.out.iter().filter(move |o| Some(o.pack) == pack && o.i != i).map(|o| o.i)
    }

    /// The pack that comes out next, if there is one.
    pub(super) fn next_pack(&self) -> Option<usize> {
        self.inside.iter().position(|left| !left.is_empty())
    }
}

impl Arena {
    /// The burrows of the map, and the color of those about to come out of each, if any.
    pub fn burrows(&self) -> impl Iterator<Item = (Burrow, Option<f32>)> + '_ {
        self.dens.iter().flat_map(move |d| {
            // In a field, only the one that was chosen.
            let is_chosen = d.mouth.is_some() || !self.is_a_field();
            let soon = is_chosen && d.next_at.is_some_and(|at| at < self.tick + d.tempo.warns);
            let pack = d.next_pack().filter(|_| soon);
            d.den.burrows.iter().map(move |&b| {
                let opens = |&p: &usize| self.opens_for(d, p).any(|o| o == b);
                (b, pack.filter(opens).map(|p| d.den.packs[p].color_of(d.inside[p][0])))
            })
        })
    }

    /// The burrows a pack comes out of: not one the player stands by, if there is
    /// another.
    fn opens_for<'a>(&'a self, d: &'a Lived, pack: usize) -> impl Iterator<Item = Burrow> + 'a {
        let alone = d.mouth.and_then(|m| d.den.burrows.get(m)).copied();
        let behind = pack % 2 == 1 && d.den.burrows.iter().any(|b| b.behind);
        let far = move |b: &Burrow| (b.at.0 - self.player.x).hypot(b.at.1 - self.player.y) > DEN_APART;
        let of_the_pack = move |b: &&Burrow| b.behind == behind;
        let some_far = d.den.burrows.iter().filter(of_the_pack).any(far);
        let all = d.den.burrows.iter().filter(of_the_pack).copied().filter(move |b| !some_far || far(b));
        alone.into_iter().chain(all.filter(move |_| alone.is_none()))
    }

    /// The color of each pack of a den, that of the last one to go, and whether all of it
    /// is dead.
    pub(super) fn packs_of<'a>(&'a self, d: &'a Lived) -> impl Iterator<Item = (f32, bool)> + 'a {
        let dead = |k: usize| d.inside[k].is_empty() && self.out_of(d, k) == 0;
        d.den.packs.iter().enumerate().map(move |(k, pack)| (pack.last_color(), dead(k)))
    }

    /// How many of a pack are out, and alive.
    fn out_of(&self, d: &Lived, pack: usize) -> usize {
        let lives = |o: &&Out| !self.structures[o.i].is_broken() || self.has_a_layer_left(d, o);
        d.out.iter().filter(|o| o.pack == pack).filter(lives).count()
    }

    /// Whether an egg just lost a layer, the next one still to come out.
    fn has_a_layer_left(&self, d: &Lived, o: &Out) -> bool {
        let is_open = self.structures[o.i].is_broken() && !o.rammed;
        is_open && d.den.packs[o.pack] == Pack::Eggs && o.layer < LAST_LAYER
    }

    /// Out of each layer that broke, the next one, as soon as it has room. It comes out where it was, even
    /// with the corner of a neighbor in its box: such a one still gets away (see `try_seek_step`).
    fn hatch_the_eggs(&mut self, k: usize) {
        for n in 0..self.dens[k].out.len() {
            let (d, o) = (&self.dens[k], self.dens[k].out[n]);
            if !self.has_a_layer_left(d, &o) {
                continue;
            }
            let (kind, (x, y)) = (EnemyKind::Egg(o.layer + 1), self.structures[o.i].center());
            let (w, h) = waves::shape(kind).size();
            let at = ((x - w as f32 / 2.0) as usize, (y - h as f32 / 2.0) as usize);
            let next = d
                .tempo
                .change(waves::enemy(kind, at, EGG_COLORS[o.layer + 1], 1, 0), EGG_SPEED[o.layer + 1])
                .of_a_room();
            if self.has_room(&next) {
                self.add_structure(next);
                self.dens[k].out[n] = Out { i: self.structures.len() - 1, layer: o.layer + 1, ..o };
            }
        }
    }

    /// Whether the player is in this room.
    pub(super) fn is_in(&self, room: Rect) -> bool {
        let (x, y) = (self.player.x, self.player.y);
        (room.0 as f32..room.2 as f32).contains(&x) && (room.1 as f32..room.3 as f32).contains(&y)
    }

    /// Whether some of those who live in this room are still alive.
    #[cfg(test)]
    pub(crate) fn has_company(&self, room: Rect) -> bool {
        let mut here = self.dens.iter().filter(|d| d.den.room == room);
        here.any(|d| self.packs_of(d).any(|(_, dead)| !dead))
    }

    /// Whether the player, going there, would leave a room where some are still alive.
    pub(super) fn leaves_a_den(&self, (x, y): (f32, f32)) -> bool {
        let is_out = |r: Rect| x < r.0 as f32 || y < r.1 as f32 || x >= r.2 as f32 || y >= r.3 as f32;
        let mut left = self.dens.iter().filter(|d| self.is_in(d.den.room) && is_out(d.den.room));
        left.any(|d| self.packs_of(d).any(|(_, dead)| !dead))
    }

    /// Whether structure `i` lives in a room where the player is not: it waits there.
    pub(super) fn waits_for_the_player(&self, i: usize) -> bool {
        self.dens.iter().any(|d| d.out.iter().any(|o| o.i == i) && !self.is_in(d.den.room))
    }

    /// Sends out those whose time has come, and opens the door once all of them are
    /// dead.
    pub(super) fn run_dens(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.dens.len() {
            self.hatch_the_eggs(k);
            let d = &self.dens[k];
            if self.packs_of(d).all(|(_, dead)| dead) {
                let (room, lock) = (d.den.room, d.den.lock);
                self.blow_the_heaps_away(room);
                self.open_doors(lock, events);
                continue;
            }
            if !self.is_in(d.den.room) {
                self.dens[k].next_at = None;
                continue;
            }
            self.run_those_out(k, tick);
            self.tidy_the_sand(k);
            let d = &self.dens[k];
            let Some(pack) = d.next_pack() else { continue };
            let out: usize = (0..d.inside.len()).map(|p| self.out_of(d, p)).sum();
            // The next ones as soon as nobody is left to fight.
            let Tempo { crowd, wakes, every, few, .. } = d.tempo;
            let latest = if out <= few { tick + wakes } else { u64::MAX };
            let next_at = self.dens[k].next_at.map_or(tick + wakes, |at| at.min(latest));
            self.dens[k].next_at = Some(next_at);
            self.choose_a_mouth(k, tick);
            if tick >= next_at && out + self.dens[k].inside[pack].len() <= crowd {
                self.send_out(k, pack);
                if self.dens[k].inside[pack].is_empty() {
                    self.dens[k].next_at = Some(tick + every);
                    self.dens[k].mouth = None;
                }
            }
        }
    }

    /// Those that have a way of their own go on with it.
    fn run_those_out(&mut self, k: usize, tick: u64) {
        for n in 0..self.dens[k].out.len() {
            let Out { i, does, .. } = self.dens[k].out[n];
            if self.structures[i].is_broken() {
                continue;
            }
            self.dens[k].out[n].does = match does {
                Doing::Runs => continue,
                Doing::Hops(hops) => Doing::Hops(self.run_a_jerboa(i, hops, tick)),
            };
        }
    }

    /// What structure `i` is about.
    fn does(&self, i: usize) -> Doing {
        let one = self.dens.iter().flat_map(|d| &d.out).find(|o| o.i == i);
        one.map_or(Doing::Runs, |o| o.does)
    }

    /// The step aside structure `i` takes, if its way is not straight, when it would take this one.
    pub(super) fn steps_aside(&self, i: usize, step: (i64, i64)) -> Option<(i64, i64)> {
        match self.does(i) {
            Doing::Hops(hops) => self.hops_aside(i, hops, step),
            Doing::Runs => None,
        }
    }

    /// Sends out as many of a pack as find room before the burrows.
    fn send_out(&mut self, k: usize, pack: usize) {
        let burrows: Vec<Burrow> = self.opens_for(&self.dens[k], pack).collect();
        let Lived { den, tempo, .. } = &self.dens[k];
        let (all, mut tempo, pace) = (den.packs[pack], *tempo, den.pace);
        if self.camps() {
            tempo.pace *= HUNT_RUNS;
        }
        for b in 0..burrows.len() * all.count().max(DEN_PACK) {
            let Some(&member) = self.dens[k].inside[pack].first() else { return };
            let kind = all.kind_of(member, 0);
            let (w, h) = waves::shape(kind).size();
            let ((x, y), (dx, dy)) = (burrows[b % burrows.len()].at, outward(burrows[b % burrows.len()].out));
            // Just out of the mouth; the next ones farther.
            let far = 2.0 + (b / burrows.len()) as f32 * (w.max(h) + 2) as f32;
            let corner = |v: f32, d: f32, size: usize| v + d * (far + size as f32 / 2.0) - size as f32 / 2.0;
            let at = (corner(x, dx, w).max(0.0) as usize, corner(y, dy, h).max(0.0) as usize);
            // Shields out of step.
            let phase = (self.tick % (SHIELD_MOVING + SHIELD_RESTING) as u64) as u32;
            let speed = match kind {
                EnemyKind::Egg(layer) => EGG_SPEED[layer],
                EnemyKind::Beast => BEAST_SPEED,
                // Quicker than any weasel already.
                EnemyKind::Ship => ENEMY_SPEED * SPRATS_HURRY,
                _ if matches!(all, Pack::Toad(_)) => ENEMY_SPEED * TOAD_WALKS,
                _ if all == Pack::Alone(VIOLET) => ENEMY_SPEED * VIOLET_WALKS,
                // As fast as enemies go already.
                EnemyKind::Jerboa => JERBOA_SPEED,
                _ => ENEMY_SPEED * pace,
            };
            // The beast of a hand does not hurry with the waves: caught, one must have the time to answer.
            let tempo = if kind == EnemyKind::Beast { Tempo { pace: 1.0, ..tempo } } else { tempo };
            let tempo = Tempo { tough: tempo.tough * all.tough(), ..tempo };
            let enemy = tempo.change(waves::enemy(kind, at, all.color_of(member), 1, phase), speed).of_a_room();
            let hooks = |o: &Structure| o.is_enemy() && !o.is_broken() && rects_overlap(o.bounds(), enemy.bounds());
            if self.has_room(&enemy) && !self.structures.iter().any(hooks) {
                self.add_structure(enemy);
                let i = self.structures.len() - 1;
                self.dens[k].out.push(Out {
                    i,
                    pack,
                    member,
                    layer: 0,
                    rammed: false,
                    rests_until: 0,
                    came: self.tick,
                    does: Doing::new(kind, member, self.tick),
                });
                self.dens[k].inside[pack].remove(0);
                if kind == EnemyKind::Beast {
                    self.grow_a_tail(i);
                }
            }
        }
    }

    /// Whether structure `i` lives in a room and just now cannot hurt the ship, that one
    /// of them has just rammed: it waits by it.
    pub(super) fn spares_the_ship(&self, i: usize) -> bool {
        let one = self.dens.iter().flat_map(|d| &d.out).find(|o| o.i == i);
        one.is_some_and(|o| self.tick < self.safe_until.max(o.rests_until))
    }

    /// The part of structure `i` in its trio, if it is of one.
    fn part_in_a_trio(&self, i: usize) -> Option<usize> {
        let of = |d: &Lived| d.out.iter().find(|o| o.i == i).filter(|o| d.den.packs[o.pack] == Pack::Trio).copied();
        self.dens.iter().find_map(of).map(|o| o.member)
    }

    /// Whether structure `i` has come near enough: who mends the others stays back, while
    /// there are some.
    pub(super) fn stays_back(&self, i: usize) -> bool {
        let is_still = matches!(self.does(i), Doing::Hops(hops) if hops.is_still());
        if is_still || self.stands_off(i) || self.changes_its_coat(i) {
            return true;
        }
        let (x, y) = self.structures[i].center();
        let far = (x - self.player.x).hypot(y - self.player.y);
        // In a hush of a field nothing green ever gets to it: it comes out of there. And in a corner, it would
        // keep the others off who hides there.
        if self.is_a_field() && self.is_hushed((x, y)) || self.hides() {
            return false;
        }
        let mends = far < TRIO_BACK && self.part_in_a_trio(i) == Some(MENDS) && self.has_someone_to_mend(i);
        // It makes way in a narrow place, but never comes very near.
        mends && (far < 0.6 * TRIO_BACK || !self.is_in_the_way(i))
    }

    /// Whether someone right behind structure `i` cannot get past it toward the ship.
    fn is_in_the_way(&self, i: usize) -> bool {
        let far = |(x, y): (f32, f32)| (x - self.player.x).hypot(y - self.player.y);
        let ((x0, y0, x1, y1), at) = (self.structures[i].bounds(), far(self.structures[i].center()));
        let around = (x0.saturating_sub(2), y0.saturating_sub(2), x1 + 2, y1 + 2);
        let mut others = self.structures.iter().enumerate().filter(|&(j, o)| j != i && o.is_enemy() && !o.is_broken());
        others.any(|(j, o)| {
            let waits = o.detour().is_none() || self.spares_the_ship(j);
            !waits && rects_overlap(o.bounds(), around) && far(o.center()) > at
        })
    }

    /// Whether another of the pack of structure `i` is alive, or still to come out.
    fn has_someone_to_mend(&self, i: usize) -> bool {
        self.dens.iter().any(|d| {
            let pack = d.out.iter().find(|o| o.i == i).map(|o| o.pack);
            pack.is_some_and(|p| self.out_of(d, p) > 1 || !d.inside[p].is_empty())
        })
    }

    /// Structure `i` reached the ship: true if it only shoves it, and does so now. In a field, not one
    /// that hides: against a wall, that would keep all the others off it.
    pub(super) fn shoves(&mut self, i: usize) -> bool {
        if self.part_in_a_trio(i) != Some(SHOVES) || self.hides() {
            return false;
        }
        let (x, y) = self.structures[i].center();
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(0.01);
        self.player.velocity = (TRIO_SHOVE * dx / far, TRIO_SHOVE * dy / far);
        let rests_until = self.tick + TRIO_RESTS;
        if let Some(one) = self.dens.iter_mut().flat_map(|d| &mut d.out).find(|o| o.i == i) {
            one.rests_until = rests_until;
        }
        true
    }

    /// Who mends whom now, by number: only those that are hurt, and near enough.
    pub fn mended(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let trios = |d: &'_ Lived, o: &Out| d.den.packs[o.pack] == Pack::Trio && !self.structures[o.i].is_broken();
        self.dens.iter().flat_map(move |d| {
            let healers = d.out.iter().filter(move |o| o.member == MENDS && trios(d, o));
            healers.flat_map(move |h| {
                let (x, y) = self.structures[h.i].center();
                let near =
                    move |s: &crate::structure::Structure| (s.center().0 - x).hypot(s.center().1 - y) < TRIO_REACH;
                let hurt = d.out.iter().filter(move |o| o.pack == h.pack && o.i != h.i && trios(d, o));
                let hurt =
                    hurt.map(|o| o.i).filter(move |&i| self.structures[i].damage() > 0.0 && near(&self.structures[i]));
                hurt.map(move |i| (h.i, i))
            })
        })
    }

    /// Those who mend do.
    pub(super) fn run_trios(&mut self) {
        let mended: Vec<usize> = self.mended().map(|(_, i)| i).collect();
        mended.into_iter().for_each(|i| self.structures[i].mend(TRIO_MENDS));
    }

    /// Structure `i` rammed the ship. If it lives in a room, the others wait a little;
    /// and it did not die by the player: it counts as alive if the player falls.
    pub(super) fn rammed(&mut self, i: usize) {
        if let Some(one) = self.dens.iter_mut().flat_map(|d| &mut d.out).find(|o| o.i == i) {
            one.rammed = true;
            self.safe_until = self.safe_until.max(self.tick + DEN_SPARES);
        }
    }

    /// Structure `i` went through the ice: all of it, whatever an egg still held.
    pub(super) fn sinks(&mut self, i: usize) {
        if let Some(one) = self.dens.iter_mut().flat_map(|d| &mut d.out).find(|o| o.i == i) {
            one.layer = LAST_LAYER;
        }
    }

    /// Those the player did not kill go back in: the player fell, or came back.
    pub(super) fn go_back_to_the_dens(&mut self) {
        self.draw_the_hands_in();
        for k in 0..self.dens.len() {
            self.blow_the_heaps_away(self.dens[k].den.room);
            self.dens[k].next_at = None;
            // Once all are dead, the door is open: nobody is left.
            let over = self.packs_of(&self.dens[k]).all(|(_, dead)| dead);
            for one in std::mem::take(&mut self.dens[k].out) {
                let (Out { i, pack, member, rammed, .. }, stands) = (one, !self.structures[one.i].is_broken());
                let lives = stands || self.has_a_layer_left(&self.dens[k], &one);
                if stands {
                    self.clear_cells(i);
                    self.structures[i].fall();
                }
                if !over && (lives || rammed) {
                    self.dens[k].inside[pack].push(member);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;

    /// A trio that comes out of the right wall of a bare room.
    fn arena() -> Arena {
        let mut map = Map::one_screen((60.0, 150.0), Vec::new());
        let burrow = Burrow { at: (300.0, 150.0), out: Side::Left, behind: false };
        map.dens =
            vec![Den { room: (10, 10, 320, 290), burrows: vec![burrow], packs: vec![Pack::Trio], lock: 0, pace: 1.0 }];
        Arena::from_map(&map)
    }

    /// Where each of the three is: who shoves, who wounds, who mends.
    fn trio(a: &Arena) -> [Option<usize>; 3] {
        TRIO.map(|color| (0..a.structures().len()).find(|&i| a.structures()[i].color() == Some(color)))
    }

    #[test]
    fn the_red_one_shoves_the_blue_one_wounds_the_green_one_stays_back() {
        let mut a = arena();
        let hull = a.player().hull();
        let (mut shoved, mut hit, mut nearest) = (None, None, f32::MAX);
        for t in 0..180 * 14 {
            let hurt = a.step(Input::default()).hit;
            let v = a.player().velocity();
            if v.0.hypot(v.1) > 2.0 && !hurt {
                shoved.get_or_insert(t);
            }
            if hurt {
                hit.get_or_insert(t);
            }
            if let Some(green) = trio(&a)[MENDS] {
                let (x, y) = a.structures()[green].center();
                nearest = nearest.min((x - a.player().x).hypot(y - a.player().y));
            }
        }
        assert!(shoved.is_some() && hit.is_some(), "{shoved:?} {hit:?}");
        assert_eq!(a.player().hull(), hull - 1, "one of them wounds");
        let [red, blue, green] = trio(&a).map(|i| a.structures()[i.expect("it came out")].is_broken());
        assert!(!red && blue && !green);
        // Shoved toward it, the ship may come a little nearer.
        assert!(nearest > 0.5 * TRIO_BACK, "{nearest}");
    }

    #[test]
    fn the_green_one_mends_the_others_until_it_is_dead() {
        let mut a = arena();
        a.add_hull(20);
        (0..400).for_each(|_| drop(a.step(Input::default())));
        let [red, _, green] = trio(&a).map(|i| i.expect("it came out"));
        a.wound_structure(red, 0.5);
        assert!(a.mended().any(|m| m == (green, red)));
        (0..180).for_each(|_| drop(a.step(Input::default())));
        let mended = a.structures()[red].damage();
        assert!((0.15..0.35).contains(&mended), "{mended}");
        a.break_part(green);
        a.wound_structure(red, 0.5);
        let hurt = a.structures()[red].damage();
        (0..180).for_each(|_| drop(a.step(Input::default())));
        assert!(a.structures()[red].damage() >= hurt && a.mended().next().is_none());
    }

    #[test]
    fn an_egg_is_a_hare_in_a_chest_and_an_egg_in_the_hare() {
        let mut a = arena();
        a.dens = vec![Lived::new(Den { packs: vec![Pack::Eggs], ..a.dens[0].den.clone() })];
        a.add_hull(20);
        let alive = |a: &Arena| -> Vec<(usize, f32)> {
            let all = a.structures().iter().enumerate().filter(|(_, s)| s.is_enemy() && !s.is_broken());
            all.map(|(i, s)| (i, s.color().unwrap())).collect()
        };
        (0..300).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(alive(&a).len(), EGG_PACK);
        for color in EGG_COLORS {
            let now = alive(&a);
            assert!(now.iter().all(|e| e.1 == color) && now.len() == EGG_PACK, "{now:?}");
            assert!(a.packs_of(&a.dens[0]).all(|(_, dead)| !dead));
            for (i, _) in now {
                a.break_part(i);
                // Not even for a tick is the pack dead before the last layer.
                let dead = a.packs_of(&a.dens[0]).all(|(_, dead)| dead);
                assert_eq!(dead, color == EGG_COLORS[LAST_LAYER] && alive(&a).is_empty());
            }
            a.step(Input::default());
        }
        assert!(alive(&a).is_empty());
        // Whoever falls finds what was not killed whole again.
        a.dens = vec![Lived::new(a.dens[0].den.clone())];
        (0..300).for_each(|_| drop(a.step(Input::default())));
        let first = alive(&a)[0].0;
        a.break_part(first);
        a.put_player((60.0, 150.0));
        (0..300).for_each(|_| drop(a.step(Input::default())));
        assert!(alive(&a).len() == EGG_PACK && alive(&a).iter().all(|e| e.1 == EGG_COLORS[0]));
    }

    #[test]
    fn no_blow_ends_the_fight() {
        let mut a = arena();
        for alive in [true, false] {
            a.move_player_to((60.0, 40.0));
            a.throw_player((0.0, -3.0));
            (0..60).for_each(|_| drop(a.step(Input::default())));
            assert_eq!(a.player().y >= 10.0, alive, "thrown to {}", a.player().y);
            // Flying out is one's own choice.
            a.move_player_to((60.0, 30.0));
            (0..60).for_each(|_| drop(a.step(Input { move_dir: (0.0, -1.0), ..Input::default() })));
            assert!(a.player().y < 10.0);
            a.dens.iter_mut().for_each(|d| d.inside.iter_mut().for_each(Vec::clear));
            (0..a.structures().len()).for_each(|i| a.structures[i].fall());
        }
    }

    #[test]
    fn a_trio_that_goes_back_comes_out_as_it_was() {
        let mut a = arena();
        (0..400).for_each(|_| drop(a.step(Input::default())));
        let blue = trio(&a)[1].unwrap();
        a.break_part(blue);
        a.put_player((60.0, 150.0));
        (0..400).for_each(|_| drop(a.step(Input::default())));
        let alive: Vec<f32> =
            a.structures().iter().filter(|s| s.is_enemy() && !s.is_broken()).filter_map(|s| s.color()).collect();
        assert_eq!(alive.len(), 2);
        assert!(!alive.contains(&TRIO[1]), "the dead stay dead");
    }
}
