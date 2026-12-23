// SPDX-License-Identifier: GPL-3.0-or-later
//! What bosses fire: small colored bodies that fly straight, or sway. One that
//! touches the player hits them; a wave of its color breaks it in flight; it
//! goes out against a wall. Waves pass it as if it were not there.

use super::{Arena, Events, UNIT_RADIUS};
use crate::structure::exposure;
use crate::tuning::{PROJECTILE_RADIUS, PROJECTILE_STRENGTH};

/// How fast a body that sways swings, in radians per tick: a swing takes two
/// seconds.
const SWING: f32 = 0.0175;

/// A body in flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    /// Its middle, in map cells.
    pub at: (f32, f32),
    /// Where it goes, in cells per tick.
    pub velocity: (f32, f32),
    /// The wavelength that breaks it, in cells: its color on screen.
    pub color: f32,
    /// What it took from waves so far; it breaks at `PROJECTILE_STRENGTH`.
    taken: f32,
    /// How far off its way it swings to each side, in radians, and how long it
    /// has flown.
    sway: f32,
    age: u32,
}

impl Projectile {
    pub(super) fn new(at: (f32, f32), velocity: (f32, f32), color: f32) -> Self {
        Self { at, velocity, color, taken: 0.0, sway: 0.0, age: 0 }
    }

    /// The same, swinging that far off its way to each side, in radians.
    pub(super) fn swaying(self, sway: f32) -> Self {
        Self { sway, ..self }
    }

    /// Its move this tick, in cells.
    fn step(&self) -> (f32, f32) {
        let (sin, cos) = (self.sway * (self.age as f32 * SWING).sin()).sin_cos();
        let (x, y) = self.velocity;
        (x * cos - y * sin, x * sin + y * cos)
    }
}

impl Arena {
    /// What is in flight.
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// Whether a projectile there touches no wall.
    pub(super) fn has_room_to_fly(&self, x: f32, y: f32) -> bool {
        around((x, y)).iter().all(|&(x, y)| self.is_open(x, y))
    }

    /// Moves what is in flight by one tick, and has it hit, break or go out.
    pub(super) fn run_projectiles(&mut self, events: &mut Events) {
        let flying = std::mem::take(&mut self.projectiles);
        for mut p in flying {
            let (dx, dy) = p.step();
            p.at = (p.at.0 + dx, p.at.1 + dy);
            p.age += 1;
            if !self.has_room_to_fly(p.at.0, p.at.1) {
                continue;
            }
            let (dx, dy) = (self.player.x - p.at.0, self.player.y - p.at.1);
            if dx.hypot(dy) < PROJECTILE_RADIUS + UNIT_RADIUS {
                let speed = p.velocity.0.hypot(p.velocity.1).max(1e-3);
                self.hit_player((p.velocity.0 / speed, p.velocity.1 / speed), events);
                continue;
            }
            for (x, y) in around(p.at) {
                let (x, y) = (x as usize, y as usize);
                if let Some(wavelength) = self.medium.wavelength(x, y) {
                    p.taken += exposure(self.medium.velocity(x, y), wavelength, p.color);
                }
            }
            if p.taken >= PROJECTILE_STRENGTH {
                events.shot_down.push(p);
                continue;
            }
            self.projectiles.push(p);
        }
    }
}

/// The points of a projectile there that count: its middle and its four ends.
fn around((x, y): (f32, f32)) -> [(f32, f32); 5] {
    let r = PROJECTILE_RADIUS;
    [(x, y), (x + r, y), (x - r, y), (x, y + r), (x, y - r)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};

    /// A ball `far` cells right of the player, coming at them.
    fn against(far: f32, color: f32, structures: &[Structure]) -> Arena {
        let mut a = Arena::from_map(&Map::one_screen((100.0, 150.0), structures.to_vec()));
        a.projectiles.push(Projectile::new((100.0 + far, 150.0), (-0.6, 0.0), color));
        a
    }

    #[test]
    fn a_wave_of_its_color_breaks_it_in_flight_and_no_other() {
        let blue = SHOT_LEVELS[0];
        let red = SHOT_LEVELS[2];
        let cases = [(blue, [true, false], true), (blue, [false, true], false), (red, [false, true], true)];
        // Green takes both cannons.
        let green = SHOT_LEVELS[1];
        let more = [(red, [true, false], false), (green, [true, true], true), (green, [false, true], false)];
        for (color, fire, breaks) in cases.into_iter().chain(more) {
            let mut a = against(150.0, color, &[]);
            let mut down = 0;
            let mut hits = 0;
            for _ in 0..400 {
                let e = a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() });
                down += e.shot_down.len();
                hits += e.hit as u32;
            }
            assert_eq!(
                (down == 1, hits == 0),
                (breaks, breaks),
                "λ {color}, fired {fire:?}: {down} shot down, {hits} hits"
            );
        }
    }

    #[test]
    fn it_hits_the_player_once_and_is_dodged() {
        let mut a = against(60.0, SHOT_LEVELS[0], &[]);
        let hits = (0..300).filter(|_| a.step(Input::default()).hit).count();
        assert_eq!((hits, a.player().hull()), (1, PLAYER_HULL - 1));
        assert!(a.projectiles().is_empty());
        let mut a = against(60.0, SHOT_LEVELS[0], &[]);
        let hits = (0..300).filter(|_| a.step(Input { move_dir: (0.0, 1.0), ..Input::default() }).hit).count();
        assert_eq!(hits, 0);
    }

    #[test]
    fn a_wall_stops_it() {
        let wall = Structure::scenery((140, 100, 146, 200));
        let mut a = against(90.0, SHOT_LEVELS[0], &[wall]);
        let hits = (0..300).filter(|_| a.step(Input::default()).hit).count();
        assert!(hits == 0 && a.projectiles().is_empty());
    }
}
