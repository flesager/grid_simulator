// SPDX-License-Identifier: GPL-3.0-or-later
//! Small moths: one sits in a doorway, and nothing hurts it. It flies to the last wave it
//! felt, wherever a shot landed, and to a lamp above all; then it comes back. Whoever is
//! in the doorway by then has seen the last of it. One that sleeps only wakes for a lamp.

use super::Arena;
use crate::structure::{Rect, rects_overlap};
use crate::tuning::{MOTH_FEELS, MOTH_FLIES, MOTH_STAYS, MOTH_STAYS_BY_A_LAMP};

/// How far from the player a wave is no longer the start of a shot; how far from its
/// doorway one has to be for it to leave, and from where it is to go on; in cells.
const FROM_THE_SHIP: f32 = 60.0;
const WORTH_IT: f32 = 100.0;
const ELSEWHERE: f32 = 45.0;
/// So many ticks between two times it listens.
const LISTENS_EVERY: u64 = 6;

/// A moth of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Moth {
    /// Its room, without the walls: it feels what happens there.
    pub room: Rect,
    /// What it is as it sits, by number: it fills its doorway.
    pub body: usize,
    /// The lamps of its room, triggers that open nothing.
    pub lamps: Vec<usize>,
    /// Whether it sleeps there: no wave draws it, only a lamp wakes it.
    pub sleeps: bool,
}

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flight {
    Sits,
    /// To that place.
    Goes((f32, f32)),
    /// There, until some tick.
    Stays(u64),
    ComesBack,
    /// Someone went through: it does not sit any more.
    Gone,
}

/// A moth in the arena.
#[derive(Clone, Debug)]
pub(super) struct Flying {
    moth: Moth,
    at: (f32, f32),
    does: Flight,
}

impl Arena {
    /// The moths, where each is, and what it does.
    pub fn moths(&self) -> impl Iterator<Item = (&Moth, (f32, f32), Flight)> + '_ {
        self.moths.iter().map(|m| (&m.moth, m.at, m.does))
    }

    /// The lamps of the moths' rooms that are lit, by number.
    pub fn small_lamps(&self) -> impl Iterator<Item = usize> + '_ {
        self.moths.iter().flat_map(|m| m.moth.lamps.iter().copied()).filter(|&l| self.structures[l].is_on())
    }

    pub(super) fn add_moths(&mut self, moths: &[Moth]) {
        for moth in moths {
            let at = self.structures[moth.body].center();
            self.moths.push(Flying { moth: moth.clone(), at, does: Flight::Sits });
        }
    }

    /// They all act for one tick.
    pub(super) fn run_moths(&mut self, tick: u64) {
        for k in 0..self.moths.len() {
            let Flying { moth: Moth { room, body, lamps, sleeps }, at, does } = self.moths[k].clone();
            let home = self.structures[body].center();
            let away = !matches!(does, Flight::Sits | Flight::Gone);
            if away && rects_overlap(self.structures[body].bounds(), self.player_cells()) {
                self.structures[body].fall();
                self.moths[k].does = Flight::Gone;
                continue;
            }
            let lamp = lamps.iter().copied().find(|&l| self.structures[l].is_on());
            let far = |(x, y): (f32, f32), to: (f32, f32)| (to.0 - x).hypot(to.1 - y);
            // What draws it now.
            let drawn = match lamp {
                Some(l) => Some(self.structures[l].center()),
                None if !sleeps && tick.is_multiple_of(LISTENS_EVERY) && self.is_in(room) => {
                    self.strongest_wave_in(room, FROM_THE_SHIP, MOTH_FEELS).filter(|&p| far(home, p) > WORTH_IT)
                }
                None => None,
            };
            let does = match (does, drawn) {
                (Flight::Gone, _) => Flight::Gone,
                (Flight::Stays(until), Some(p)) if tick < until && far(at, p) < ELSEWHERE => Flight::Stays(until),
                (Flight::Stays(until), Some(_)) if lamp.is_some() && tick >= until => {
                    // Its lamp goes out as it leaves.
                    lamps.iter().for_each(|&l| self.structures[l].switch_off());
                    Flight::ComesBack
                }
                (_, Some(p)) => Flight::Goes(p),
                (Flight::Stays(until), None) if tick >= until => Flight::ComesBack,
                (does, None) => does,
            };
            let to = match does {
                Flight::Goes(to) => to,
                Flight::ComesBack => home,
                // Round and round, for nobody.
                Flight::Gone => lamps.first().map_or(at, |&l| {
                    let (sin, cos) = (tick as f32 * 0.03).sin_cos();
                    let (x, y) = self.structures[l].center();
                    (x + 24.0 * cos, y + 24.0 * sin)
                }),
                Flight::Sits | Flight::Stays(_) => at,
            };
            let left = far(at, to);
            let step = MOTH_FLIES.min(left) / left.max(1e-3);
            let at = (at.0 + step * (to.0 - at.0), at.1 + step * (to.1 - at.1));
            let there = left <= MOTH_FLIES;
            let does = match does {
                Flight::Goes(_) if there => {
                    Flight::Stays(tick + if lamp.is_some() { MOTH_STAYS_BY_A_LAMP } else { MOTH_STAYS })
                }
                Flight::ComesBack if there && self.has_room_but_for_itself(body) => Flight::Sits,
                does => does,
            };
            self.settle(body, does == Flight::Sits);
            (self.moths[k].at, self.moths[k].does) = (at, does);
        }
    }

    /// Whether nobody is where a moth sits.
    fn has_room_but_for_itself(&self, body: usize) -> bool {
        let others = self.structures.iter().enumerate().filter(|&(i, s)| i != body && !s.is_broken());
        !others.into_iter().any(|(_, s)| s.overlaps(&self.structures[body]))
    }

    /// Puts a moth in its doorway, or takes it out.
    fn settle(&mut self, body: usize, sits: bool) {
        if self.structures[body].is_broken() || self.structures[body].is_aloft() != sits {
            return;
        }
        if sits {
            self.structures[body].lift(false);
            self.fill_cells(body);
        } else {
            self.clear_cells(body);
            self.structures[body].lift(true);
        }
    }

    /// The player is elsewhere: they are all back in their doorways, but those that are
    /// gone.
    pub(super) fn call_the_moths_back(&mut self) {
        for k in 0..self.moths.len() {
            if self.moths[k].does == Flight::Gone {
                continue;
            }
            let body = self.moths[k].moth.body;
            self.moths[k].moth.lamps.clone().into_iter().for_each(|l| self.structures[l].switch_off());
            (self.moths[k].at, self.moths[k].does) = (self.structures[body].center(), Flight::Sits);
            self.settle(body, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::footprint::Footprint;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::SHOT_LEVELS;

    const ROOM: Rect = (20, 20, 236, 176);
    /// The way out, and what is beyond.
    const BEYOND: (f32, f32) = (250.0, 98.0);

    /// A room whose way out, on its right, is a moth's; a red lamp in its left corner.
    fn arena() -> Arena {
        let rock = |(x0, y0, x1, y1)| Structure::bedrock_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0));
        let mut all: Vec<Structure> =
            [(0, 0, 300, 20), (0, 176, 300, 196), (0, 20, 20, 176), (236, 20, 300, 86), (236, 110, 300, 176)]
                .map(rock)
                .into();
        all.push(Structure::moth((224, 86, 236, 110)));
        all.push(Structure::trigger((30, 30, 48, 48), SHOT_LEVELS[2], 0));
        let mut map = Map::one_screen((150.0, 98.0), all);
        map.moths = vec![Moth { room: ROOM, body: 5, lamps: vec![6], sleeps: false }];
        Arena::from_map(&map)
    }

    fn does(a: &Arena) -> Flight {
        a.moths().next().unwrap().2
    }

    #[test]
    fn it_goes_where_a_shot_lands_then_comes_back() {
        let mut a = arena();
        assert!(a.is_wall(230, 98), "it is in the way");
        let left = Input { fire: [true, false], aim: (-1.0, 0.0), ..Input::default() };
        (0..180).for_each(|_| drop(a.step(left)));
        assert!(!a.is_wall(230, 98) && a.moths().next().unwrap().1.0 < 200.0, "{:?}", does(&a));
        (0..360).for_each(|_| drop(a.step(left)));
        assert!(a.moths().next().unwrap().1.0 < 110.0, "by the shots: {:?}", a.moths().next());
        let back = (0..1200).find(|_| {
            a.step(Input::default());
            does(&a) == Flight::Sits
        });
        println!("back after {:?} s", back.map(|t| t as f32 / 180.0));
        assert!(back.is_some_and(|t| t > 180) && a.is_wall(230, 98));
    }

    #[test]
    fn nothing_moves_it_in_silence_nor_a_shot_that_ends_by_it() {
        let mut a = arena();
        (0..720).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(does(&a), Flight::Sits);
        a.move_player_to((190.0, 98.0));
        // One burst, into the corner beside it.
        a.step(Input { fire: [true, false], aim: (1.0, -1.6), ..Input::default() });
        assert!((0..200).all(|_| (a.step(Input::default()), does(&a)).1 == Flight::Sits), "{:?}", does(&a));
    }

    #[test]
    fn it_stays_longer_by_a_lamp_that_goes_out_as_it_leaves() {
        let mut a = arena();
        a.light(6);
        let (mut stayed, mut lit) = (0, 0);
        for _ in 0..2400 {
            a.step(Input::default());
            stayed += matches!(does(&a), Flight::Stays(_)) as u64;
            lit += a.structures()[6].is_on() as u64;
        }
        assert!(stayed >= MOTH_STAYS_BY_A_LAMP && lit > stayed && lit < 2000, "{stayed} {lit}");
        assert_eq!(does(&a), Flight::Sits);
    }

    #[test]
    fn whoever_is_through_does_not_see_it_again() {
        let mut a = arena();
        a.light(6);
        (0..200).for_each(|_| drop(a.step(Input::default())));
        let right = Input { move_dir: (1.0, 0.0), ..Input::default() };
        (0..200).for_each(|_| drop(a.step(right)));
        assert!(a.player().x > BEYOND.0 && does(&a) == Flight::Gone, "{:?} {}", does(&a), a.player().x);
        (0..2000).for_each(|_| drop(a.step(Input::default())));
        assert!(a.fits(230.0, 98.0), "it does not shut the way back");
        a.put_player((150.0, 98.0));
        assert!(a.fits(230.0, 98.0));
    }

    #[test]
    fn it_sits_again_when_the_player_falls() {
        let mut a = arena();
        a.light(6);
        (0..200).for_each(|_| drop(a.step(Input::default())));
        assert!(a.fits(230.0, 98.0));
        a.put_player((150.0, 98.0));
        assert!(!a.fits(230.0, 98.0) && does(&a) == Flight::Sits && !a.structures()[6].is_on());
    }
}
