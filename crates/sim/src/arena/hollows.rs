// SPDX-License-Identifier: GPL-3.0-or-later
//! Hollow trees of the wood: any wave sets one humming, and a while later it calls, one ring all
//! round, long enough to be elsewhere by then. It calls for what nobody else reaches from there.

use super::{Arena, Events};
use crate::Burst;
use crate::structure::Rect;
use crate::tuning::{HOLLOW_CALLS, HOLLOW_HUMS, HOLLOW_RESTS, SHOT_LEVELS, WOOD_HEARS};

/// A hollow tree of the map: a stump, that waves go over and ships do not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hollow {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its body, by number.
    pub body: usize,
}

/// One, in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Humming {
    tree: Hollow,
    /// The tick it calls at, if it hums; the one it hears again from.
    calls_at: Option<u64>,
    rests_until: u64,
}

impl Humming {
    pub(super) fn new(tree: Hollow) -> Self {
        Self { tree, calls_at: None, rests_until: 0 }
    }
}

impl Arena {
    /// The hollow trees: their body, by number, and how near each is to call, from 0 to 1, if it hums.
    pub fn hollows(&self) -> impl Iterator<Item = (usize, Option<f32>)> + '_ {
        let near = |at: u64| 1.0 - at.saturating_sub(self.tick) as f32 / HOLLOW_HUMS as f32;
        self.hollows.iter().map(move |h| (h.tree.body, h.calls_at.map(near)))
    }

    pub(super) fn run_hollows(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.hollows.len() {
            let Humming { tree, calls_at, rests_until } = self.hollows[k];
            if !self.is_in(tree.room) {
                self.hollows[k] = Humming::new(tree);
            } else if calls_at.is_some_and(|at| tick >= at) {
                let (x, y) = self.structures[tree.body].center();
                let ring = Burst::point(x as usize, y as usize, SHOT_LEVELS[2]);
                self.medium.emit(Burst { amplitude: HOLLOW_CALLS.0, cycles: HOLLOW_CALLS.1, ..ring });
                events.hollows_called += 1;
                self.hollows[k] = Humming { tree, calls_at: None, rests_until: tick + HOLLOW_RESTS };
            } else if calls_at.is_none() && tick >= rests_until && self.hears_a_wave(tree.body) {
                self.hollows[k].calls_at = Some(tick + HOLLOW_HUMS);
            }
        }
    }

    fn hears_a_wave(&self, body: usize) -> bool {
        let (x0, y0, x1, y1) = self.structures[body].bounds();
        (y0..y1).any(|y| self.medium.highest(y, (x0, x1)) > WOOD_HEARS)
    }

    pub(super) fn hush_the_hollows(&mut self) {
        self.hollows.iter_mut().for_each(|h| *h = Humming::new(h.tree));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::footprint::Footprint;
    use crate::map::Map;
    use crate::structure::Structure;

    /// It calls a trunk that the shot itself never touched, a while after the wave that woke it.
    #[test]
    fn it_calls_once_a_while_after_it_heard() {
        let tree = Structure::ditch_shaped((200, 140), Footprint::rect(18, 18));
        let mut map = Map::one_screen((96.0, 150.0), vec![tree]);
        map.hollows = vec![Hollow { room: (0, 0, 480, 300), body: 0 }];
        let mut a = Arena::from_map(&map);
        let fire = Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() };
        (0..90).for_each(|_| drop(a.step(fire)));
        let calls = |a: &Arena| a.hollows().next().unwrap().1;
        assert!(calls(&a).is_some());
        // Behind it, where nothing blue passes: still, then a ring, thirteen blocks away.
        let high = |a: &Arena| (0..12).map(|k| a.value(209, 226 + k).abs()).fold(0.0, f32::max);
        let mut loud = None;
        for t in 0..900 {
            a.step(Input::default());
            if t > 120 && loud.is_none() && high(&a) > WOOD_HEARS {
                loud = Some(t);
            }
        }
        assert!(loud.is_some_and(|t| (180..420).contains(&t)), "{loud:?}");
        assert!(calls(&a).is_none(), "nobody woke it again, not even itself");
    }
}
