// SPDX-License-Identifier: GPL-3.0-or-later
//! Eyes in the walls: one opens for a while, and what it looks at is struck a moment
//! after, but behind a wall. Its iris can only be hurt while it is open.

use super::winds::to_the_wall;
use super::{Arena, Events, Strike, Zone};
use crate::footprint::Side;
use crate::structure::{Rect, Shield, Structure, outward};
use crate::tuning::{EYE_LOOKS, EYE_OPEN, EYE_SHUT, EYE_STRENGTH, EYE_STRIKES, SHOT_LEVELS};

/// An eye of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Its room, without the walls: it only sees who is there.
    pub room: Rect,
    /// Its iris, by number, and the way it looks.
    pub iris: usize,
    pub looks: Side,
    /// The lock it keeps shut until it is broken.
    pub lock: usize,
}

impl Eye {
    /// The iris of one that is shut at first.
    pub fn iris(rect: Rect) -> Structure {
        let iris = Structure::breakable(rect, SHOT_LEVELS[2]);
        let strength = EYE_STRENGTH * iris.strength().expect("it can be broken");
        iris.with_strength(strength).with_shield(Shield { moving: EYE_OPEN, resting: EYE_SHUT }, EYE_OPEN)
    }
}

impl Arena {
    /// The eyes: the way each looks, and whether it is open.
    pub fn eyes(&self) -> impl Iterator<Item = (&Structure, Side, bool)> + '_ {
        let standing = self.eyes.iter().map(|&(e, _)| (&self.structures[e.iris], e.looks));
        standing.filter(|(s, _)| !s.is_broken()).map(|(s, looks)| (s, looks, !s.is_shielded()))
    }

    pub(super) fn run_eyes(&mut self, events: &mut Events) {
        for k in 0..self.eyes.len() {
            let (eye, was_open) = self.eyes[k];
            let iris = &self.structures[eye.iris];
            if iris.is_broken() {
                self.open_doors(eye.lock, events);
                continue;
            }
            let open = !iris.is_shielded();
            self.eyes[k].1 = open;
            if open && !was_open && self.is_in(eye.room) {
                let ((x0, y0, x1, y1), (ux, uy)) = (iris.bounds(), outward(eye.looks));
                let (x, y) = iris.center();
                // From its face, a cell out of it, to the wall.
                let out = ((x1 - x0) as f32 * ux.abs() + (y1 - y0) as f32 * uy.abs()) / 2.0 + 1.0;
                let from = (x + out * ux, y + out * uy);
                let far = to_the_wall(eye.room, from, (ux, uy));
                let to = (from.0 + far * ux, from.1 + far * uy);
                self.call_a_look(Zone::Lane { from, to, half: EYE_LOOKS }, EYE_STRIKES);
            }
        }
    }

    /// How far a strike reaches, by strips along its lane: walls stop a look. Nothing for
    /// one they do not stop.
    pub fn lit_by(&self, strike: &Strike) -> Vec<Zone> {
        let (true, Zone::Lane { from, to, half }) = (strike.is_a_look(), strike.zone) else { return Vec::new() };
        let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let at = |far: f32, aside: f32| (from.0 + far * ux - aside * uy, from.1 + far * uy + aside * ux);
        // A cell wide each, as walls are drawn by cells; those that go as far, in one.
        let mut strips: Vec<(f32, f32, usize)> = Vec::new();
        for k in 0..(2.0 * half) as usize {
            let start = k as f32 - half;
            let far = (0..long as usize).take_while(|&f| !self.stops_a_look(at(f as f32 + 0.5, start + 0.5))).count();
            match strips.last_mut() {
                Some((_, end, as_far)) if *as_far == far => *end = start + 1.0,
                _ => strips.push((start, start + 1.0, far)),
            }
        }
        let zone = |(start, end, far): (f32, f32, usize)| {
            let middle = (start + end) / 2.0;
            Zone::Lane { from: at(0.0, middle), to: at(far as f32, middle), half: (end - start) / 2.0 }
        };
        strips.into_iter().filter(|s| s.2 > 0).map(zone).collect()
    }

    /// Whether a wall is between an eye and a point of the lane it looks at.
    pub(super) fn is_out_of_sight(&self, zone: Zone, (x, y): (f32, f32)) -> bool {
        let Zone::Lane { from, to, .. } = zone else { return false };
        let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let far = (x - from.0) * ux + (y - from.1) * uy;
        (0..far.max(0.0) as usize).any(|back| self.stops_a_look((x - back as f32 * ux, y - back as f32 * uy)))
    }

    /// Off the map, or in a wall. Enemies do not hide anyone.
    fn stops_a_look(&self, (x, y): (f32, f32)) -> bool {
        let inside = x >= 0.0 && y >= 0.0 && x < self.width as f32 && y < self.height as f32;
        let (x, y) = (x as usize, y as usize);
        let wall = |s: &Structure| !s.is_enemy() && !s.is_broken() && s.covers_any((x, y, x + 1, y + 1));
        !inside || (self.is_wall(x, y) && self.structures.iter().any(|s| s.stops_waves() && wall(s)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::footprint::Footprint;
    use crate::map::Map;

    /// An eye in the middle of the top wall, that looks down; a low wall under it, on the
    /// left; a door.
    fn arena(at: (f32, f32)) -> Arena {
        let rock = |(x0, y0, x1, y1)| Structure::bedrock_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0));
        let mut all: Vec<Structure> =
            [(0, 0, 256, 20), (0, 176, 256, 196), (0, 20, 20, 176), (236, 20, 240, 176)].map(rock).into();
        all.push(Eye::iris((113, 20, 143, 38)));
        all.push(Structure::scenery((90, 80, 112, 90)));
        all.push(Structure::door((240, 80, 250, 104), 3));
        let mut map = Map::one_screen(at, all);
        map.eyes = vec![Eye { room: (20, 20, 236, 176), iris: 4, looks: Side::Bottom, lock: 3 }];
        Arena::from_map(&map)
    }

    fn hits(at: (f32, f32)) -> usize {
        let mut a = arena(at);
        (0..1500).filter(|_| a.step(Input::default()).hit).count()
    }

    #[test]
    fn it_strikes_what_it_looks_at_but_behind_a_wall() {
        assert!(hits((128.0, 130.0)) > 0, "in the open: thrown out of the lane");
        assert_eq!(hits((101.0, 130.0)), 0, "behind the low wall");
        assert_eq!(hits((200.0, 130.0)), 0, "aside");
        let mut a = arena((200.0, 130.0));
        while a.strikes().is_empty() {
            a.step(Input::default());
        }
        let lanes = a.lit_by(&a.strikes()[0]).into_iter();
        let strips: Vec<_> =
            lanes.map(|z| if let Zone::Lane { from, to, half } = z { (from, to, half) } else { panic!() }).collect();
        let ends = |x: f32| strips.iter().find(|s| (s.0.0 - x).abs() < s.2).expect("a strip there").1.1;
        // To the very side of the low wall, that ends at 112.
        assert!(ends(111.5) < 82.0 && ends(112.5) > 170.0, "{} {}", ends(111.5), ends(112.5));
        assert!((78.0..=81.0).contains(&ends(101.0)) && ends(128.0) > 170.0, "{} {}", ends(101.0), ends(128.0));
    }

    #[test]
    fn it_can_only_be_hurt_while_it_is_open_and_its_door_opens_with_its_end() {
        let mut a = arena((128.0, 76.0));
        a.add_hull(20);
        let fire = Input { fire: [false, true], aim: (0.0, -1.0), ..Input::default() };
        let (mut before, mut openings, mut was_open) = (0.0, 0, false);
        for t in 0..180 * 60 {
            let opened = a.step(fire).opened;
            let Some((iris, _, open)) = a.eyes().next() else {
                println!("broken after {:.1} s, {openings} openings", t as f32 / 180.0);
                assert!(opened == [6] || (0..3).any(|_| a.step(fire).opened == [6]));
                assert!((2..=8).contains(&openings), "{openings}");
                return;
            };
            assert!(open || iris.damage() <= before + 1e-6, "hurt while it is shut");
            openings += (open && !was_open) as u32;
            (before, was_open) = (iris.damage(), open);
        }
        panic!("never broken: {before}");
    }

    #[test]
    fn it_does_not_look_while_nobody_is_there() {
        let mut a = arena((128.0, 110.0));
        a.eyes[0].0.room = (20, 20, 30, 30);
        assert!((0..1500).all(|_| (a.step(Input::default()), a.strikes().is_empty()).1));
    }
}
