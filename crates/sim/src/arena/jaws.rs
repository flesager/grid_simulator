// SPDX-License-Identifier: GPL-3.0-or-later
//! Jaws: they leave a slit, that the ship goes through and red does not. Whoever stays
//! behind them sees them blink, then they shut and spit them out, unhurt. Once their lock
//! is on, they are wide open for good.

use super::{Arena, Events};
use crate::structure::{Rect, rects_overlap};
use crate::tuning::{JAWS_BLINK, JAWS_SHUT, JAWS_SPIT, JAWS_WAIT};

/// Jaws of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jaws {
    /// What is behind them, in map cells.
    pub inside: Rect,
    /// The two leaves, and what fills the slit once they are shut, by number.
    pub leaves: [usize; 2],
    pub tongue: usize,
    /// Where whoever is behind them is spat, and the way.
    pub out: (f32, f32),
    pub way: (f32, f32),
    /// The lock that holds them open.
    pub lock: usize,
}

/// What they do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bite {
    Waits,
    /// Someone is behind them, since this tick.
    Feels(u64),
    /// Shut until this one.
    Shut(u64),
    /// Held open.
    Wide,
}

impl Arena {
    /// The jaws, and how near they are to shutting: 0 while nobody is behind them, above 1
    /// once shut, and whether they blink. None for those that are wide open.
    pub fn jaws(&self) -> impl Iterator<Item = (Jaws, Option<(f32, bool)>)> + '_ {
        self.jaws.iter().map(|&(jaws, bite)| {
            let near = match bite {
                Bite::Waits => Some((0.0, false)),
                Bite::Feels(since) => {
                    let for_ticks = self.tick - since;
                    Some((for_ticks as f32 / (JAWS_WAIT + JAWS_BLINK) as f32, for_ticks >= JAWS_WAIT))
                }
                Bite::Shut(_) => Some((2.0, false)),
                Bite::Wide => None,
            };
            (jaws, near)
        })
    }

    pub(super) fn run_jaws(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.jaws.len() {
            let (jaws, bite) = self.jaws[k];
            if bite == Bite::Wide {
                continue;
            }
            if self.lock(jaws.lock).all(|(_, on)| on) {
                for i in [jaws.leaves[0], jaws.leaves[1], jaws.tongue] {
                    if !self.structures[i].is_broken() {
                        self.clear_cells(i);
                        self.structures[i].fall();
                    }
                }
                events.broken.extend(jaws.leaves);
                self.jaws[k].1 = Bite::Wide;
                continue;
            }
            let behind = rects_overlap(jaws.inside, self.player_cells());
            self.jaws[k].1 = match bite {
                Bite::Waits if behind => Bite::Feels(tick),
                Bite::Feels(_) if !behind => Bite::Waits,
                Bite::Feels(since) if tick >= since + JAWS_WAIT + JAWS_BLINK => {
                    // Whoever is there is put outside first.
                    let far = |k: usize| (jaws.out.0 + k as f32 * jaws.way.0, jaws.out.1 + k as f32 * jaws.way.1);
                    let free = (0..40).map(far).find(|&(x, y)| self.fits(x, y));
                    (self.player.x, self.player.y) = free.unwrap_or(jaws.out);
                    self.player.velocity = (JAWS_SPIT * jaws.way.0, JAWS_SPIT * jaws.way.1);
                    events.spat = true;
                    self.shut_the_jaws(jaws, true);
                    Bite::Shut(tick + JAWS_SHUT)
                }
                Bite::Shut(until) if tick >= until => {
                    self.shut_the_jaws(jaws, false);
                    Bite::Waits
                }
                bite => bite,
            };
        }
    }

    fn shut_the_jaws(&mut self, jaws: Jaws, shut: bool) {
        // A weasel in the slit: they shut on it another time.
        if shut && self.has_room(&self.structures[jaws.tongue]) {
            self.structures[jaws.tongue].shows_up();
            self.fill_cells(jaws.tongue);
        } else if !shut && !self.structures[jaws.tongue].is_broken() {
            self.clear_cells(jaws.tongue);
            self.structures[jaws.tongue].fall();
        }
    }

    /// The player is elsewhere: they leave their slit again.
    pub(super) fn open_the_jaws(&mut self) {
        for k in 0..self.jaws.len() {
            if self.jaws[k].1 != Bite::Wide {
                self.shut_the_jaws(self.jaws[k].0, false);
                self.jaws[k].1 = Bite::Waits;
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
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};

    /// A pocket on the right, behind jaws; a float in the open, on the left.
    fn arena(at: (f32, f32)) -> Arena {
        let mut tongue = Structure::scenery((240, 144, 252, 156));
        tongue.fall();
        let all = vec![
            Structure::scenery((240, 60, 252, 144)),
            Structure::scenery((240, 156, 252, 240)),
            tongue,
            Structure::scenery((240, 48, 400, 60)),
            Structure::scenery((240, 240, 400, 252)),
            Structure::scenery((388, 60, 400, 240)),
            Structure::trigger((30, 30, 54, 54), SHOT_LEVELS[0], 7),
        ];
        let mut map = Map::one_screen(at, all);
        let inside = (252, 60, 388, 240);
        map.jaws = vec![Jaws { inside, leaves: [0, 1], tongue: 2, out: (222.0, 150.0), way: (-1.0, 0.0), lock: 7 }];
        Arena::from_map(&map)
    }

    #[test]
    fn who_stays_is_spat_out_unhurt_and_may_come_back_later() {
        let mut a = arena((300.0, 150.0));
        let spat = (0..1000).find(|_| a.step(Input::default()).spat);
        assert_eq!(spat, Some((JAWS_WAIT + JAWS_BLINK) as usize));
        assert!(a.player().x < 240.0 && a.player().hull() == PLAYER_HULL);
        assert!(a.is_wall(246, 150), "shut");
        (0..JAWS_SHUT + 2).for_each(|_| drop(a.step(Input::default())));
        assert!(!a.is_wall(246, 150), "the slit again");
        // In and out in time: nothing.
        a.move_player_to((300.0, 150.0));
        (0..JAWS_WAIT).for_each(|_| assert!(!a.step(Input::default()).spat));
        a.move_player_to((200.0, 150.0));
        (0..1000).for_each(|_| assert!(!a.step(Input::default()).spat));
    }

    #[test]
    fn the_floats_hold_them_open_for_good() {
        let mut a = arena((300.0, 150.0));
        a.light(6);
        (0..2000).for_each(|_| assert!(!a.step(Input::default()).spat));
        assert!(!a.is_wall(246, 100) && !a.is_wall(246, 150) && a.jaws().next().unwrap().1.is_none());
    }
}
