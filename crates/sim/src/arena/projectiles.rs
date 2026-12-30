// SPDX-License-Identifier: GPL-3.0-or-later
//! What bosses fire: small colored bodies that fly straight, sway, curve or
//! bounce. One that touches the player hits them; a wave of its color breaks it in flight; it
//! goes out against a wall. Waves pass it as if it were not there. Those of a furnace
//! shove, and do not wound.

use super::{Arena, Events, UNIT_RADIUS};
use crate::structure::exposure;
use crate::tuning::{FURNACE_SHOVE, PROJECTILE_RADIUS, PROJECTILE_STRENGTH};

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
    /// What it took from waves so far; it breaks at `PROJECTILE_STRENGTH`,
    /// times `tough`.
    taken: f32,
    /// How far off its way it swings to each side, in radians, and how long it
    /// has flown.
    sway: f32,
    age: u32,
    /// In cells.
    radius: f32,
    /// How many times it still bounces off a wall before it goes out.
    bounces: u32,
    /// How much more than others it takes from waves before it breaks.
    tough: f32,
    /// The ticks it still hangs where it was thrown from, seen, before it goes.
    waits: u32,
    /// The ticks it has been there, hanging or flying.
    seen: u32,
    /// How much it turns each tick, in radians.
    curl: f32,
    /// The ticks it flies at most.
    lasts: u32,
    /// The furnace that spat it, by number.
    furnace: Option<usize>,
    /// Whether it is a white spine, that no wave breaks.
    bone: bool,
    /// Whether it is not there: it hits nobody, no wave breaks it, and it has no shade.
    air: bool,
}

impl Projectile {
    pub(super) fn new(at: (f32, f32), velocity: (f32, f32), color: f32) -> Self {
        Self {
            at,
            velocity,
            color,
            taken: 0.0,
            sway: 0.0,
            age: 0,
            radius: PROJECTILE_RADIUS,
            bounces: 0,
            tough: 1.0,
            waits: 0,
            seen: 0,
            curl: 0.0,
            lasts: u32::MAX,
            furnace: None,
            bone: false,
            air: false,
        }
    }

    /// The same, swinging that far off its way to each side, in radians.
    pub(super) fn swaying(self, sway: f32) -> Self {
        Self { sway, ..self }
    }

    /// The same, that large, in cells.
    pub(super) fn of_radius(self, radius: f32) -> Self {
        Self { radius, ..self }
    }

    /// The same, that bounces so many times off the walls.
    pub(super) fn bouncing(self, bounces: u32) -> Self {
        Self { bounces, ..self }
    }

    /// The same, that goes out after so many ticks in flight.
    pub(super) fn lasting(self, lasts: u32) -> Self {
        Self { lasts, ..self }
    }

    /// The same, that turns by so much each tick, in radians.
    pub(super) fn curling(self, curl: f32) -> Self {
        Self { curl, ..self }
    }

    /// The same, that hangs so many ticks before it goes.
    pub(super) fn waiting(self, waits: u32) -> Self {
        Self { waits, ..self }
    }

    /// The same, that much harder to break.
    pub(super) fn tough(self, tough: f32) -> Self {
        Self { tough, ..self }
    }

    /// The same, a white spine: no wave breaks it.
    pub(super) fn of_bone(self) -> Self {
        Self { bone: true, ..self }
    }

    /// The same, but not there.
    pub(super) fn of_air(self) -> Self {
        Self { air: true, ..self }
    }

    pub fn is_air(&self) -> bool {
        self.air
    }

    pub fn is_bone(&self) -> bool {
        self.bone
    }

    /// The same, from this furnace.
    pub(super) fn spat_by(self, furnace: usize) -> Self {
        Self { furnace: Some(furnace), ..self }
    }

    /// The furnace that spat it, by number, if one did.
    pub fn of_a_furnace(&self) -> Option<usize> {
        self.furnace
    }

    /// The ticks it has flown.
    #[cfg(test)]
    pub(crate) fn age(&self) -> u32 {
        self.age
    }

    /// Whether it still hangs where it was thrown from: it does no harm yet.
    pub fn is_waiting(&self) -> bool {
        self.waits > 0
    }

    /// How long it has been in view, in ticks: hanging counts.
    pub fn seen_for(&self) -> u32 {
        self.seen
    }

    pub fn radius(&self) -> f32 {
        self.radius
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
        self.has_room_for((x, y), PROJECTILE_RADIUS)
    }

    pub(super) fn has_room_for(&self, at: (f32, f32), radius: f32) -> bool {
        around(at, radius).iter().all(|&(x, y)| self.is_open(x, y))
    }

    /// Turns back what just ran into a wall by this move, one bounce less:
    /// false if it goes out there.
    fn bounce(&self, p: &mut Projectile, (dx, dy): (f32, f32)) -> bool {
        if p.bounces == 0 {
            return false;
        }
        p.bounces -= 1;
        let was = (p.at.0 - dx, p.at.1 - dy);
        // Which way the wall is: the one that alone would run into it; a corner,
        // both.
        let across = !self.has_room_for((was.0 + dx, was.1), p.radius);
        let along = !self.has_room_for((was.0, was.1 + dy), p.radius);
        let (across, along) = if across || along { (across, along) } else { (true, true) };
        let (vx, vy) = p.velocity;
        p.velocity = (if across { -vx } else { vx }, if along { -vy } else { vy });
        p.at = was;
        self.has_room_for(was, p.radius)
    }

    /// Moves what is in flight by one tick, and has it hit, break or go out.
    pub(super) fn run_projectiles(&mut self, events: &mut Events) {
        // Hanging in the air: nothing meets them.
        if self.boss.as_ref().is_some_and(|b| b.has_stopped_time()) {
            return;
        }
        let flying = std::mem::take(&mut self.projectiles);
        for mut p in flying {
            p.seen += 1;
            if p.waits > 0 {
                // Nothing breaks it nor is hit by it yet.
                p.waits -= 1;
                self.projectiles.push(p);
                continue;
            }
            let (sin, cos) = p.curl.sin_cos();
            let (vx, vy) = p.velocity;
            if p.curl != 0.0 {
                p.velocity = (vx * cos - vy * sin, vx * sin + vy * cos);
            }
            let (dx, dy) = p.step();
            p.at = (p.at.0 + dx, p.at.1 + dy);
            p.age += 1;
            if p.age > p.lasts {
                continue;
            }
            if p.air {
                // Gone where the true ones stop.
                if self.has_room_for(p.at, p.radius) {
                    self.projectiles.push(p);
                }
                continue;
            }
            if !self.has_room_for(p.at, p.radius) && !self.bounce(&mut p, (dx, dy)) {
                events.missed.push(p);
                continue;
            }
            if self.late_at().is_some_and(|l| (l.0 - p.at.0).hypot(l.1 - p.at.1) < p.radius + UNIT_RADIUS) {
                self.put_out_the_late_one();
            }
            if self.image_at().is_some_and(|i| (i.0 - p.at.0).hypot(i.1 - p.at.1) < p.radius + UNIT_RADIUS) {
                self.put_out_the_image();
            }
            let (dx, dy) = (self.player.x - p.at.0, self.player.y - p.at.1);
            if dx.hypot(dy) < p.radius + UNIT_RADIUS {
                let speed = p.velocity.0.hypot(p.velocity.1).max(1e-3);
                let (ux, uy) = (p.velocity.0 / speed, p.velocity.1 / speed);
                if p.furnace.is_some() {
                    self.player.velocity = (FURNACE_SHOVE * ux, FURNACE_SHOVE * uy);
                } else {
                    self.hit_player((ux, uy), events);
                }
                events.missed.push(p);
                continue;
            }
            for (x, y) in around(p.at, p.radius) {
                let (x, y) = (x as usize, y as usize);
                if let Some(wavelength) = self.medium.wavelength(x, y) {
                    p.taken += exposure(self.motion_at((x, y), wavelength), wavelength, p.color);
                }
            }
            if !p.bone && p.taken >= PROJECTILE_STRENGTH * p.tough {
                events.shot_down.push(p);
                continue;
            }
            self.projectiles.push(p);
        }
    }
}

/// The points of a projectile there that count: its middle and its four ends.
pub(super) fn around((x, y): (f32, f32), r: f32) -> [(f32, f32); 5] {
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
    fn a_coin_bounces_once_then_goes_out() {
        // Thrown slantwise at a wall, the player out of its way.
        let mut a = Arena::from_map(&Map::one_screen((100.0, 280.0), vec![Structure::scenery((200, 0, 206, 250))]));
        let coin = Projectile::new((150.0, 100.0), (1.0, 0.5), SHOT_LEVELS[2]).of_radius(5.0).bouncing(1);
        a.projectiles.push(coin.waiting(30));
        (0..30).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(a.projectiles[0].at, (150.0, 100.0), "it left too soon");
        let mut turned = false;
        for _ in 0..150 {
            a.step(Input::default());
            let Some(p) = a.projectiles.first() else { break };
            turned |= p.velocity == (-1.0, 0.5);
            assert!(p.at.0 + 5.0 <= 200.0, "in the wall at {:?}", p.at);
        }
        assert!(turned, "it did not bounce");
        // The next wall it meets, the edge of the map, stops it.
        (0..400).for_each(|_| drop(a.step(Input::default())));
        assert!(a.projectiles.is_empty());
    }

    #[test]
    fn a_wall_stops_it() {
        let wall = Structure::scenery((140, 100, 146, 200));
        let mut a = against(90.0, SHOT_LEVELS[0], &[wall]);
        let hits = (0..300).filter(|_| a.step(Input::default()).hit).count();
        assert!(hits == 0 && a.projectiles().is_empty());
    }
}
