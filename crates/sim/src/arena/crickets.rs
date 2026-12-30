// SPDX-License-Identifier: GPL-3.0-or-later
//! Crickets of the garden, each in its cage: every few seconds one sings a ring, small and blue. It is
//! somebody else's voice, and it takes the coat of the leaves it goes through as any other.

use super::{Arena, Events};
use crate::Burst;
use crate::structure::Rect;
use crate::tuning::{CRICKET_EVERY, CRICKET_SINGS, SHOT_LEVELS};

/// A cricket of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cricket {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its cage, in map cells.
    pub at: (f32, f32),
}

/// One, in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Caged {
    cricket: Cricket,
    /// For how many ticks somebody has been in its room.
    waits: u64,
}

impl Caged {
    pub(super) fn new(cricket: Cricket) -> Self {
        Self { cricket, waits: 0 }
    }
}

impl Arena {
    /// The crickets: where each is, and how near it is to sing, from 0 to 1.
    pub fn crickets(&self) -> impl Iterator<Item = ((f32, f32), f32)> + '_ {
        self.crickets.iter().map(|c| (c.cricket.at, (c.waits % CRICKET_EVERY) as f32 / CRICKET_EVERY as f32))
    }

    pub(super) fn run_crickets(&mut self, events: &mut Events) {
        for k in 0..self.crickets.len() {
            let Caged { cricket, waits } = self.crickets[k];
            self.crickets[k].waits = if self.is_in(cricket.room) { waits + 1 } else { 0 };
            if self.crickets[k].waits > 0 && self.crickets[k].waits.is_multiple_of(CRICKET_EVERY) {
                let ring = Burst::point(cricket.at.0 as usize, cricket.at.1 as usize, SHOT_LEVELS[0]);
                self.medium.emit(Burst { amplitude: CRICKET_SINGS.0, cycles: CRICKET_SINGS.1, ..ring });
                events.crickets_sang += 1;
            }
        }
    }

    pub(super) fn hush_the_crickets(&mut self) {
        self.crickets.iter_mut().for_each(|c| c.waits = 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Input, Leaves, LeavesKind};
    use crate::map::Map;
    use crate::structure::Structure;

    /// Its ring sets off a blue button near it, and through red leaves a red one; none without them.
    #[test]
    fn it_sings_blue_and_borrows_coats() {
        let room = (0, 0, 480, 300);
        let first = |button: f32, leaves: Option<f32>| {
            let mut map = Map::one_screen((96.0, 150.0), vec![Structure::trigger((330, 138, 354, 162), button, 2)]);
            map.is_a_garden = true;
            map.crickets = vec![Cricket { room, at: (270.0, 150.0) }];
            let hedge = |color| Leaves { room, at: (288, 120, 294, 180), color, kind: LeavesKind::Clipped };
            map.leaves = leaves.map(hedge).into_iter().collect();
            let mut a = Arena::from_map(&map);
            (0..180 * 14).find(|_| !a.step(Input::default()).triggered.is_empty())
        };
        let (plain, dressed) = (first(SHOT_LEVELS[0], None), first(SHOT_LEVELS[2], Some(SHOT_LEVELS[2])));
        println!("{plain:?} {dressed:?}");
        assert!(plain.is_some_and(|t| t < CRICKET_EVERY + 180) && dressed.is_some_and(|t| t < CRICKET_EVERY + 180));
        assert_eq!((first(SHOT_LEVELS[2], None), first(SHOT_LEVELS[0], Some(SHOT_LEVELS[2]))), (None, None));
    }

    /// One song every four seconds teaches a tree nothing, however near, even while one fires elsewhere.
    #[test]
    fn it_teaches_no_tree() {
        let room = (0, 0, 480, 300);
        let mut map = Map::one_screen((96.0, 150.0), Vec::new());
        map.is_a_garden = true;
        map.crickets = vec![Cricket { room, at: (270.0, 150.0) }];
        map.leaves = vec![Leaves { room, at: (294, 126, 342, 174), color: SHOT_LEVELS[2], kind: LeavesKind::Loose }];
        let mut a = Arena::from_map(&map);
        let away = Input { fire: [false, true], aim: (-1.0, 0.0), ..Input::default() };
        (0..180 * 40).for_each(|_| drop(a.step(away)));
        assert_eq!(a.trees().next().unwrap().color, SHOT_LEVELS[2]);
    }
}
