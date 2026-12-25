// SPDX-License-Identifier: GPL-3.0-or-later
//! Chimes: triggers that hear one at a time, each lit in turn, in the dark between. One
//! that was set stays set, and leaves the round.

use super::Arena;
use crate::structure::Rect;
use crate::tuning::{CHIME_DARK, CHIME_LIT};

/// The chimes of a room of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Chimes {
    /// The room, without its walls: they only ring for who is there.
    pub room: Rect,
    /// The triggers, by number, in the order they light up.
    pub triggers: Vec<usize>,
}

/// How a chime is, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chime {
    Dark,
    /// The next one to light up, and how near it is to it, from 0 to 1.
    Next(f32),
    /// It hears its color: the share of its time that is left.
    Lit(f32),
}

/// The chimes in the arena.
#[derive(Clone, Debug)]
pub(super) struct Ringing {
    chimes: Chimes,
    /// Whose turn it is, by its place, and the tick it lights up at: none while nobody is
    /// there.
    turn: Option<(usize, u64)>,
}

impl Ringing {
    pub(super) fn new(chimes: Chimes) -> Self {
        Self { chimes, turn: None }
    }
}

impl Arena {
    /// The chimes, by the number of their trigger, but those that are set.
    pub fn chimes(&self) -> impl Iterator<Item = (usize, Chime)> + '_ {
        self.chimes.iter().flat_map(move |r| {
            r.chimes.triggers.iter().enumerate().filter(|(_, i)| !self.structures[**i].is_on()).map(move |(k, &i)| {
                let how = match r.turn.filter(|t| t.0 == k) {
                    Some((_, at)) if self.tick < at => Chime::Next(1.0 - (at - self.tick) as f32 / CHIME_DARK as f32),
                    Some((_, at)) => Chime::Lit(1.0 - ((self.tick - at) as f32 / CHIME_LIT as f32).min(1.0)),
                    None => Chime::Dark,
                };
                (i, how)
            })
        })
    }

    pub(super) fn run_chimes(&mut self, tick: u64) {
        for c in 0..self.chimes.len() {
            let Chimes { room, triggers } = self.chimes[c].chimes.clone();
            let is_set = |k: usize| self.structures[triggers[k]].is_on();
            // The next one after this one, all the way round.
            let after = |k: usize| (0..triggers.len()).map(|n| (k + n) % triggers.len()).find(|&k| !is_set(k));
            let turn = match self.chimes[c].turn {
                _ if !self.is_in(room) => None,
                None => after(0).map(|k| (k, tick + CHIME_DARK)),
                Some((k, at)) if is_set(k) || tick >= at + CHIME_LIT => after(k + 1).map(|k| (k, tick + CHIME_DARK)),
                still => still,
            };
            self.chimes[c].turn = turn;
            for (k, &i) in triggers.iter().enumerate() {
                self.structures[i].listens(turn.is_some_and(|(lit, at)| lit == k && tick >= at));
            }
        }
    }

    /// The player is elsewhere: the round begins again.
    pub(super) fn hush_the_chimes(&mut self) {
        self.chimes.iter_mut().for_each(|c| c.turn = None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::SHOT_LEVELS;

    /// Three blue triggers round the ship, lit in turn, and their door.
    fn arena() -> Arena {
        let at = |x, y| Structure::trigger((x, y, x + 24, y + 24), SHOT_LEVELS[0], 3);
        let all = vec![at(300, 138), at(228, 30), at(132, 138), Structure::door((20, 20, 26, 44), 3)];
        let mut map = Map::one_screen((240.0, 150.0), all);
        map.chimes = vec![Chimes { room: (60, 6, 474, 294), triggers: vec![0, 1, 2] }];
        Arena::from_map(&map)
    }

    fn lit(a: &Arena) -> Option<usize> {
        a.chimes().find(|(_, how)| matches!(how, Chime::Lit(_))).map(|(i, _)| i)
    }

    fn fire(aim: (f32, f32)) -> Input {
        Input { fire: [true, false], aim, ..Input::default() }
    }

    #[test]
    fn one_hears_only_while_it_is_lit_and_stays_set() {
        let mut a = arena();
        // The second one, from the first tick on: only once its turn comes.
        let on = (0..2000).find(|_| a.step(fire((0.0, -1.0))).triggered == [1]).expect("it hears");
        println!("set after {:.1} s", on as f32 / 180.0);
        assert!(on as u64 > CHIME_LIT + 2 * CHIME_DARK && (on as u64) < 2 * (CHIME_LIT + CHIME_DARK));
        // Out of the round, for good.
        let mut seen = Vec::new();
        for _ in 0..4 * (CHIME_LIT + CHIME_DARK) {
            a.step(Input::default());
            seen.extend(lit(&a).filter(|i| seen.last() != Some(i)));
        }
        assert!(seen.windows(2).all(|w| w[0] + w[1] == 2) && seen.len() >= 4, "the two others in turn: {seen:?}");
        for aim in [(1.0, 0.0), (-1.0, 0.0)] {
            assert!((0..2000).any(|_| !a.step(fire(aim)).triggered.is_empty()));
        }
        assert!(a.structures()[3].is_open() && a.chimes().next().is_none());
    }

    #[test]
    fn they_only_ring_for_who_is_there() {
        let mut a = arena();
        (0..200).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(lit(&a), Some(0));
        a.move_player_to((40.0, 150.0));
        (0..900).for_each(|_| assert!(lit(&a).is_none() || a.step(Input::default()).triggered.is_empty()));
        assert!(lit(&a).is_none() && a.structures()[0].is_deaf());
    }
}
