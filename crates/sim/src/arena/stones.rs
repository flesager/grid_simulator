// SPDX-License-Identifier: GPL-3.0-or-later
//! New basalt: a stone that burns red for a while, then hardens, white, and nothing hurts
//! it until it burns again. Hardening mends a part of the harm. Broken, it is gone for good.

use super::{Arena, Events};
use crate::structure::{Rect, Structure};
use crate::tuning::{SHOT_LEVELS, STONE_BURNS, STONE_HARD, STONE_MENDS, STONE_STRENGTH};

const ROUND: u64 = STONE_BURNS + STONE_HARD;

/// A stone of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stone {
    /// Its room, without the walls: its hours only go by for who is there.
    pub room: Rect,
    /// What it is, by number.
    pub body: usize,
    /// The lock it keeps shut until it is broken.
    pub lock: usize,
    /// How far in its round it is as one comes in, in ticks: each has its own hour.
    pub ahead: u64,
}

impl Stone {
    pub(crate) fn body(rect: Rect) -> Structure {
        Structure::breakable(rect, SHOT_LEVELS[2]).with_strength(STONE_STRENGTH)
    }

    /// The `k`th of so many of a room: they do not burn together.
    pub(crate) fn ahead(k: usize, count: usize) -> u64 {
        k as u64 * ROUND / count.max(1) as u64
    }
}

/// How a stone is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heat {
    /// It burns: the share of that time that is left.
    Burns(f32),
    Hard(f32),
}

/// A stone in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cooling {
    stone: Stone,
    /// How far it is in its round.
    clock: u64,
}

impl Cooling {
    pub(super) fn new(stone: Stone) -> Self {
        Self { stone, clock: stone.ahead }
    }
}

impl Arena {
    /// The stones that stand, by number, and how each is.
    pub fn stones(&self) -> impl Iterator<Item = (usize, Heat)> + '_ {
        let standing = self.stones.iter().filter(|c| !self.structures[c.stone.body].is_broken());
        standing.map(|c| {
            let left = |of: u64, from: u64| 1.0 - (c.clock - from) as f32 / of as f32;
            let burns = c.clock < STONE_BURNS;
            (
                c.stone.body,
                if burns { Heat::Burns(left(STONE_BURNS, 0)) } else { Heat::Hard(left(STONE_HARD, STONE_BURNS)) },
            )
        })
    }

    pub(super) fn map_stones(&self) -> impl Iterator<Item = Stone> + '_ {
        self.stones.iter().map(|c| c.stone)
    }

    pub(super) fn run_stones(&mut self, events: &mut Events) {
        for k in 0..self.stones.len() {
            let Stone { room, body, lock, .. } = self.stones[k].stone;
            if self.structures[body].is_broken() {
                self.open_doors(lock, events);
                continue;
            }
            // From out of the room, where its hours do not go by, nothing hurts it.
            let is_there = self.is_in(room);
            if is_there {
                self.stones[k].clock = (self.stones[k].clock + 1) % ROUND;
            }
            let clock = self.stones[k].clock;
            if clock == STONE_BURNS {
                self.structures[body].mend(STONE_MENDS);
            }
            self.structures[body].listens(is_there && clock < STONE_BURNS);
        }
    }

    /// The player is elsewhere: those that stand are whole again, each at its hour.
    pub(super) fn cool_the_stones(&mut self) {
        for k in 0..self.stones.len() {
            self.stones[k] = Cooling::new(self.stones[k].stone);
            self.structures[self.stones[k].stone.body].mend(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;

    /// A stone ahead of the ship, and the door it keeps shut.
    fn arena(far: usize, ahead: u64) -> Arena {
        let all = vec![Stone::body((100 + far, 114, 118 + far, 186)), Structure::door((20, 20, 26, 44), 5)];
        let mut map = Map::one_screen((100.0, 150.0), all);
        map.stones = vec![Stone { room: (0, 0, 480, 300), body: 0, lock: 5, ahead }];
        Arena::from_map(&map)
    }

    fn fire(blue: bool, red: bool) -> Input {
        Input { fire: [blue, red], aim: (1.0, 0.0), ..Input::default() }
    }

    #[test]
    fn red_breaks_it_in_one_round_for_who_starts_early() {
        for far in [50, 100] {
            let mut a = arena(far, 0);
            let after = (0..ROUND).find(|_| !a.step(fire(false, true)).broken.is_empty());
            println!("{far} cells away: broken after {:?} s", after.map(|t| t as f32 / 180.0));
            assert!(after.is_some_and(|t| t < STONE_BURNS), "{far}: {after:?}");
            a.step(Input::default());
            assert!(a.structures()[1].is_open() && a.stones().next().is_none());
        }
        let mut a = arena(50, 0);
        assert!((0..3 * ROUND).all(|_| a.step(fire(true, false)).broken.is_empty()), "blue does nothing");
    }

    #[test]
    fn nothing_reaches_it_from_out_of_its_room() {
        let mut a = arena(50, 0);
        a.stones[0].stone.room = (120, 0, 480, 300);
        (0..2 * ROUND).for_each(|_| assert!(a.step(fire(false, true)).broken.is_empty()));
        assert_eq!(a.structures()[0].damage(), 0.0);
    }

    #[test]
    fn hard_it_takes_nothing_and_is_partly_mended() {
        let mut a = arena(50, STONE_BURNS + 1);
        assert!(matches!(a.stones().next(), Some((0, Heat::Hard(_)))));
        (0..STONE_HARD - 10).for_each(|_| drop(a.step(fire(false, true))));
        assert_eq!(a.structures()[0].damage(), 0.0, "white, nothing hurts it");
        // Some harm at the end of its red hour: a third of its strength comes back.
        let mut a = arena(50, 0);
        (0..STONE_BURNS - 10).for_each(|_| drop(a.step(Input::default())));
        a.wound_structure(0, 0.6);
        (0..60).for_each(|_| drop(a.step(Input::default())));
        assert!((a.structures()[0].damage() - 0.6 + STONE_MENDS).abs() < 0.02, "{}", a.structures()[0].damage());
        a.put_player((100.0, 150.0));
        assert!(a.structures()[0].damage() == 0.0);
    }
}
