// SPDX-License-Identifier: GPL-3.0-or-later
//! The great glass: a mirror across a room, and beyond it one's image, that does at once, the other way
//! round, all that one does, and fires there (a charge let go is not done again). The ship does not go through, waves come back from it.
//! Cracked, it is late as well, by as much as the late one (`late.rs`): no lamp is needed.

use super::{Arena, Events, Unit};
use crate::structure::Rect;
use crate::tuning::{LATE_BY, LATE_OUT};
use std::collections::VecDeque;

/// A great glass of the map: its cells are among the structures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    /// The whole room, on both sides of it.
    pub room: Rect,
    /// Where it is: down the map if it lies across it, across the map if it stands.
    pub line: f32,
    pub lies: bool,
}

impl Glass {
    /// The same point, beyond it.
    fn beyond(&self, (x, y): (f32, f32)) -> (f32, f32) {
        if self.lies { (x, 2.0 * self.line - y) } else { (2.0 * self.line - x, y) }
    }
}

/// The glasses of the map, and one's image.
#[derive(Clone, Debug, Default)]
pub(super) struct Images {
    pub(super) glasses: Vec<Glass>,
    /// Whether that of the boss is cracked.
    cracked: bool,
    /// While it is, what the ship did, the oldest first: where it was, and which cannons fired.
    track: VecDeque<(Unit, [bool; 2])>,
    out_until: u64,
}

impl Images {
    pub(super) fn new(glasses: &[Glass]) -> Self {
        Self { glasses: glasses.to_vec(), ..Self::default() }
    }

    pub(super) fn forget(&mut self) {
        (self.cracked, self.out_until) = (false, 0);
        self.track.clear();
    }
}

impl Arena {
    /// One more glass across a room.
    pub(crate) fn hang_a_glass(&mut self, glass: Glass) {
        self.images.glasses.push(glass);
    }

    /// The glass of the boss is cracked, or whole: one's image there is late, or not.
    pub(crate) fn crack_the_glass(&mut self, cracked: bool) {
        if cracked != self.images.cracked {
            self.images.track.clear();
        }
        self.images.cracked = cracked;
    }

    /// Whether it is.
    pub fn is_the_glass_cracked(&self) -> bool {
        self.images.cracked
    }

    /// The great glass of the room one is in.
    pub fn glass_here(&self) -> Option<Glass> {
        self.images.glasses.iter().copied().find(|g| self.is_in(g.room))
    }

    /// One's image, where it is and aiming as it does; and whether a blow put it out. None where it
    /// would be out of its room.
    pub fn image(&self) -> Option<(Unit, bool)> {
        let glass = self.glass_here()?;
        let of = if self.images.cracked { self.did_long_ago()?.0 } else { self.player };
        self.image_of(glass, of).map(|image| (image, self.tick < self.images.out_until))
    }

    /// What it does now behind a cracked glass: `None` until there is enough to do again.
    fn did_long_ago(&self) -> Option<(Unit, [bool; 2])> {
        self.images.track.front().copied().filter(|_| self.images.track.len() > LATE_BY)
    }

    fn image_of(&self, glass: Glass, ship: Unit) -> Option<Unit> {
        let (x, y) = glass.beyond((ship.x, ship.y));
        let aim = if glass.lies { (ship.aim.0, -ship.aim.1) } else { (-ship.aim.0, ship.aim.1) };
        let (x0, y0, x1, y1) = glass.room;
        let inside = (x0 as f32..x1 as f32).contains(&x) && (y0 as f32..y1 as f32).contains(&y);
        inside.then_some(Unit { x, y, aim, ..ship })
    }

    /// Where it is, if there is one for others to see.
    pub(super) fn image_at(&self) -> Option<(f32, f32)> {
        self.image().filter(|i| !i.1).map(|(i, _)| (i.x, i.y))
    }

    pub(super) fn put_out_the_image(&mut self) {
        self.images.out_until = self.tick + LATE_OUT;
    }

    /// Its shots, as the ship fires, or as the late one does if the glass is cracked: from within rock,
    /// a shot is lost.
    pub(super) fn run_the_image(&mut self, events: &mut Events) {
        let now = [0, 1].map(|c| events.fired.iter().any(|s| s.cannon == c));
        if self.images.cracked {
            self.images.track.push_back((self.player, now));
            if self.images.track.len() > LATE_BY + 1 {
                self.images.track.pop_front();
            }
        }
        let Some((image, false)) = self.image() else { return };
        if !self.is_open(image.x, image.y) {
            return;
        }
        let fired = if self.images.cracked { self.did_long_ago().map_or([false; 2], |d| d.1) } else { now };
        for cannon in (0..2).filter(|&c| fired[c]) {
            let shot = self.shoot(image, cannon, false);
            events.fired_beyond.push(shot);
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

    const ROOM: Rect = (0, 0, 480, 300);

    /// The ship below a glass across the room; a blue button above it.
    fn arena() -> Arena {
        let glass = Structure::mirror_shaped((0, 147), crate::footprint::Footprint::rect(480, 6));
        let button = Structure::trigger((288, 60, 312, 84), SHOT_LEVELS[0], 1);
        let mut map = Map::one_screen((300.0, 250.0), vec![glass, button]);
        map.glasses = vec![Glass { room: ROOM, line: 150.0, lies: true }];
        Arena::from_map(&map)
    }

    #[test]
    fn ones_image_fires_beyond_the_glass() {
        let blue = |y: f32| Input { fire: [true, false], aim: (0.0, y), ..Input::default() };
        // Straight at the glass, with nobody beyond: everything comes back.
        let mut a = arena();
        a.images.glasses.clear();
        assert!((0..720).all(|_| a.step(blue(-1.0)).triggered.is_empty()));
        // One's back to the glass, the image has its own to it, and faces the button.
        let mut a = arena();
        let image = a.image().expect("an image").0;
        assert_eq!((image.x, image.y), (300.0, 50.0));
        a.move_player_to((300.0, 180.0));
        assert!((0..360).any(|_| !a.step(blue(1.0)).triggered.is_empty()), "the image fires at it");
    }

    #[test]
    fn a_blow_puts_it_out_for_a_while() {
        let mut a = arena();
        a.put_out_the_image();
        let blue = Input { fire: [true, false], aim: (0.0, 1.0), ..Input::default() };
        let quiet = (0..720).take_while(|_| a.step(blue).fired_beyond.is_empty()).count() as u64;
        assert!((LATE_OUT - 1..LATE_OUT + 31).contains(&quiet), "{quiet}");
    }

    #[test]
    fn beyond_a_cracked_glass_it_is_late() {
        let mut a = arena();
        a.crack_the_glass(true);
        let blue = Input { fire: [true, false], aim: (0.0, 1.0), ..Input::default() };
        let quiet = (0..2 * LATE_BY).take_while(|_| a.step(blue).fired_beyond.is_empty()).count();
        assert_eq!(quiet, LATE_BY, "as late as the late one");
    }
}
