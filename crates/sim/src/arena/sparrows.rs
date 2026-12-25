// SPDX-License-Identifier: GPL-3.0-or-later
//! Flocks of sparrows, of one color each: eight of them turn round a point, wide, then
//! tight. Wide, nothing they take lasts, and a shot startles them: they do not draw in. One
//! that falls wears its neighbors, and comes back while others fly: they fall together, when
//! they are tight, or not at all. A flock that lasts too long tires.

use super::{Arena, Events};
use crate::footprint::Footprint;
use crate::structure::{Rect, Structure};
use crate::tuning::{
    SHOT_LEVELS, SPARROW_BACK, SPARROW_MENDS, SPARROW_ROUND, SPARROW_STRENGTH, SPARROW_TIRES, SPARROW_TIRES_EVERY,
    SPARROW_TURN, SPARROW_WEARS, SPARROWS_TIGHT, SPARROWS_WIDE,
};
use std::f32::consts::TAU;

/// How many fly together.
pub const SPARROWS: usize = 8;
/// How wide one is, in cells.
const WIDE: usize = 8;
/// So many ticks between two of its steps.
const EVERY: u64 = 3;
/// How hard one shoves the ship that is in its way, in cells per tick.
const SHOVES: f32 = 1.4;
/// How hard one is hit, wide, for all of them to be startled.
const STARTLES: f32 = 0.08;

/// A flock of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flock {
    /// Its room, without the walls: it flies for who is there.
    pub room: Rect,
    /// What it turns round.
    pub at: (f32, f32),
    /// Its first sparrow, by number: the others follow it.
    pub first: usize,
    pub lock: usize,
}

impl Flock {
    /// The sparrows of one that turns there, as they are at first.
    pub(crate) fn birds(at: (f32, f32), color: f32) -> impl Iterator<Item = Structure> {
        (0..SPARROWS).map(move |k| {
            let half = WIDE as f32 / 2.0;
            let cells = (0..WIDE).flat_map(|y| (0..WIDE).map(move |x| (x, y)));
            let round = cells.filter(|&(x, y)| (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half) <= half);
            let (shape, _) = Footprint::from_cells(round).expect("a sparrow has cells");
            let strength = SHOT_LEVELS.iter().position(|&l| l == color).map_or(1.0, |c| SPARROW_STRENGTH[c]);
            Structure::sparrow(corner(place(at, k, 0, 0)), shape, color).with_strength(strength)
        })
    }

    fn birds_by_number(&self) -> std::ops::Range<usize> {
        self.first..self.first + SPARROWS
    }
}

/// How far from their middle they fly, a wide circle at first.
fn breadth(clock: u64) -> f32 {
    let breath = 0.5 + 0.5 * (TAU * clock as f32 / SPARROW_ROUND as f32).cos();
    // Longer at both ends than on the way.
    let breath = breath * breath * (3.0 - 2.0 * breath);
    SPARROWS_TIGHT + (SPARROWS_WIDE - SPARROWS_TIGHT) * breath
}

/// Where the `k`th one is.
fn place((x, y): (f32, f32), k: usize, clock: u64, age: u64) -> (f32, f32) {
    let (sin, cos) = (TAU * k as f32 / SPARROWS as f32 + SPARROW_TURN * age as f32).sin_cos();
    (x + breadth(clock) * cos, y + breadth(clock) * sin)
}

fn corner((x, y): (f32, f32)) -> (usize, usize) {
    let half = WIDE as f32 / 2.0;
    ((x - half).round() as usize, (y - half).round() as usize)
}

/// A flock in the arena.
#[derive(Clone, Debug)]
pub(super) struct Flying {
    pub(super) flock: Flock,
    /// How far it is in its breathing, and for how long it has flown for the player.
    clock: u64,
    age: u64,
    /// The tick it was startled at last.
    startled: Option<u64>,
    /// The tick each one that fell comes back at.
    back: [Option<u64>; SPARROWS],
    /// Whether all of them were down at once.
    pub(super) done: bool,
}

impl Flying {
    pub(super) fn new(flock: Flock) -> Self {
        Self { flock, clock: 0, age: 0, startled: None, back: [None; SPARROWS], done: false }
    }
}

impl Arena {
    /// The flocks that still fly, how far from its middle each does, and whether a shot
    /// startled it just now.
    pub fn flocks(&self) -> impl Iterator<Item = (Flock, f32, bool)> + '_ {
        let startled = |f: &Flying| f.startled.is_some_and(|at| self.tick < at + 60);
        self.flocks.iter().filter(|f| !f.done).map(move |f| (f.flock, breadth(f.clock), startled(f)))
    }

    pub(super) fn run_flocks(&mut self, tick: u64, events: &mut Events) {
        for f in 0..self.flocks.len() {
            let Flying { flock, clock, age, done, .. } = self.flocks[f];
            // From out of the room, where they do not fly, nothing hurts them.
            let is_there = self.is_in(flock.room);
            flock.birds_by_number().for_each(|i| self.structures[i].listens(is_there));
            if done || !is_there {
                continue;
            }
            if flock.birds_by_number().all(|i| self.structures[i].is_broken()) {
                self.flocks[f].done = true;
                self.open_doors(flock.lock, events);
                continue;
            }
            // As time goes, one after the other falls for good, whatever the player does.
            let tired = (age.saturating_sub(SPARROW_TIRES)).div_ceil(SPARROW_TIRES_EVERY) as usize;
            let is_wide = breadth(clock) > (SPARROWS_WIDE + SPARROWS_TIGHT) / 2.0;
            if is_wide {
                if flock.birds_by_number().any(|i| self.structures[i].stress() > STARTLES) {
                    self.flocks[f].startled = Some(tick);
                }
                flock.birds_by_number().for_each(|i| self.structures[i].mend(SPARROW_MENDS));
            }
            for (k, i) in flock.birds_by_number().enumerate() {
                let to = corner(place(flock.at, k, clock, age));
                if k < tired && !self.structures[i].is_broken() {
                    self.structures[i].fall();
                    self.break_structure(i, events);
                }
                if self.structures[i].is_broken() {
                    if self.flocks[f].back[k].is_none() {
                        self.flocks[f].back[k] = Some(tick + SPARROW_BACK);
                        self.wear_the_neighbors(i, flock, events);
                    }
                    let at = self.flocks[f].back[k].expect("just said");
                    if tick >= at && k >= tired && self.may_fly(i, to) {
                        self.structures[i].move_to(to);
                        self.structures[i].grow_back(0.0);
                        self.fill_cells(i);
                        self.flocks[f].back[k] = None;
                    }
                } else if (age + k as u64).is_multiple_of(EVERY) && self.may_fly(i, to) {
                    self.clear_cells(i);
                    self.structures[i].move_to(to);
                    self.fill_cells(i);
                }
            }
            self.flocks[f].age += 1;
            // Startled, they stay as wide as they are, until they are too tired for it.
            let startled = self.flocks[f].startled.is_some_and(|at| tick < at + 60);
            if !(is_wide && startled && age < SPARROW_TIRES) {
                self.flocks[f].clock += 1;
            }
        }
    }

    /// One just fell: those right beside it are worn.
    fn wear_the_neighbors(&mut self, fallen: usize, flock: Flock, events: &mut Events) {
        let (x, y) = self.structures[fallen].center();
        for i in flock.birds_by_number() {
            let (nx, ny) = self.structures[i].center();
            if i != fallen && (nx - x).hypot(ny - y) < SPARROW_WEARS.0 && self.structures[i].shock(SPARROW_WEARS.1) {
                self.break_structure(i, events);
            }
        }
    }

    /// Whether a sparrow can go there: it waits for whoever is there, and shoves the ship.
    fn may_fly(&mut self, i: usize, to: (usize, usize)) -> bool {
        let sparrow = &self.structures[i];
        if sparrow.covers_any_at(to, self.player_cells()) {
            let (dx, dy) =
                (self.player.x - to.0 as f32 - WIDE as f32 / 2.0, self.player.y - to.1 as f32 - WIDE as f32 / 2.0);
            let far = dx.hypot(dy).max(0.1);
            self.player.velocity = (SHOVES * dx / far, SHOVES * dy / far);
            return false;
        }
        let mut others =
            self.structures.iter().enumerate().filter(|&(j, o)| j != i && !o.is_broken() && !o.is_sparrow());
        !others.any(|(_, o)| sparrow.overlaps_at(to, o))
    }

    /// The player is elsewhere: a flock that was not brought down is whole again.
    pub(super) fn call_the_flocks_back(&mut self) {
        for f in 0..self.flocks.len() {
            let Flying { flock, done, .. } = self.flocks[f];
            if done {
                continue;
            }
            for (k, i) in flock.birds_by_number().enumerate() {
                self.clear_cells(i);
                self.structures[i].move_to(corner(place(flock.at, k, 0, 0)));
                self.structures[i].grow_back(0.0);
                self.fill_cells(i);
            }
            self.flocks[f] = Flying::new(flock);
        }
    }

    /// Brings all of them down for good.
    #[cfg(test)]
    pub(crate) fn scatter_the_flocks(&mut self) {
        for f in 0..self.flocks.len() {
            self.flocks[f].done = true;
            for i in self.flocks[f].flock.birds_by_number() {
                self.goes_up(i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::tuning::SHOT_LEVELS;

    const AT: (f32, f32) = (240.0, 150.0);

    fn arena(color: usize) -> Arena {
        let mut all: Vec<Structure> = Flock::birds(AT, SHOT_LEVELS[color]).collect();
        all.push(Structure::door((460, 20, 466, 44), 4));
        let mut map = Map::one_screen((150.0, 150.0), all);
        map.flocks = vec![Flock { room: (0, 0, 440, 300), at: AT, first: 0, lock: 4 }];
        Arena::from_map(&map)
    }

    fn up(a: &Arena) -> usize {
        a.structures()[..SPARROWS].iter().filter(|s| !s.is_broken()).count()
    }

    /// Fires at them: all the time, or only when they are tight.
    fn play(color: usize, waits: bool) -> Option<u64> {
        let mut a = arena(color);
        (0..180 * 120).find(|_| {
            let tight = a.flocks().next().is_some_and(|(_, far, _)| far < SPARROWS_TIGHT + 8.0);
            let fires = tight || !waits;
            let fire = [fires && color != 2, fires && color != 0];
            !a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() }).opened.is_empty()
        })
    }

    #[test]
    fn they_fall_together_to_who_waits_for_them_to_draw_in() {
        for color in 0..3 {
            let [waits, holds] = [true, false].map(|w| play(color, w).map(|t| t as f32 / 180.0));
            println!("color {color}: down after {waits:?} s for who waits, {holds:?} s for who does not");
            assert!(waits.is_some_and(|t| t < 12.0) && holds.is_none_or(|t| t > 60.0));
        }
    }

    #[test]
    fn one_that_falls_comes_back_while_others_fly() {
        let mut a = arena(0);
        a.step(Input::default());
        a.break_part(2);
        assert_eq!(up(&a), SPARROWS - 1);
        (0..SPARROW_BACK + 30).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(up(&a), SPARROWS);
        // Not for ever, whatever the player does: in the end they tire.
        (0..SPARROW_TIRES + 3 * SPARROW_TIRES_EVERY).for_each(|_| drop(a.step(Input::default())));
        assert!((3..=6).contains(&up(&a)), "{}", up(&a));
        a.put_player((150.0, 150.0));
        assert_eq!(up(&a), SPARROWS, "whole again for who comes back");
        assert!((0..SPARROW_TIRES + 8 * SPARROW_TIRES_EVERY).any(|_| !a.step(Input::default()).opened.is_empty()));
    }

    #[test]
    fn nothing_reaches_them_from_out_of_their_room() {
        let mut a = arena(0);
        a.flocks[0].flock.room = (170, 0, 440, 300);
        let fire = Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() };
        (0..180 * 12).for_each(|_| assert!(a.step(fire).broken.is_empty()));
        assert!(a.structures()[..SPARROWS].iter().all(|s| s.damage() == 0.0));
    }

    #[test]
    fn nobody_is_caught_among_them() {
        let mut a = arena(0);
        a.move_player_to(AT);
        for _ in 0..180 * 12 {
            a.step(Input::default());
            assert!(a.fits(a.player().x, a.player().y), "{:?}", (a.player().x, a.player().y));
        }
    }
}
