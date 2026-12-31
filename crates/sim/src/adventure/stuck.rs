// SPDX-License-Identifier: GPL-3.0-or-later
//! Whoever has done nothing new for long in a room that asks for something is shown what to
//! use next: it glimmers. Not what to do with it.

use super::Adventure;
use crate::arena::{EmberHeat, Flight, LeavesKind, LeavesLook, Moth};
use crate::map::Keeper;
use crate::path_gen::{BLOCK, FOR_A_DETOUR, LOCKS, RoomKind, TriggerPlace, WAY_OUT};
use crate::structure::middle;
use crate::tuning::{STUCK_AFTER, VIOLET};
use std::collections::HashSet;

/// A block of the map.
type Block = (i32, i32);

/// How long nothing new has been done.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Stuck {
    /// The last room the player was in: a passage is not one.
    room: Option<usize>,
    /// The most that was done there, of all one can do: what falls back is nothing new.
    done: usize,
    ticks: u64,
    /// What is shown, looked for again from time to time.
    glimmers: Vec<(f32, f32)>,
}

/// So many ticks between two times it looks for what to show.
const LOOKS_EVERY: u64 = 30;

impl Adventure {
    /// What glimmers for who is stuck (map cells): nothing most of the time.
    pub fn glimmers(&self) -> &[(f32, f32)] {
        &self.stuck.glimmers
    }

    /// Counts how long the player has been in a room without anything new.
    pub(super) fn count_how_long_one_is_stuck(&mut self) {
        let room = (0..self.path.rooms.len()).find(|&k| self.is_in_room(k)).or(self.stuck.room);
        let gone = |k: usize| self.moths_of(k).filter(|m| m.1 == Flight::Gone).count() + self.all_rings_gone(k);
        let done = room.map_or(0, |k| self.all_of(k).filter(|(_, done)| *done).count() + gone(k));
        if room != self.stuck.room || done > self.stuck.done {
            self.stuck = Stuck { room, done, ..Stuck::default() };
            return;
        }
        self.stuck.ticks += 1;
        let long = self.stuck.ticks.checked_sub(STUCK_AFTER);
        if let Some(room) = room.filter(|_| long.is_some_and(|t| t.is_multiple_of(LOOKS_EVERY))) {
            self.stuck.glimmers = self.next_to_use(room);
        }
    }

    /// All that keeps something shut in a room, those who live there with it, and whether each
    /// is done with.
    fn all_of(&self, room: usize) -> impl Iterator<Item = (Keeper, bool)> + '_ {
        (0..LOCKS).flat_map(move |lock| self.arena.keepers_of(LOCKS * room + lock))
    }

    /// All that keeps the way out of a room shut, and the doors before it, and whether each is
    /// done with: that of the way out last. Not what a detour asks for.
    fn asked(&self, room: usize) -> impl Iterator<Item = (Keeper, bool)> + '_ {
        (2..FOR_A_DETOUR).chain([WAY_OUT]).flat_map(move |lock| self.arena.keepers_of(LOCKS * room + lock))
    }

    fn moths_of(&self, room: usize) -> impl Iterator<Item = (&Moth, Flight)> + '_ {
        let bounds = self.path.rooms[room].bounds;
        self.arena.moths().filter(move |(m, ..)| m.room == bounds).map(|(m, _, does)| (m, does))
    }

    /// How many rings of that lock in rings are gone, by number: none of another trigger.
    fn rings_gone(&self, i: usize) -> usize {
        let count = self.path.map.rings.iter().find(|r| r.body == i).map_or(0, |r| r.colors.len());
        let left = self.arena.rings().find(|r| r.0 == i).map_or(0, |r| r.1.len() + 1);
        count - left.min(count)
    }

    fn all_rings_gone(&self, room: usize) -> usize {
        let here = self.path.map.rings.iter().filter(|r| r.room == self.path.rooms[room].bounds);
        here.map(|r| self.rings_gone(r.body)).sum()
    }

    fn next_to_use(&self, room: usize) -> Vec<(f32, f32)> {
        // Those who live there come first, and are not hard to find.
        if self.all_of(room).any(|(keeper, done)| matches!(keeper, Keeper::Den(_)) && !done) {
            return Vec::new();
        }
        let shut = self.arena.keepers_of(LOCKS * room + WAY_OUT).any(|(_, done)| !done);
        let mut shown = if shut { self.next_to_open_it(room) } else { Vec::new() };
        // A moth in the way: the lamp that draws it.
        let is_lit = |l: &usize| self.arena.structures()[*l].is_on();
        let sits = self.moths_of(room).filter(|(m, does)| *does != Flight::Gone && !m.lamps.iter().any(is_lit));
        shown.extend(sits.filter_map(|(m, _)| Some(self.arena.structures()[*m.lamps.first()?].center())));
        // The lantern, as long as it hangs on its hook.
        let hangs = self.arena.hand_lamps().filter(|l| !l.in_hand && l.at == l.hook && self.is_of(room, l.at));
        shown.extend(hangs.map(|l| l.at).filter(|_| shut));
        // Water: in the way, or of use to what shuts the way out.
        let bounds = self.path.rooms[room].bounds;
        let cut_off = self.is_cut_off(room);
        if shut || cut_off {
            shown.extend(self.arena.water_to_freeze(bounds, cut_off));
            // Sand too: the nearest to the way, or to what it may hide.
            let ship = (self.arena.player().x, self.arena.player().y);
            let near = shown.first().copied().filter(|_| !cut_off).unwrap_or(ship);
            shown.extend(self.arena.sand_to_melt(bounds, near));
        }
        shown
    }

    fn next_to_open_it(&self, room: usize) -> Vec<(f32, f32)> {
        // First of all what is within reach: not behind a door that shut again, nor a hammer
        // that is up.
        let within = self.within_reach(room);
        // Of a lock in rings, the shot for the one that shows.
        let shots = |i: usize| self.path.locks.iter().flat_map(|l| &l.triggers).filter(move |t| t.trigger == i);
        let place = |i: usize| shots(i).nth(self.rings_gone(i));
        let can = |keeper: &Keeper| match *keeper {
            Keeper::Trigger(i) => {
                !self.arena.structures()[i].is_broken() && place(i).is_none_or(|t| within.contains(&block(t.from)))
            }
            _ => true,
        };
        let left = || self.asked(room).filter(|(_, done)| !done).map(|(keeper, _)| keeper);
        let Some(next) = left().find(can).or_else(|| left().next()) else { return Vec::new() };
        let Keeper::Trigger(i) = next else { return self.arena.place_of(next).into_iter().collect() };
        if let Some(t) = place(i) {
            let mut shown = self.what_sets_off(room, t);
            // A door that an iron holds down for good may have been of use shut: as a mirror.
            let quenched = self.arena.embers().filter(|e| matches!(e.heat, EmberHeat::Quenched { .. }));
            let quenched = quenched.map(|e| self.arena.structures()[e.body].center());
            shown.extend(quenched.filter(|&at| self.is_of(room, at)));
            return shown;
        }
        // No hand sets it off: it waits for what a vat spills, a conch throws, or for lightning.
        let bodies = self.arena.vats().iter().map(|v| v.body).chain(self.arena.conches().map(|c| c.0.body));
        let bodies = bodies.chain(self.arena.rods().map(|r| r.0));
        let bodies = bodies.map(|b| self.arena.structures()[b].center()).filter(|&at| self.is_of(room, at));
        let at = self.arena.structures()[i].center();
        vec![nearest(bodies, at).unwrap_or(at)]
    }

    /// Where to fire; before that, the well its color comes from; and the lantern that
    /// changes it on its way.
    fn what_sets_off(&self, room: usize, t: &TriggerPlace) -> Vec<(f32, f32)> {
        if t.color == VIOLET && self.arena.charge().is_none() {
            let wells = self.arena.wells().map(|(w, _)| w.at).filter(|&w| self.is_of(room, w));
            return nearest(wells, t.at).into_iter().collect();
        }
        let wants = self.arena.structures()[t.trigger].as_trigger().map(|t| t.color);
        let lit = self.arena.lanterns().filter(|(l, lit)| *lit && self.is_of(room, l.at)).map(|(l, _)| l.at);
        let lit = nearest(lit, t.at).filter(|_| wants != Some(t.color));
        // In the wood, where to stand: past what comes as one fires.
        let wood = self.arena.forgotten().any(|f| self.is_of(room, self.arena.structures()[f.body].center()));
        // In the garden, the leaves that give what is fired from there its color: those that can learn first.
        let leaves = self.arena.trees().filter(|l| self.is_of(room, middle(l.at)));
        let (loose, clipped): (Vec<_>, Vec<_>) = leaves.partition(|l| l.kind != LeavesKind::Clipped);
        let of = |all: Vec<LeavesLook>| nearest(all.into_iter().map(|l| middle(l.at)), t.at);
        let leaves = of(loose).or_else(|| of(clipped));
        // And the patch of the Silence before it, that one has to speak to first.
        let hush = nearest(self.arena.hushes().map(|h| middle(h.at)).filter(|&at| self.is_of(room, at)), t.at);
        let first = std::iter::once(t.at).chain(lit).chain(leaves).chain(hush);
        first.chain(wood.then_some(t.from)).collect()
    }

    /// Whether the ship cannot get to the way out of a room as things are: water, or a door inside.
    fn is_cut_off(&self, room: usize) -> bool {
        if self.path.rooms[room].kind == RoomKind::End {
            return false;
        }
        let Some(passage) = self.path.passages.iter().find(|p| p.from == room) else { return false };
        let ((x0, y0), (x1, y1)) = {
            let (left, top, right, bottom) = passage.gate;
            (block((left as f32, top as f32)), block((right as f32, bottom as f32)))
        };
        // A door stands in it: right before it will do.
        let near = |&(x, y): &Block| x >= x0 - 2 && x <= x1 + 1 && y >= y0 - 2 && y <= y1 + 1;
        !self.within_reach(room).iter().any(near)
    }

    /// The blocks of a room the player can fly to as its doors are now.
    fn within_reach(&self, room: usize) -> HashSet<Block> {
        let (left, top, right, bottom) = self.path.rooms[room].bounds;
        let (first, last) = (block((left as f32, top as f32)), block((right as f32, bottom as f32)));
        let start = block((self.arena.player().x, self.arena.player().y));
        let (mut seen, mut next) = (HashSet::from([start]), vec![start]);
        while let Some((x, y)) = next.pop() {
            for (x, y) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let inside = x >= first.0 && y >= first.1 && x < last.0 && y < last.1;
                let middle = [x, y].map(|v| (v as f32 + 0.5) * BLOCK as f32);
                if inside && !seen.contains(&(x, y)) && self.arena.fits(middle[0], middle[1]) {
                    seen.insert((x, y));
                    next.push((x, y));
                }
            }
        }
        seen
    }

    fn is_of(&self, room: usize, (x, y): (f32, f32)) -> bool {
        let (left, top, right, bottom) = self.path.rooms[room].bounds;
        (left as f32..right as f32).contains(&x) && (top as f32..bottom as f32).contains(&y)
    }
}

fn block((x, y): (f32, f32)) -> Block {
    ((x / BLOCK as f32) as i32, (y / BLOCK as f32) as i32)
}

fn nearest(all: impl Iterator<Item = (f32, f32)>, to: (f32, f32)) -> Option<(f32, f32)> {
    let far = |p: (f32, f32)| (p.0 - to.0).hypot(p.1 - to.1);
    all.min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::LEVELS;
    use crate::arena::Input;

    fn wait(a: &mut Adventure, ticks: u64) {
        (0..ticks).for_each(|_| drop(a.step(Input::default())));
    }

    #[test]
    fn what_to_use_glimmers_after_a_while_until_something_is_done() {
        let mut a = Adventure::new(1, 1);
        a.arena.still_the_waves();
        a.go_to_room(1);
        wait(&mut a, STUCK_AFTER - 10);
        assert!(a.glimmers().is_empty());
        wait(&mut a, 20);
        let triggers = a.path.locks.iter().find(|l| a.path.passages[l.passage].from == 1).unwrap().triggers.clone();
        assert!(triggers.len() > 1);
        assert_eq!(a.glimmers(), [triggers[0].at]);
        a.arena.light(triggers[0].trigger);
        wait(&mut a, 2);
        assert!(a.glimmers().is_empty(), "something was done");
        wait(&mut a, STUCK_AFTER);
        assert_eq!(a.glimmers(), [triggers[1].at]);
        // Elsewhere, it starts again.
        a.go_to_room(0);
        wait(&mut a, 2);
        assert!(a.glimmers().is_empty());
    }

    /// What falls back is nothing new, nor is a step out of the room.
    #[test]
    fn a_gauge_filled_again_and_again_does_not_hide_the_help() {
        let level = 6;
        let mut a = Adventure::new(1, level);
        a.arena.still_the_waves();
        let is_gauge = |a: &Adventure, i: usize| a.arena.structures()[i].is_gauge();
        let two = |l: &&crate::path_gen::Lock| l.triggers.iter().filter(|t| is_gauge(&a, t.trigger)).count() > 1;
        let lock = a.path.locks.iter().find(two).expect("the scales").clone();
        a.go_to_room(a.path.passages[lock.passage].from);
        for _ in 0..4 {
            a.arena.light(lock.triggers[0].trigger);
            wait(&mut a, STUCK_AFTER / 2);
        }
        assert!(!a.glimmers().is_empty());
        let home = (a.arena.player().x, a.arena.player().y);
        let gate = a.path.passages[a.path.passages[lock.passage].from - 1].gate;
        a.arena.move_player_to((((gate.0 + gate.2) / 2) as f32, ((gate.1 + gate.3) / 2) as f32));
        wait(&mut a, 2);
        a.arena.move_player_to(home);
        wait(&mut a, 2);
        assert!(!a.glimmers().is_empty(), "the passage is not another room");
    }

    /// Something to show in every room that asks for something, once nobody lives there; the
    /// vat, not the triggers, where only what it spills reaches them.
    #[test]
    fn every_room_that_asks_for_something_has_something_to_show() {
        let (mut spills, mut embers) = (0, 0);
        for level in 1..=LEVELS {
            let mut a = Adventure::new(1, level);
            for room in 0..a.path.rooms.len() {
                a.go_to_room(room);
                let keepers: Vec<Keeper> = a.asked(room).map(|(k, _)| k).collect();
                let lives = a.path.map.dens.iter().any(|d| d.room == a.path.rooms[room].bounds);
                let asks = !keepers.is_empty() || a.moths_of(room).next().is_some() || a.is_cut_off(room);
                let shown = a.next_to_use(room);
                assert!(lives || asks != shown.is_empty(), "level {level}, room {room}");
                // Some are set in the walls.
                let r = a.path.rooms[room].bounds;
                let near = |&(x, y): &(f32, f32)| {
                    let deep = |v: f32, low: usize, high: usize| (low as f32 - v).max(v - high as f32);
                    deep(x, r.0, r.2).max(deep(y, r.1, r.3)) < 12.0
                };
                assert!(shown.iter().all(near), "level {level}, room {room}: elsewhere, {shown:?} for {r:?}");
                let wrong = a.arena.embers().filter(|e| !e.is_right);
                let mut wrong = wrong.map(|e| a.arena.structures()[e.body].center());
                embers += wrong.any(|at| shown.contains(&at)) as usize;
                // Vats without marks only spill.
                let spills_there = |v: &&crate::arena::Vat| v.marks.is_none();
                let mut vats =
                    a.arena.vats().iter().filter(spills_there).map(|v| a.arena.structures()[v.body].center());
                if let Some(vat) = vats.find(|&v| a.is_of(room, v)) {
                    assert!(shown.contains(&vat), "level {level}, room {room}: {shown:?}");
                    spills += 1;
                }
            }
        }
        assert!(spills >= 3, "{spills}");
        assert_eq!(embers, 19, "a lamp or an iron that is not as it has to be");
    }
}
