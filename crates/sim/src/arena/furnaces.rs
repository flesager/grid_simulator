// SPDX-License-Identifier: GPL-3.0-or-later
//! Furnaces in the walls: one spits a ball down its lane, then another, of the colors its
//! rim shows. A ball broken in flight lights a lamp; one that gets through puts them all
//! out, and shoves whoever it meets. All of them broken in a row, and it chokes for good.

use super::projectiles::Projectile;
use super::{Arena, Events};
use crate::footprint::Side;
use crate::structure::{Rect, outward};
use crate::tuning::{FURNACE_BALL, FURNACE_EVERY, FURNACE_RED, FURNACE_SPEED, FURNACE_WARNS, SHOT_LEVELS};

/// A furnace of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Furnace {
    /// Its room, without the walls: it only spits at who is there.
    pub room: Rect,
    /// Its body, by number, and the way it spits.
    pub body: usize,
    pub spits: Side,
    /// The colors of its balls, in turn.
    pub colors: Vec<f32>,
    /// The lock it keeps shut until it chokes.
    pub lock: usize,
}

/// A furnace in the arena.
#[derive(Clone, Debug)]
pub(super) struct Burning {
    pub(super) furnace: Furnace,
    /// How many balls were broken in a row.
    lit: usize,
    /// The tick it spits at: none while nobody is there, or its last ball flies.
    spits_at: Option<u64>,
}

impl Burning {
    pub(super) fn new(furnace: Furnace) -> Self {
        Self { furnace, lit: 0, spits_at: None }
    }

    pub(super) fn is_choked(&self) -> bool {
        self.lit >= self.furnace.colors.len()
    }
}

/// How a furnace looks: its place, the way it spits, its colors and how many of them are
/// done with, and how near the next ball is, from 0 to 1.
pub struct FurnaceLook<'a> {
    pub bounds: Rect,
    pub spits: Side,
    pub colors: &'a [f32],
    pub lit: usize,
    pub soon: f32,
}

impl Arena {
    /// The furnaces, choked ones too.
    pub fn furnaces(&self) -> impl Iterator<Item = FurnaceLook<'_>> + '_ {
        self.furnaces.iter().map(|f| {
            let left = f.spits_at.map_or(FURNACE_WARNS, |at| at.saturating_sub(self.tick).min(FURNACE_WARNS));
            FurnaceLook {
                bounds: self.structures[f.furnace.body].bounds(),
                spits: f.furnace.spits,
                colors: &f.furnace.colors,
                lit: f.lit,
                soon: 1.0 - left as f32 / FURNACE_WARNS as f32,
            }
        })
    }

    /// They spit, each when its last ball is gone.
    pub(super) fn run_furnaces(&mut self, tick: u64) {
        for k in 0..self.furnaces.len() {
            let f = &self.furnaces[k];
            let flies = self.projectiles.iter().any(|p| p.of_a_furnace() == Some(k));
            if f.is_choked() || flies {
                continue;
            }
            if !self.is_in(f.furnace.room) {
                self.furnaces[k].spits_at = None;
                continue;
            }
            let Some(at) = f.spits_at else {
                self.furnaces[k].spits_at = Some(tick + FURNACE_EVERY);
                continue;
            };
            if tick < at {
                continue;
            }
            let (ux, uy) = outward(f.furnace.spits);
            let body = &self.structures[f.furnace.body];
            let ((x, y), (x0, y0, x1, y1)) = (body.center(), body.bounds());
            // Just out of its mouth.
            let deep = if ux != 0.0 { x1 - x0 } else { y1 - y0 } as f32 / 2.0 + FURNACE_BALL + 1.0;
            let ball = Projectile::new(
                (x + deep * ux, y + deep * uy),
                (FURNACE_SPEED * ux, FURNACE_SPEED * uy),
                f.furnace.colors[f.lit],
            );
            // Red waves are slow to get there, and weak: its balls are too.
            let tough = if f.furnace.colors[f.lit] == SHOT_LEVELS[2] { FURNACE_RED } else { 1.0 };
            self.projectiles.push(ball.of_radius(FURNACE_BALL).tough(tough).spat_by(k));
            self.furnaces[k].spits_at = None;
        }
    }

    /// What became of their balls this tick: broken, or gone another way.
    pub(super) fn feed_the_furnaces(&mut self, events: &mut Events) {
        for k in events.missed.iter().filter_map(Projectile::of_a_furnace) {
            self.furnaces[k].lit = 0;
        }
        for k in events.shot_down.iter().filter_map(Projectile::of_a_furnace) {
            let f = &mut self.furnaces[k];
            f.lit += 1;
            if f.is_choked() {
                events.choked.push(self.furnaces[k].furnace.body);
            }
        }
        if !events.choked.is_empty() {
            let choked: Vec<usize> = self.furnaces.iter().filter(|f| f.is_choked()).map(|f| f.furnace.lock).collect();
            choked.into_iter().for_each(|lock| self.open_doors(lock, events));
        }
    }

    /// The player is elsewhere, and what flew is gone: they start again.
    pub(super) fn calm_the_furnaces(&mut self) {
        for f in self.furnaces.iter_mut().filter(|f| !f.is_choked()) {
            (f.lit, f.spits_at) = (0, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::PLAYER_HULL;

    const BLUE: f32 = SHOT_LEVELS[0];
    const RED: f32 = SHOT_LEVELS[2];

    /// A furnace on the right that spits left, to the ship; a door that waits for it.
    fn arena(colors: &[f32]) -> Arena {
        let walls = [(400, 120, 406, 150), (20, 20, 26, 44), (0, 100, 6, 170)];
        let [body, door, end] =
            [Structure::scenery(walls[0]), Structure::door(walls[1], 5), Structure::scenery(walls[2])];
        let mut map = Map::one_screen((220.0, 135.0), vec![body, door, end]);
        let room = (8, 8, 440, 290);
        map.furnaces = vec![Furnace { room, body: 0, spits: Side::Left, colors: colors.to_vec(), lock: 5 }];
        Arena::from_map(&map)
    }

    /// Fires the color of what flies, at it.
    fn plays(a: &Arena) -> Input {
        let color = a.projectiles().first().map(|p| p.color);
        Input { fire: [color == Some(BLUE), color == Some(RED)], aim: (1.0, 0.0), ..Input::default() }
    }

    #[test]
    fn all_its_balls_broken_in_a_row_it_chokes_and_its_door_opens() {
        let mut a = arena(&[BLUE, RED, BLUE]);
        let mut lit = vec![0];
        let opened = (0..180 * 30).find(|_| {
            let opened = a.step(plays(&a)).opened;
            let now = a.furnaces().next().unwrap().lit;
            if lit.last() != Some(&now) {
                lit.push(now);
            }
            opened == [1]
        });
        println!("choked after {:?} s", opened.map(|t| t as f32 / 180.0));
        assert!(opened.is_some() && lit == [0, 1, 2, 3], "{lit:?}");
        (0..1500).for_each(|_| assert!(a.step(Input::default()).shut.is_empty() && a.projectiles().is_empty()));
    }

    #[test]
    fn a_ball_that_gets_through_shoves_and_puts_the_lamps_out() {
        let mut a = arena(&[BLUE, RED, BLUE]);
        while a.furnaces().next().unwrap().lit == 0 {
            a.step(plays(&a));
        }
        let mut thrown = 0.0f32;
        for _ in 0..180 * 6 {
            a.step(Input::default());
            thrown = thrown.max(-a.player().velocity().0);
        }
        assert_eq!(a.furnaces().next().unwrap().lit, 0);
        assert!(thrown > 1.0, "{thrown}");
        assert_eq!(a.player().hull(), PLAYER_HULL, "nobody is wounded");
        // One that ends against the wall puts them out as well.
        a.move_player_to((220.0, 240.0));
        a.furnaces[0].lit = 2;
        assert!((0..180 * 10).any(|_| (a.step(Input::default()), a.furnaces[0].lit == 0).1));
    }

    /// Who waits to see a red ball still breaks it, but from too near.
    #[test]
    fn a_red_ball_is_broken_by_who_waits_to_see_it() {
        for (far, reaction) in [(100.0, 60), (115.0, 90), (130.0, 108)] {
            let mut a = arena(&[RED, BLUE]);
            a.move_player_to((400.0 - far, 135.0));
            let (mut seen, mut lit) = (None, false);
            for t in 0..180 * 6 {
                if !a.projectiles().is_empty() {
                    seen.get_or_insert(t);
                }
                let fires = seen.is_some_and(|s| t >= s + reaction);
                a.step(Input { fire: [false, fires], aim: (1.0, 0.0), ..Input::default() });
                if a.furnaces[0].lit == 1 {
                    lit = true;
                    break;
                }
                if seen.is_some() && a.projectiles().is_empty() {
                    break;
                }
            }
            assert!(lit, "from {far} cells, {reaction} ticks after it shows");
        }
    }

    #[test]
    fn it_spits_at_nobody_when_the_room_is_empty() {
        let mut a = arena(&[BLUE]);
        a.furnaces[0].furnace.room = (8, 8, 20, 20);
        assert!((0..1500).all(|_| (a.step(Input::default()), a.projectiles().is_empty()).1));
    }
}
