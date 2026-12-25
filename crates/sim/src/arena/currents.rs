// SPDX-License-Identifier: GPL-3.0-or-later
//! Currents: water that runs for ever, faster than one flies: it takes whoever is in it, and
//! only slows for who goes against it. Waves do not feel it, nor do weasels.

use super::Arena;
use crate::footprint::Side;
use crate::structure::{Rect, outward};
use crate::tuning::CURRENT_RUNS;

/// A current of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Current {
    pub bounds: Rect,
    pub way: Side,
}

impl Current {
    fn holds(&self, (x, y): (f32, f32)) -> bool {
        let (left, top, right, bottom) = self.bounds;
        (left as f32..right as f32).contains(&x) && (top as f32..bottom as f32).contains(&y)
    }
}

impl Arena {
    pub fn currents(&self) -> &[Current] {
        &self.currents
    }

    /// How far the water takes the player, in cells per tick.
    pub(super) fn carried_by_the_water(&self) -> (f32, f32) {
        let here = (self.player.x, self.player.y);
        self.currents.iter().find(|c| c.holds(here)).map_or((0.0, 0.0), |c| {
            let (ux, uy) = outward(c.way);
            (CURRENT_RUNS * ux, CURRENT_RUNS * uy)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;

    fn arena() -> Arena {
        let mut map = Map::one_screen((200.0, 150.0), vec![]);
        map.currents = vec![Current { bounds: (100, 120, 400, 180), way: Side::Right }];
        Arena::from_map(&map)
    }

    #[test]
    fn one_never_goes_up_it_but_crosses_it() {
        // (Which way one flies, where one is after half a second.)
        let after = |move_dir| {
            let mut a = arena();
            (0..90).for_each(|_| drop(a.step(Input { move_dir, ..Input::default() })));
            (a.player().x, a.player().y)
        };
        let [still, against, with, across] = [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0)].map(after);
        assert!(against.0 > 205.0 && against.0 < still.0 - 40.0, "{against:?}, {still:?}");
        assert!(with.0 > still.0 + 40.0);
        assert!(across.1 < 118.0, "out on the bank: {across:?}");
    }

    #[test]
    fn it_leaves_the_banks_alone() {
        let mut a = arena();
        a.move_player_to((200.0, 100.0));
        (0..180).for_each(|_| drop(a.step(Input::default())));
        assert_eq!((a.player().x, a.player().y), (200.0, 100.0));
    }
}
