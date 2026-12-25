// SPDX-License-Identifier: GPL-3.0-or-later
//! Hammers of a forge, by two: one is down, a wall across the way, and the other one up, a
//! shadow that nothing reaches; they change places, and the ground shakes before. A head is
//! a trigger while it is down. One that was set stays up for good.

use super::{Arena, Events};
use crate::structure::{Rect, middle};
use crate::tuning::{HAMMER_SHAKES, HAMMER_STAYS};

/// Two hammers of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hammers {
    /// Their room, without the walls: they only beat for who is there.
    pub room: Rect,
    /// Their heads, triggers, by number: the first one is down first.
    pub heads: [usize; 2],
}

/// Two hammers in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beating {
    hammers: Hammers,
    /// Which one is down, or comes down next, and the tick they change places at: none
    /// until the player is there.
    down: usize,
    until: Option<u64>,
}

impl Beating {
    pub(super) fn new(hammers: Hammers) -> Self {
        Self { hammers, down: 0, until: None }
    }
}

impl Arena {
    /// The heads of the hammers that were not set, by number; and for one that is up, how
    /// near it is to coming down as the ground shakes, from 0 to 1.
    pub fn hammers(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.hammers.iter().flat_map(move |b| {
            let left = b.until.map_or(HAMMER_STAYS, |at| at.saturating_sub(self.tick));
            let shakes = 1.0 - left as f32 / HAMMER_SHAKES as f32;
            let near = move |k: usize| if k == b.down { 0.0 } else { shakes.max(0.0) };
            let heads = b.hammers.heads.into_iter().enumerate();
            heads.filter(|&(_, i)| !self.structures[i].is_on()).map(move |(k, i)| (i, near(k)))
        })
    }

    pub(super) fn run_hammers(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.hammers.len() {
            let Beating { hammers: Hammers { room, heads }, down, until } = self.hammers[k];
            for i in heads.into_iter().filter(|&i| self.structures[i].is_on()).collect::<Vec<_>>() {
                self.goes_up(i);
            }
            if !self.is_in(room) {
                self.hammers[k].until = None;
                continue;
            }
            let until = until.unwrap_or(tick + HAMMER_STAYS);
            self.hammers[k].until = Some(until);
            if tick < until {
                continue;
            }
            self.goes_up(heads[down]);
            let next = 1 - down;
            if !self.structures[heads[next]].is_on() {
                let (x0, y0, x1, y1) = self.structures[heads[next]].bounds();
                let (cx, cy) = middle((x0, y0, x1, y1));
                let (px, py) = (self.player.x, self.player.y);
                // The way they were off its middle: the shortest one, more or less.
                let off =
                    if px == cx && py == cy { (middle(room).0 - cx, middle(room).1 - cy) } else { (px - cx, py - cy) };
                self.comes_down(heads[next], (x0, y0), off, events);
            }
            (self.hammers[k].down, self.hammers[k].until) = (next, Some(tick + HAMMER_STAYS));
        }
    }

    /// The player is elsewhere: they start again as they were at first.
    pub(super) fn rest_the_hammers(&mut self) {
        for k in 0..self.hammers.len() {
            let Hammers { heads: [first, second], .. } = self.hammers[k].hammers;
            self.goes_up(second);
            if self.structures[first].is_broken() && !self.structures[first].is_on() {
                self.structures[first].shows_up();
                self.fill_cells(first);
            }
            self.hammers[k] = Beating::new(self.hammers[k].hammers);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};
    use crate::waves::{self, EnemyKind};

    /// A blue head above, down first, and a red one below; their door far away.
    fn arena(at: (f32, f32), more: Vec<Structure>) -> Arena {
        let mut second = Structure::trigger((200, 200, 248, 248), SHOT_LEVELS[2], 3);
        second.fall();
        let mut all = vec![Structure::trigger((200, 60, 248, 108), SHOT_LEVELS[0], 3), second];
        all.push(Structure::door((460, 20, 466, 44), 3));
        all.extend(more);
        let mut map = Map::one_screen(at, all);
        map.hammers = vec![Hammers { room: (6, 6, 440, 294), heads: [0, 1] }];
        Arena::from_map(&map)
    }

    #[test]
    fn each_takes_its_color_while_it_is_down() {
        let mut a = arena((120.0, 224.0), Vec::new());
        let red = Input { fire: [false, true], aim: (1.0, 0.0), ..Input::default() };
        // Up: nothing there to hit. Then it comes down.
        assert!((0..HAMMER_STAYS).all(|_| a.step(red).triggered.is_empty()) && !a.is_wall(224, 224));
        assert!((0..HAMMER_STAYS).any(|_| a.step(red).triggered == [1]), "red while it is down");
        a.step(Input::default());
        assert!(!a.is_wall(224, 224), "up for good");
        a.move_player_to((120.0, 84.0));
        let blue = Input { fire: [true, false], ..red };
        assert!((0..3 * HAMMER_STAYS).any(|_| a.step(blue).triggered == [0]));
        assert!(a.structures()[2].is_open());
        (0..3 * HAMMER_STAYS).for_each(|_| assert!(a.step(Input::default()).landed.is_empty()));
        assert!(!a.is_wall(224, 84) && a.hammers().next().is_none());
    }

    #[test]
    fn who_is_under_one_is_shoved_out_of_it_and_a_weasel_is_crushed() {
        let weasel = waves::enemy(EnemyKind::Weasel, (232, 230), SHOT_LEVELS[0], 1, 0).with_speed(0.001);
        for at in [(224.0, 224.0), (206.0, 215.0), (240.0, 206.0)] {
            let mut a = arena((120.0, 150.0), Vec::new());
            a.move_player_to(at);
            a.add_structure(weasel.clone());
            let landed = (0..=HAMMER_STAYS).map(|_| a.step(Input::default())).find(|e| !e.landed.is_empty());
            assert_eq!(landed.expect("it comes down").broken, [3]);
            let p = *a.player();
            assert!(a.fits(p.x, p.y) && p.hull() == PLAYER_HULL && p.velocity().0.hypot(p.velocity().1) > 1.0);
            assert!((p.x - at.0).hypot(p.y - at.1) < 40.0, "beside it: {at:?} to {:?}", (p.x, p.y));
        }
    }

    #[test]
    fn they_start_again_for_who_comes_back() {
        let mut a = arena((120.0, 224.0), Vec::new());
        (0..HAMMER_STAYS + 9).for_each(|_| drop(a.step(Input::default())));
        assert!(a.is_wall(224, 224) && !a.is_wall(224, 84));
        a.put_player((120.0, 224.0));
        assert!(!a.is_wall(224, 224) && a.is_wall(224, 84));
    }
}
