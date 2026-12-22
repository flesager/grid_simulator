// SPDX-License-Identifier: GPL-3.0-or-later
//! What bosses fire: small colored bodies that fly straight. One that
//! touches the player hits them; a wave of its color breaks it in flight; it
//! goes out against a wall. Waves pass it as if it were not there.

use super::{Arena, Events, UNIT_RADIUS};
use crate::structure::exposure;
use crate::tuning::{PROJECTILE_RADIUS, PROJECTILE_STRENGTH};

/// A body in flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    /// Its middle, in map cells.
    pub at: (f32, f32),
    /// Cells per tick.
    pub velocity: (f32, f32),
    /// The wavelength that breaks it, in cells: its color on screen.
    pub color: f32,
    /// What it took from waves so far; it breaks at `PROJECTILE_STRENGTH`.
    taken: f32,
}

impl Projectile {
    pub(super) fn new(at: (f32, f32), velocity: (f32, f32), color: f32) -> Self {
        Self { at, velocity, color, taken: 0.0 }
    }
}

impl Arena {
    /// What is in flight.
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// Moves what is in flight by one tick, and has it hit, break or go out.
    pub(super) fn run_projectiles(&mut self, events: &mut Events) {
        let flying = std::mem::take(&mut self.projectiles);
        for mut p in flying {
            p.at = (p.at.0 + p.velocity.0, p.at.1 + p.velocity.1);
            let r = PROJECTILE_RADIUS;
            let around = [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)];
            let points = around.map(|(dx, dy)| (p.at.0 + dx, p.at.1 + dy));
            if !points.iter().all(|&(x, y)| self.is_open(x, y)) {
                continue;
            }
            let (dx, dy) = (self.player.x - p.at.0, self.player.y - p.at.1);
            if dx.hypot(dy) < r + UNIT_RADIUS {
                let speed = p.velocity.0.hypot(p.velocity.1).max(1e-3);
                self.hit_player((p.velocity.0 / speed, p.velocity.1 / speed), events);
                continue;
            }
            for (x, y) in points {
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
        for (color, fire, breaks) in cases.into_iter().chain([(red, [true, false], false)]) {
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
