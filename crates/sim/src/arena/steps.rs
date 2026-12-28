// SPDX-License-Identifier: GPL-3.0-or-later
//! Steps, and half masks. A step holds its door open for as long as somebody stands on it: the
//! ship, or the late one (`late.rs`). A half mask is a trigger that only remembers for a moment:
//! its door waits for all of them at once. What two of them opened together stays open. A step for
//! no door is the brake of the small trains of its room.

use super::{Arena, Events};
use crate::map::Keeper;
use crate::structure::Rect;
use crate::tuning::STEP_RISES;

/// A step of the map: flat on the ground, one flies over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its cells.
    pub at: Rect,
    /// The lock it holds open.
    pub lock: usize,
}

/// A step in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stepped {
    step: Step,
    /// The tick it comes up again at, with nobody on it.
    down_until: u64,
    /// Its door is open for good.
    passed: bool,
}

impl Stepped {
    pub(super) fn new(step: Step) -> Self {
        Self { step, down_until: 0, passed: false }
    }
}

impl Arena {
    /// The steps, and whether each is down.
    pub fn steps(&self) -> impl Iterator<Item = (Step, bool)> + '_ {
        (0..self.steps.len()).map(|k| (self.steps[k].step, self.is_down(k)))
    }

    /// How many marks a step bears: one for the first lock of its room that has some, and so on.
    pub fn marks_of(&self, k: usize) -> usize {
        let Step { room, lock, .. } = self.steps[k].step;
        let mut locks: Vec<usize> = self.steps.iter().filter(|s| s.step.room == room).map(|s| s.step.lock).collect();
        locks.sort_unstable();
        locks.dedup();
        locks.iter().position(|&l| l == lock).map_or(1, |p| p + 1)
    }

    fn is_down(&self, k: usize) -> bool {
        self.tick < self.steps[k].down_until
    }

    /// Whether a step does all it is asked.
    pub(super) fn holds_its_door(&self, k: usize) -> bool {
        self.steps[k].passed || self.is_down(k)
    }

    /// Lays steps for no door in this room, each its middle so far from that of the room.
    pub(crate) fn lay_the_brakes(&mut self, room: Rect, places: &[(f32, f32)]) {
        const HALF: f32 = 10.0;
        let (cx, cy) = crate::structure::middle(room);
        for (k, &(x, y)) in places.iter().enumerate() {
            let side = |v: f32| (v.max(0.0)) as usize;
            let at = (side(cx + x - HALF), side(cy + y - HALF), side(cx + x + HALF), side(cy + y + HALF));
            // A lock of its own each: two at once hold nothing for good.
            self.steps.push(Stepped::new(Step { room, at, lock: usize::MAX - 1 - k }));
        }
    }

    /// Whether somebody stands on a brake of the room of the boss, and whether that is the ship.
    pub(crate) fn on_the_brakes(&self) -> (bool, bool) {
        let Some(room) = self.lair_room() else { return (false, false) };
        let (x, y) = (self.player.x, self.player.y);
        let under = |r: Rect| (r.0 as f32..r.2 as f32).contains(&x) && (r.1 as f32..r.3 as f32).contains(&y);
        let here = || (0..self.steps.len()).filter(|&k| self.steps[k].step.room == room);
        (here().any(|k| self.is_down(k)), here().any(|k| under(self.steps[k].step.at)))
    }

    /// Whether somebody stands on a step for no door of this room: the brake of its trains.
    pub(super) fn is_braked(&self, room: Rect) -> bool {
        let brakes = |s: Step| s.room == room && !self.structures.iter().any(|d| d.door_lock() == Some(s.lock));
        (0..self.steps.len()).any(|k| self.is_down(k) && brakes(self.steps[k].step))
    }

    /// Where a step is.
    pub(super) fn place_of_step(&self, k: usize) -> (f32, f32) {
        crate::structure::middle(self.steps[k].step.at)
    }

    pub(super) fn run_steps(&mut self, tick: u64, events: &mut Events) {
        let ship = (self.player.x, self.player.y);
        let late = self.late_at();
        for k in 0..self.steps.len() {
            let Step { at: (x0, y0, x1, y1), lock, .. } = self.steps[k].step;
            let on_it = |(x, y): (f32, f32)| (x0 as f32..x1 as f32).contains(&x) && (y0 as f32..y1 as f32).contains(&y);
            let was = self.is_down(k);
            if on_it(ship) || late.is_some_and(on_it) {
                self.steps[k].down_until = tick + 1 + STEP_RISES;
            }
            if self.is_down(k) != was && !self.steps[k].passed {
                events.stepped.push((k, !was));
            }
            if self.steps[k].passed {
                continue;
            }
            if self.lock(lock).all(|(_, on)| on) {
                self.open_doors(lock, events);
                // Two at once: nobody has to hold them any longer.
                if self.steps.iter().filter(|s| s.step.lock == lock).count() > 1 {
                    self.let_the_steps_be(lock);
                }
            }
            if self.keep_the_doors(lock, events) {
                self.let_the_steps_be(lock);
            }
        }
    }

    /// Nobody has to stand on any of them any longer: their doors are open for good.
    pub(super) fn let_all_steps_be(&mut self) {
        self.steps.iter_mut().for_each(|s| s.passed = true);
    }

    fn let_the_steps_be(&mut self, lock: usize) {
        self.steps.iter_mut().filter(|s| s.step.lock == lock).for_each(|s| s.passed = true);
    }

    /// Half masks forget, unless all of a door laugh at once: those are on for good.
    pub(super) fn run_the_half_masks(&mut self, tick: u64) {
        for i in 0..self.structures.len() {
            let Some(lock) = self.structures[i].as_trigger().filter(|t| t.half && !t.kept).map(|t| t.lock) else {
                continue;
            };
            if self.structures[i].is_on() && self.lock(lock).all(|(_, on)| on) {
                let halves = self.keepers.iter().filter(|(l, _)| *l == lock).filter_map(|(_, keeper)| match keeper {
                    Keeper::Trigger(t) => Some(*t),
                    _ => None,
                });
                for t in halves.collect::<Vec<_>>() {
                    self.structures[t].seal(tick);
                }
            } else {
                self.structures[i].forgets();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Input, Unit};
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::{LATE_BY, SHOT_LEVELS};

    const NOTHING: Input =
        Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (0.0, 0.0), bomb: false, action: false };
    const RIGHT: Input = Input { move_dir: (1.0, 0.0), ..NOTHING };
    const ROOM: Rect = (0, 0, 480, 300);

    /// The ship on a step, and a wall with a door in it, thirty blocks away; lamps, or none.
    fn arena(lamps: bool) -> Arena {
        let wall = [(300, 0, 312, 138), (300, 162, 312, 300)].map(Structure::scenery);
        let mut all = wall.to_vec();
        all.push(Structure::door((300, 138, 312, 162), 1));
        let mut map = Map::one_screen((112.0, 150.0), all);
        map.steps = vec![Step { room: ROOM, at: (100, 138, 124, 162), lock: 1 }];
        map.fairs = if lamps { vec![ROOM] } else { Vec::new() };
        Arena::from_map(&map)
    }

    fn holds(a: &mut Arena, input: Input, ticks: usize) {
        (0..ticks).for_each(|_| drop(a.step(input)));
    }

    #[test]
    fn a_step_holds_its_door_while_somebody_stands_on_it() {
        let mut a = arena(false);
        holds(&mut a, NOTHING, 2);
        assert!(a.structures()[2].is_open());
        holds(&mut a, RIGHT, 180 * 3);
        assert!(!a.structures()[2].is_open() && a.player().x < 300.0, "nobody is as quick: {}", a.player().x);
    }

    #[test]
    fn the_late_one_holds_the_door_for_the_ship() {
        let mut a = arena(true);
        holds(&mut a, NOTHING, 360);
        holds(&mut a, RIGHT, LATE_BY - 360);
        assert!(!a.structures()[2].is_open() && a.player().x > 290.0, "it waits before it");
        holds(&mut a, RIGHT, 180);
        assert!(a.player().x > 320.0, "through: {}", a.player().x);
        holds(&mut a, NOTHING, 2 * LATE_BY);
        assert!(a.structures()[2].is_open(), "for good, once somebody went through");
    }

    /// Two half masks, a blue one on the right of the ship and a red one on its left.
    fn masks() -> Arena {
        let mask = |rect, color| Structure::half_mask(rect, color, 1);
        let two = [mask((180, 138, 204, 162), SHOT_LEVELS[0]), mask((20, 138, 44, 162), SHOT_LEVELS[2])];
        let all = two.into_iter().chain([Structure::door((300, 138, 312, 162), 1)]).collect();
        Arena::from_map(&Map::one_screen((112.0, 150.0), all))
    }

    #[test]
    fn a_half_mask_forgets_and_two_at_once_do_not() {
        let blue = Input { fire: [true, false], aim: (1.0, 0.0), ..NOTHING };
        let red = Input { fire: [false, true], aim: (-1.0, 0.0), ..NOTHING };
        let is_on = |a: &Arena, i: usize| a.structures()[i].is_on();
        let mut a = masks();
        holds(&mut a, blue, 1080);
        assert!(is_on(&a, 0), "for as long as it is fired at");
        let forgot = (0..720).find(|_| (a.step(NOTHING), !is_on(&a, 0)).1);
        println!("it forgets {forgot:?} ticks after the last shot");
        assert!(forgot.is_some_and(|t| t < 220) && !a.structures()[2].is_open());
        // By turns, red has not enough; both at once: on for good.
        let mut a = masks();
        (0..1440).for_each(|t| drop(a.step(if t / 60 % 2 == 0 { blue } else { red })));
        assert!(!a.structures()[2].is_open());
        let other = Unit { aim: (-1.0, 0.0), ..*a.player() };
        for t in 0..540 {
            a.step(blue);
            if t % 88 == 0 {
                a.shoot(other, 1, false);
            }
        }
        assert!(a.structures()[2].is_open());
        holds(&mut a, NOTHING, 720);
        assert!(is_on(&a, 0) && is_on(&a, 1) && a.structures()[2].is_open());
    }
}
