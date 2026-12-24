// SPDX-License-Identifier: GPL-3.0-or-later
//! Vines: blue cuts one, and its red root is bare for a while. Burnt in time, it is over;
//! else it grows back, twice as strong.

use super::Arena;
use crate::structure::Rect;
use crate::tuning::{VINE_BARE, VINE_STRONGEST};

/// A vine of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vine {
    /// Its room, without the walls.
    pub room: Rect,
    /// What grows across the way, and its root, a trigger, by number.
    pub body: usize,
    pub root: usize,
}

/// A vine in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Growing {
    pub(super) vine: Vine,
    /// The tick it grows back at, once cut.
    back_at: Option<u64>,
    /// How much stronger than at first it is.
    strong: f32,
}

impl Growing {
    pub(super) fn new(vine: Vine) -> Self {
        Self { vine, back_at: None, strong: 1.0 }
    }
}

impl Arena {
    /// The vines, and for one that is cut, its root not burnt, the share of its time left.
    pub fn vines(&self) -> impl Iterator<Item = (Vine, Option<f32>)> + '_ {
        self.vines.iter().map(|g| {
            let bare = g.back_at.filter(|_| !self.structures[g.vine.root].is_on());
            (g.vine, bare.map(|at| at.saturating_sub(self.tick) as f32 / VINE_BARE as f32))
        })
    }

    /// The player is elsewhere: those that were not burnt are as at first.
    pub(super) fn let_the_vines_be(&mut self) {
        for k in 0..self.vines.len() {
            let Growing { vine: Vine { body, root, .. }, strong, .. } = self.vines[k];
            if self.structures[root].is_on() {
                continue;
            }
            self.structures[body].grows_back_stronger(1.0 / strong);
            self.structures[root].switch_off();
            self.structures[root].listens(false);
            self.vines[k] = Growing::new(self.vines[k].vine);
        }
    }

    pub(super) fn run_vines(&mut self, tick: u64) {
        for k in 0..self.vines.len() {
            let Growing { vine: Vine { body, root, .. }, back_at, strong } = self.vines[k];
            if self.structures[root].is_on() {
                continue;
            }
            let cut = self.structures[body].is_broken();
            self.structures[root].listens(cut);
            match back_at {
                None if cut => self.vines[k].back_at = Some(tick + VINE_BARE),
                // Never on someone: it waits.
                Some(at) if tick >= at && self.has_room(&self.structures[body]) => {
                    let stronger = (2.0 * strong).min(VINE_STRONGEST);
                    self.structures[body].grows_back_stronger(stronger / strong);
                    self.fill_cells(body);
                    self.structures[root].switch_off();
                    self.structures[root].listens(false);
                    (self.vines[k].back_at, self.vines[k].strong) = (None, stronger);
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::SHOT_LEVELS;

    /// A vine ahead of the ship, between two walls, its root behind it.
    fn arena() -> Arena {
        let all = vec![
            Structure::breakable((200, 114, 212, 186), SHOT_LEVELS[0]),
            Structure::trigger((260, 138, 284, 162), SHOT_LEVELS[2], 5),
            Structure::door((20, 20, 26, 44), 5),
            Structure::scenery((200, 0, 212, 114)),
            Structure::scenery((200, 186, 212, 300)),
        ];
        let mut map = Map::one_screen((140.0, 150.0), all);
        map.vines = vec![Vine { room: (0, 0, 480, 300), body: 0, root: 1 }];
        Arena::from_map(&map)
    }

    fn fire(fire: [bool; 2]) -> Input {
        Input { fire, aim: (1.0, 0.0), ..Input::default() }
    }

    fn cut(a: &mut Arena) -> Option<usize> {
        (0..180 * 10).find(|_| !a.step(fire([true, false])).broken.is_empty())
    }

    #[test]
    fn blue_cuts_it_then_red_burns_its_root() {
        let mut a = arena();
        assert!((0..180 * 3).all(|_| a.step(fire([false, true])).triggered.is_empty()), "nothing through it");
        let after = cut(&mut a).expect("blue cuts it");
        println!("cut after {:.1} s", after as f32 / 180.0);
        let on = (0..180 * 6).find(|_| a.step(fire([false, true])).triggered == [1]).expect("red burns it");
        println!("burnt after {:.1} s", on as f32 / 180.0);
        (0..VINE_BARE * 2).for_each(|_| drop(a.step(Input::default())));
        assert!(a.structures()[0].is_broken() && a.structures()[2].is_open(), "for good");
    }

    #[test]
    fn left_alone_it_grows_back_stronger() {
        let mut a = arena();
        let first = cut(&mut a).unwrap();
        assert!(a.vines().next().unwrap().1.is_none());
        a.step(Input::default());
        assert!(a.vines().next().unwrap().1.is_some_and(|left| left > 0.9));
        (0..VINE_BARE + 2).for_each(|_| drop(a.step(Input::default())));
        assert!(!a.structures()[0].is_broken() && a.is_wall(205, 150));
        let second = cut(&mut a).unwrap();
        println!("{first} then {second} ticks");
        assert!(second > first + first / 4);
        a.put_player((140.0, 150.0));
        assert_eq!(cut(&mut a), Some(first), "as at first, for who comes back");
        // Not on someone.
        a.move_player_to((206.0, 150.0));
        (0..VINE_BARE * 2).for_each(|_| drop(a.step(Input::default())));
        assert!(a.structures()[0].is_broken());
        a.move_player_to((140.0, 150.0));
        a.step(Input::default());
        assert!(!a.structures()[0].is_broken());
    }
}
