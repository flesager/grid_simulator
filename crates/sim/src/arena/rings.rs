// SPDX-License-Identifier: GPL-3.0-or-later
//! Locks in rings: a trigger inside a trigger inside a trigger. The outer one set off, the next
//! one is bare, cold. A wrong color does nothing. Some are gray, and sing their colors instead.

use super::{Arena, Events, Sign};
use crate::structure::{Rect, Structure};
use crate::tuning::{SONG_AGAIN, SONG_NOTE};

/// A lock in rings of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Rings {
    /// Its room, without the walls: it only sings for who is there.
    pub room: Rect,
    /// The trigger one sees now, by number.
    pub body: usize,
    /// The color of each, the outer one first.
    pub colors: Vec<f32>,
    /// Whether it does not show them, but sings them.
    pub sings: bool,
}

/// What shows of a lock in rings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Song {
    /// All its colors, always.
    Written,
    /// None: it is gray.
    Silent,
    /// Only that of this ring, from the one that is bare in.
    Note(usize),
}

/// One in the arena, and how many of its rings are gone.
#[derive(Clone, Debug)]
pub(super) struct Peeling {
    rings: Rings,
    gone: usize,
    /// The tick its song begins at: none while nobody is there.
    sings_at: Option<u64>,
}

impl Peeling {
    pub(super) fn new(rings: Rings) -> Self {
        Self { rings, gone: 0, sings_at: None }
    }

    /// The rings left, the bare one too.
    fn left(&self) -> usize {
        self.rings.colors.len() - self.gone
    }
}

impl Arena {
    /// The locks in rings that are not open: the number of each, the colors still under the one
    /// that shows, from the outer one in, and what one sees of them.
    pub fn rings(&self) -> impl Iterator<Item = (usize, &[f32], Song)> + '_ {
        self.rings.iter().filter(|p| p.left() > 0).map(|p| {
            let since = p.sings_at.and_then(|at| self.tick.checked_sub(at)).map(|t| (t / SONG_NOTE) as usize);
            let song = match since {
                _ if !p.rings.sings => Song::Written,
                Some(k) if k < p.left() => Song::Note(k),
                _ => Song::Silent,
            };
            (p.rings.body, &p.rings.colors[p.gone + 1..], song)
        })
    }

    pub(super) fn is_in_rings(&self, i: usize) -> bool {
        self.rings.iter().any(|p| p.rings.body == i)
    }

    /// What the door of a lock in rings shows of it: each ring, and whether it is gone. Of one
    /// that sings, how many they are, not their colors.
    pub(super) fn states_of_rings(&self, i: usize) -> Vec<(Sign, bool)> {
        let p = self.rings.iter().find(|p| p.rings.body == i).expect("a lock in rings");
        let shown = |&c: &f32| if p.rings.sings { Sign::Plain } else { Sign::Wave(c) };
        let open = self.structures[i].is_on();
        p.rings.colors.iter().enumerate().map(|(k, c)| (shown(c), open || k < p.gone)).collect()
    }

    /// They sing as one comes in, and again once nothing was fired for a while.
    pub(super) fn run_rings(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.rings.len() {
            let there = self.is_in(self.rings[k].rings.room);
            let p = &mut self.rings[k];
            if !p.rings.sings || p.left() == 0 {
                continue;
            }
            p.sings_at = match p.sings_at {
                _ if !there => None,
                None => Some(tick + SONG_NOTE / 2),
                Some(_) if !events.fired.is_empty() => Some(tick + SONG_AGAIN),
                Some(at) if tick >= at + SONG_NOTE * p.left() as u64 + SONG_AGAIN => Some(tick),
                at => at,
            };
            let note = p.sings_at.and_then(|at| tick.checked_sub(at)).filter(|t| t.is_multiple_of(SONG_NOTE));
            if let Some(k) = note.map(|t| (t / SONG_NOTE) as usize).filter(|&k| k < p.left()) {
                events.sung.push(p.rings.colors[p.gone + k]);
            }
        }
    }

    /// A trigger was just set off: if there is another one in it, that one takes its place.
    pub(crate) fn peel(&mut self, i: usize) {
        let Some(p) = self.rings.iter_mut().find(|p| p.rings.body == i) else { return };
        p.gone += 1;
        if let (Some(&next), Some(t)) = (p.rings.colors.get(p.gone), self.structures[i].as_trigger()) {
            // A new one, whose skin is as deep as its own color asks.
            self.structures[i] = Structure::ring(self.structures[i].bounds(), next, t.lock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::tuning::SHOT_LEVELS;

    fn rings(colors: Vec<f32>, sings: bool) -> Rings {
        Rings { room: (6, 6, 474, 294), body: 0, colors, sings }
    }

    #[test]
    fn its_rings_go_in_order_then_its_door_opens() {
        let [blue, green, red] = SHOT_LEVELS;
        let lock = Structure::ring((200, 135, 230, 165), red, 3);
        let mut map = Map::one_screen((120.0, 150.0), vec![lock, Structure::door((20, 20, 26, 44), 3)]);
        map.rings = vec![rings(vec![red, blue, green], false)];
        let mut a = Arena::from_map(&map);
        let fire = |cannons, a: &mut Arena| {
            let input = Input { fire: cannons, aim: (1.0, 0.0), ..Input::default() };
            let on = (0..720).any(|_| !a.step(input).triggered.is_empty());
            // What was fired dies out.
            (0..200).for_each(|_| drop(a.step(Input::default())));
            on
        };
        assert!(!fire([true, false], &mut a), "blue comes after red");
        assert_eq!(a.rings().next().map(|r| r.1.len()), Some(2));
        for (cannons, left) in [([false, true], 1), ([true, false], 0)] {
            assert!(fire(cannons, &mut a) && !a.structures()[1].is_open());
            assert_eq!(a.rings().next().map(|r| r.1.len()), Some(left));
        }
        assert!(fire([true, true], &mut a) && a.structures()[1].is_open());
        assert!(a.rings().next().is_none());
    }

    #[test]
    fn one_that_sings_shows_a_color_at_a_time_then_none_and_sings_again() {
        let [blue, green, red] = SHOT_LEVELS;
        let lock = Structure::ring((200, 135, 230, 165), blue, 3);
        let mut map = Map::one_screen((120.0, 150.0), vec![lock, Structure::door((20, 20, 26, 44), 3)]);
        map.rings = vec![rings(vec![blue, red, green], true)];
        let mut a = Arena::from_map(&map);
        let listen = |ticks: u64, a: &mut Arena| {
            let (mut heard, mut seen) = (Vec::new(), Vec::new());
            for _ in 0..ticks {
                heard.extend(a.step(Input::default()).sung);
                let now = a.rings().next().expect("it is shut").2;
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            }
            (heard, seen)
        };
        let (heard, seen) = listen(4 * SONG_NOTE, &mut a);
        assert_eq!(heard, [blue, red, green]);
        assert_eq!(seen, [Song::Silent, Song::Note(0), Song::Note(1), Song::Note(2), Song::Silent]);
        assert!(!listen(SONG_AGAIN + 2 * SONG_NOTE, &mut a).0.is_empty(), "again after a while");
        // Not while one fires.
        let fire = Input { fire: [false, true], aim: (0.0, 1.0), ..Input::default() };
        assert!((0..2 * SONG_AGAIN).all(|_| a.step(fire).sung.is_empty()));
    }
}
