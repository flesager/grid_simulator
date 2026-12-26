// SPDX-License-Identifier: GPL-3.0-or-later
//! Lanterns: lamps on the water. Their light hurts nothing and fills nothing: it only draws
//! the color of the waves that cross it toward its own, blue past a red one is green.

use super::Arena;
use super::medium::Glow;
use crate::path_gen::BLOCK;
use crate::structure::{Rect, Structure};
use std::collections::VecDeque;

/// A lantern of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lantern {
    /// Its room, without the walls: it only shines there, for who is in it.
    pub room: Rect,
    /// Where it floats, in map cells.
    pub at: (f32, f32),
    /// The wavelength of its light.
    pub color: f32,
    /// The lock it is lit with: none for one that always is.
    pub lock: Option<usize>,
}

/// A lantern in the arena, and what it lights.
#[derive(Clone, Debug)]
pub(super) struct Shining {
    lantern: Lantern,
    glow: Glow,
}

impl Arena {
    /// The lanterns, and whether each is lit.
    pub fn lanterns(&self) -> impl Iterator<Item = (&Lantern, bool)> + '_ {
        self.lanterns.iter().map(|l| (&l.lantern, self.burns(&l.lantern)))
    }

    /// How strong the light of the lanterns that shine now is at a map cell, for each: its color,
    /// and as the height of a wave.
    pub fn light_at(&self, x: usize, y: usize) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.glows().map(move |glow| (glow.color, glow.at_cell(x, y)))
    }

    fn burns(&self, lantern: &Lantern) -> bool {
        lantern.lock.is_none_or(|lock| self.lock(lock).all(|(_, on)| on))
    }

    fn glows(&self) -> impl Iterator<Item = &Glow> + '_ {
        self.shining().map(|l| &l.glow).chain(&self.his_light)
    }

    fn shining(&self) -> impl Iterator<Item = &Shining> + '_ {
        self.lanterns.iter().filter(|l| self.is_in(l.lantern.room) && self.burns(&l.lantern))
    }

    pub(super) fn add_lanterns(&mut self, lanterns: &[Lantern]) {
        let shine = |&lantern: &Lantern| Shining { lantern, glow: self.glow_of(&lantern) };
        self.lanterns = lanterns.iter().map(shine).collect();
    }

    /// Its light goes round corners and between bars, as waves do, the fainter the longer its way.
    fn glow_of(&self, lantern: &Lantern) -> Glow {
        let (left, top, right, bottom) = lantern.room;
        let (across, down) = ((right - left).div_ceil(BLOCK), (bottom - top).div_ceil(BLOCK));
        let mut dark = vec![false; across * down];
        let stands = |s: &&Structure| s.is_plain_wall() || s.is_bedrock() || s.is_mirror();
        for wall in self.structures.iter().filter(stands) {
            for (row, column) in (0..down).flat_map(|r| (0..across).map(move |c| (r, c))) {
                let (x, y) = (left + column * BLOCK + BLOCK / 2, top + row * BLOCK + BLOCK / 2);
                dark[row * across + column] |= wall.covers_any((x, y, x + 1, y + 1));
            }
        }
        let block = |v: f32, from: usize| (v as usize).saturating_sub(from) / BLOCK;
        let start = (block(lantern.at.0, left), block(lantern.at.1, top));
        // The shortest way to each block, from one to its eight neighbours, but past no corner.
        let mut ways = vec![f32::INFINITY; across * down];
        let is_free = |c: usize, r: usize| c < across && r < down && !dark[r * across + c];
        let mut next = VecDeque::from([start]);
        if start.0 < across && start.1 < down {
            ways[start.1 * across + start.0] = 0.0;
        }
        while let Some((column, row)) = next.pop_front() {
            let here = ways[row * across + column];
            for (dx, dy) in (-1..=1isize).flat_map(|dy| (-1..=1isize).map(move |dx| (dx, dy))) {
                let (c, r) = (column.wrapping_add_signed(dx), row.wrapping_add_signed(dy));
                if !is_free(c, r) || !is_free(c, row) || !is_free(column, r) {
                    continue;
                }
                let way = here + (dx as f32).hypot(dy as f32) * BLOCK as f32;
                if way < ways[r * across + c] - 0.01 {
                    ways[r * across + c] = way;
                    next.push_back((c, r));
                }
            }
        }
        // Block by block a way is up to a twelfth longer than it is: no detour until then.
        let detour = |(k, &way): (usize, &f32)| {
            let (dx, dy) = ((k % across).abs_diff(start.0) as f32, (k / across).abs_diff(start.1) as f32);
            (way - 1.09 * dx.hypot(dy) * BLOCK as f32).max(0.0)
        };
        let detours = ways.iter().enumerate().map(detour).collect();
        Glow { at: lantern.at, color: lantern.color, from: (left, top), across, detours }
    }

    pub(super) fn run_lanterns(&mut self) {
        self.carry_the_light();
        let glows = self.glows().cloned().collect();
        self.medium.shine(glows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::SHOT_LEVELS;

    const ROOM: Rect = (6, 6, 474, 294);

    /// A trigger above the ship, and a lantern on its right, lit with lock 3.
    fn arena(trigger: f32, lantern: f32, lock: Option<usize>) -> Arena {
        let all = vec![Structure::trigger((138, 60, 162, 84), trigger, 2), Structure::door((20, 20, 26, 44), 2)];
        let mut map = Map::one_screen((150.0, 170.0), all);
        map.structures.push(Structure::trigger((400, 250, 424, 274), SHOT_LEVELS[0], 3));
        map.lanterns = vec![Lantern { room: ROOM, at: (216.0, 72.0), color: lantern, lock }];
        Arena::from_map(&map)
    }

    /// The seconds before the trigger goes on, these cannons held.
    fn goes_on(a: &mut Arena, fire: [bool; 2]) -> Option<f32> {
        let input = Input { fire, aim: (0.0, -1.0), ..Input::default() };
        (0..900).find(|_| a.step(input).triggered.contains(&0)).map(|t| t as f32 / 180.0)
    }

    #[test]
    fn blue_is_green_by_a_red_one_and_red_by_a_blue_one() {
        let [blue, green, red] = SHOT_LEVELS;
        for (lantern, fire) in [(red, [true, false]), (blue, [false, true])] {
            assert_eq!(goes_on(&mut arena(green, lantern, Some(3)), fire), None, "without its light");
            assert_eq!(goes_on(&mut arena(green, lantern, None), [false; 2]), None, "by itself");
            let took = goes_on(&mut arena(green, lantern, None), fire);
            println!("green by a lantern of {lantern}: {took:?} s");
            // Red is weaker, and what it makes with blue a little off green.
            assert!(took.is_some_and(|t| t < if fire[0] { 1.0 } else { 5.0 }), "{took:?}");
        }
    }

    #[test]
    fn it_takes_nothing_from_a_color_that_was_right() {
        for (color, fire) in [(SHOT_LEVELS[0], [true, false]), (SHOT_LEVELS[1], [true, true])] {
            let took = goes_on(&mut arena(color, SHOT_LEVELS[2], None), fire);
            assert!(took.is_some_and(|t| t < 3.0), "{color}: {took:?}");
        }
    }

    /// Whatever one fires, and wherever: nothing of its color takes more for its light.
    #[test]
    fn it_hurts_nothing_by_itself() {
        let red = SHOT_LEVELS[2];
        let harm = |lanterns: Vec<Lantern>| {
            let all = vec![Structure::breakable((120, 60, 144, 84), red), Structure::gauge((280, 60, 304, 84), red, 1)];
            let mut map = Map::one_screen((150.0, 170.0), all);
            map.lanterns = lanterns;
            let mut a = Arena::from_map(&map);
            // Away from both.
            let down = Input { fire: [true, false], aim: (0.0, 1.0), ..Input::default() };
            (0..180 * 20).for_each(|t| drop(a.step(if t < 1800 { Input::default() } else { down })));
            (a.structures()[0].damage(), a.structures()[1].charge())
        };
        let by_it = harm(vec![Lantern { room: ROOM, at: (216.0, 72.0), color: red, lock: None }]);
        println!("in 20 s by a lantern of its color: {by_it:?}, without: {:?}", harm(Vec::new()));
        assert!(by_it.0 < 0.2 && by_it.1 < 0.2, "{by_it:?}");
    }

    #[test]
    fn it_burns_once_its_lock_is_on_and_only_for_who_is_there() {
        let light = |a: &Arena| a.light_at(216, 130).map(|(_, h)| h).sum::<f32>();
        let mut a = arena(SHOT_LEVELS[1], SHOT_LEVELS[2], Some(3));
        a.step(Input::default());
        assert!(!a.lanterns().next().unwrap().1 && light(&a) == 0.0);
        a.light(2);
        assert!(a.lanterns().next().unwrap().1 && light(&a) > 0.1);
        assert_eq!(a.light_at(6, 290).map(|(_, h)| h).sum::<f32>(), 0.0, "too far");
        a.move_player_to((3.0, 150.0));
        assert_eq!(light(&a), 0.0);
    }

    #[test]
    fn its_light_stops_at_the_rock_but_not_at_a_fence() {
        let post = |k: usize| Structure::scenery((180 + 12 * k, 102, 186 + 12 * k, 108));
        let mut all: Vec<Structure> = (0..8).map(post).collect();
        all.push(Structure::scenery((6, 102, 180, 108)));
        all.push(Structure::scenery((276, 6, 282, 294)));
        all.push(Structure::scenery((6, 150, 276, 156)));
        let mut map = Map::one_screen((150.0, 130.0), all);
        map.lanterns = vec![Lantern { room: ROOM, at: (216.0, 72.0), color: SHOT_LEVELS[2], lock: None }];
        let a = Arena::from_map(&map);
        let lit = |x, y| a.light_at(x, y).any(|(_, h)| h > 0.0);
        assert!(lit(216, 130), "past the fence");
        assert!(!lit(290, 72) && !lit(216, 170), "behind the rock");
    }
}
