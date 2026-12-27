// SPDX-License-Identifier: GPL-3.0-or-later
//! Gauges, and the doors that are only open while they are full enough: one fills them,
//! then runs. Once one is in the doorway, it stays open for good.

use super::ice::ROUND_A_MACHINE;
use super::{Arena, Events};
use crate::structure::{Structure, rects_overlap};
use crate::tuning::{GAUGE_FALLS, GAUGE_SHUTS};

impl Arena {
    /// The gauges go off as they empty, and their doors shut.
    pub(super) fn run_gauges(&mut self, tick: u64, events: &mut Events) {
        for g in 0..self.structures.len() {
            let Some(trigger) = self.structures[g].as_trigger().filter(|t| t.leaks) else { continue };
            if self.is_held_by_ice(self.structures[g].bounds(), ROUND_A_MACHINE) {
                self.structures[g].does_not_leak();
            }
            self.structures[g].slip_off();
            if self.keep_the_doors(trigger.lock, events) {
                self.structures[g].seal(tick);
            }
        }
    }

    /// Shuts the doors of a lock that no longer has all it waits for; or says that the player is
    /// in one, which then has to stay open for good: nobody is crushed, and one may come back
    /// that way.
    pub(super) fn keep_the_doors(&mut self, lock: usize, events: &mut Events) -> bool {
        let is_its = |s: &Structure| s.door_lock() == Some(lock) && s.is_open();
        let doors: Vec<usize> = (0..self.structures.len()).filter(|&d| is_its(&self.structures[d])).collect();
        let player = self.player_cells();
        if doors.iter().any(|&d| rects_overlap(self.structures[d].bounds(), player)) {
            return true;
        }
        if self.lock(lock).all(|(_, on)| on) {
            return false;
        }
        for d in doors {
            // An enemy in it: later.
            if self.has_room(&self.structures[d]) {
                self.structures[d].shut();
                self.fill_cells(d);
                events.shut.push(d);
            }
        }
        false
    }

    /// For an open door that gauges or irons hold: for how many ticks more, once
    /// nothing fills or heats them.
    pub fn held_open(&self, door: usize) -> Option<f32> {
        let lock = self.structures[door].door_lock().filter(|_| self.structures[door].is_open())?;
        let gauges = self.structures.iter().filter(|s| s.as_trigger().is_some_and(|t| t.leaks && t.lock == lock));
        gauges.map(|s| ((s.charge() - GAUGE_SHUTS) / GAUGE_FALLS).max(0.0)).chain(self.soft_for(lock)).reduce(f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::tuning::SHOT_LEVELS;

    /// A red gauge ahead of the ship, and a door behind it.
    fn arena() -> Arena {
        let gauge = Structure::gauge((240, 135, 270, 165), SHOT_LEVELS[2], 0);
        Arena::with_layout((150.0, 150.0), &[gauge, Structure::door((90, 138, 102, 162), 0)])
    }

    const RED: Input = Input { move_dir: (0.0, 0.0), fire: [false, true], aim: (1.0, 0.0), bomb: false, action: false };

    /// The tick its door opens, or shuts, at.
    fn when(a: &mut Arena, input: Input, of: impl Fn(Events) -> Vec<usize>) -> Option<u64> {
        (0..180 * 20).find(|_| of(a.step(input)) == [1])
    }

    #[test]
    fn a_door_is_open_while_its_gauge_is_full_enough() {
        let mut a = arena();
        let blue = Input { fire: [true, false], ..RED };
        assert_eq!(when(&mut a, blue, |e| e.opened), None, "blue feeds nothing");
        let mut a = arena();
        let filled = when(&mut a, RED, |e| e.opened).expect("red does");
        println!("over its mark after {:.1} s", filled as f32 / 180.0);
        assert!((180..180 * 8).contains(&filled), "{filled}");
        assert!(a.structures()[1].is_open() && a.held_open(1).is_some());
        (0..900).for_each(|_| assert!(a.step(RED).shut.is_empty()));
        assert!(a.structures()[0].charge() > 0.95, "full");
        let shuts = when(&mut a, Input::default(), |e| e.shut).expect("it empties");
        println!("shuts after {:.1} s", shuts as f32 / 180.0);
        assert!((180 * 3..180 * 6).contains(&shuts), "{shuts}");
        assert!(a.is_wall(95, 150) && !a.fits(96.0, 150.0), "shut again");
        assert!(when(&mut a, RED, |e| e.opened).is_some() && a.fits(96.0, 150.0), "every time");
    }

    #[test]
    fn once_one_is_in_the_door_it_stays_open() {
        let mut a = arena();
        when(&mut a, RED, |e| e.opened).expect("it opens");
        a.move_player_to((106.0, 150.0));
        let left = Input { move_dir: (-1.0, 0.0), ..Input::default() };
        (0..20).for_each(|_| drop(a.step(left)));
        assert!(a.held_open(1).is_none() && !a.structures()[0].is_gauge());
        (0..180 * 10).for_each(|_| assert!(a.step(Input::default()).shut.is_empty()));
        assert!(a.structures()[1].is_open());
    }

    #[test]
    fn a_bomb_fills_it() {
        let mut a = arena();
        a.step(Input { bomb: true, ..Input::default() });
        assert!(when(&mut a, Input::default(), |e| e.opened).is_some_and(|t| t < 400));
    }
}
