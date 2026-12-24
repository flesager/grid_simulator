// SPDX-License-Identifier: GPL-3.0-or-later
//! The rails of the Night Train: laid ahead of it, through where the player is, and the
//! train on them.

use super::{Moving, middle};
use crate::arena::{Arena, Events};
use crate::boss::Body;
use crate::boss::drawing::POSES;
use crate::structure::{Rect, outward};
use crate::tuning::TURNING_BITES;
use std::f32::consts::{PI, TAU};

/// How tight they bend, in cells.
const BEND: f32 = 38.0;
/// How far from the walls they stay: in a bend, the nose of the engine goes 26 cells
/// beyond them. Twice that bend and this is no more than the smallest room.
const FROM_WALLS: f32 = 32.0;
/// How far ahead of the engine they are laid, in cells: 1.2 s of it at the least.
const AHEAD: usize = 170;
/// How long the engine alone waits before it runs backward, in ticks: whoever broke the
/// last carriage is right behind it.
const TURNS_BACK: u64 = 180;
/// How far on each side of them the engine wounds who is ahead of it: a little more than
/// they are drawn.
const WOUNDS: f32 = 13.0;
/// How near to its own train they never go, if they can: else carriages overlap for a
/// moment.
const CLEAR: f32 = 36.0;
/// They go for one place until this near to it, or for so many cells.
const REACHED: f32 = 24.0;
const GIVES_UP: usize = 260;

/// Rails, a point every cell.
#[derive(Clone, Debug)]
pub(crate) struct Rails {
    points: Vec<(f32, f32)>,
    /// The way they go at their end, in radians.
    heading: f32,
    /// Where the middle of the engine is on them, in cells from their start.
    at: f32,
    /// The engine runs its back first; not before this tick, its rails lit.
    backward: bool,
    leaves: u64,
    /// Where they go, for how many cells, and whether that is where the player was.
    goal: (f32, f32),
    laid: usize,
    hunts: bool,
    /// How far the middle of each body is behind that of the engine.
    behind: Vec<f32>,
}

impl Rails {
    /// Under a train that stands straight, the middle of its engine there, each body that
    /// far behind it.
    fn under((x, y): (f32, f32), heading: f32, backward: bool, leaves: u64, behind: Vec<f32>) -> Self {
        let (sin, cos) = heading.sin_cos();
        let train = behind.iter().fold(0.0f32, |a, &b| a.max(b));
        let long = train as i32 + 40;
        let points = (-long..=0).map(|k| (x + k as f32 * cos, y + k as f32 * sin)).collect();
        // The first goal is asked for at once.
        Self { points, heading, at: long as f32, backward, leaves, goal: (x, y), laid: GIVES_UP, hunts: false, behind }
    }

    /// The point so many cells from the start, and the way they go there.
    fn place(&self, far: f32) -> ((f32, f32), f32) {
        let k = |v: f32| (v.max(0.0) as usize).min(self.points.len() - 1);
        let ((ax, ay), (bx, by)) = (self.points[k(far - 5.0)], self.points[k(far + 5.0)]);
        (self.points[k(far)], (by - ay).atan2(bx - ax))
    }

    /// Lays one more cell. From any point of them, one of the two tightest bends stays
    /// far enough from the walls: there always is a way on.
    fn lay(&mut self, (left, top, right, bottom): Rect, player: (f32, f32)) {
        let &(x, y) = self.points.last().expect("they start somewhere");
        self.laid += 1;
        if self.laid > GIVES_UP || (self.goal.0 - x).hypot(self.goal.1 - y) < REACHED {
            self.hunts = !self.hunts;
            let (cx, cy) = middle((left, top, right, bottom));
            // Through where the player is, then across the room.
            self.goal = if self.hunts { player } else { (2.0 * cx - player.0, 2.0 * cy - player.1) };
            self.laid = 0;
        }
        // How far beyond what the walls allow the middle of a tight bend would be, from
        // there and that way, on that side.
        let beyond = |(x, y): (f32, f32), heading: f32, side: f32| {
            let (sin, cos) = (heading + side * PI / 2.0).sin_cos();
            let out = |v: f32, low: usize, high: usize| {
                let far = (FROM_WALLS + BEND).min((high - low) as f32 / 2.0);
                (low as f32 + far - v).max(v - high as f32 + far)
            };
            out(x + BEND * cos, left, right).max(out(y + BEND * sin, top, bottom))
        };
        let goes_on = |at: (f32, f32), heading: f32| beyond(at, heading, 1.0).min(beyond(at, heading, -1.0)) < 0.5;
        let off = ((self.goal.1 - y).atan2(self.goal.0 - x) - self.heading + PI).rem_euclid(TAU) - PI;
        let most = 1.0 / BEND;
        let next = |turn: f32| {
            // Along the chord: a bend stays on its circle.
            let (sin, cos) = (self.heading + turn / 2.0).sin_cos();
            ((x + cos, y + sin), self.heading + turn)
        };
        let ways = [off.clamp(-most, most), 0.0, most, -most].map(next);
        // What the train still covers once its engine is there.
        let end = self.points.len();
        let train = self.behind.iter().fold(0.0f32, |a, &b| a.max(b));
        let covered = &self.points[end.saturating_sub(train as usize + 30)..end.saturating_sub(70)];
        let clear = |(x, y): (f32, f32)| covered.iter().step_by(4).all(|p| (p.0 - x).hypot(p.1 - y) > CLEAR);
        let can = || ways.into_iter().filter(|&(at, heading)| goes_on(at, heading));
        let way = can().find(|&(at, _)| clear(at)).or_else(|| can().next()).unwrap_or_else(|| {
            // Seldom: right at the edge, and rounded beyond it. The bend that is the least
            // so stays where it is, until there is a way off it.
            let here = |side: f32| beyond((x, y), self.heading, side);
            if here(1.0) < here(-1.0) { ways[2] } else { ways[3] }
        });
        self.points.push(way.0);
        self.heading = way.1;
    }
}

impl Arena {
    fn the_rails(&self) -> Option<&Rails> {
        if let Some(Moving::Train(rails)) = &self.moving { Some(rails) } else { None }
    }

    /// The rails ahead of the engine, a point every cell.
    pub fn rails_ahead(&self) -> &[(f32, f32)] {
        const NOSE: usize = 36;
        self.the_rails().map_or(&[], |r| &r.points[(r.at as usize + NOSE).min(r.points.len())..])
    }

    /// The train goes on by a tick, this fast; the engine alone turns back, its firebox
    /// first.
    pub(crate) fn run_on_rails(&mut self, speed: f32, backward: bool, events: &mut Events) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let mut rails = match self.moving.take() {
            Some(Moving::Train(rails)) if rails.backward == backward => rails,
            _ => {
                let (at, angle) = self.points(0);
                let home = &self.lair.as_ref().expect("a boss has a lair").boss.bodies;
                let leaves = if backward { self.tick + TURNS_BACK } else { 0 };
                let from_engine = |b: &Body| (b.pivot.0 - home[0].pivot.0).hypot(b.pivot.1 - home[0].pivot.1);
                let behind = home.iter().map(from_engine).collect();
                Rails::under(at, if backward { angle + PI } else { angle }, backward, leaves, behind)
            }
        };
        while rails.points.len() < rails.at as usize + AHEAD {
            rails.lay(room, (self.player.x, self.player.y));
        }
        if self.tick < rails.leaves {
            self.moving = Some(Moving::Train(rails));
            return;
        }
        let at = rails.at + speed;
        let front = if backward { PI } else { 0.0 };
        let bodies = (0..self.body_count()).filter(|&b| self.body_box(b).is_some());
        let places: Vec<(usize, (f32, f32), u32)> = bodies
            .map(|b| {
                let (middle, way) = rails.place(at - rails.behind[b]);
                (b, middle, self.pose_toward(way + front))
            })
            .collect();
        let ((ex, ey), way) = rails.place(at);
        // Held by someone, it waits; by the rock, never seen, it goes on past it.
        if self.put_train(&places, (ex, ey), way, events) || !self.touches_the_player(&places) {
            rails.at = at;
        }
        self.moving = Some(Moving::Train(rails));
    }

    /// The step of its turn a body points that way at, in radians.
    fn pose_toward(&self, angle: f32) -> u32 {
        let (fx, fy) = outward(self.lair.as_ref().expect("a boss has a lair").boss.facing);
        let turned = (angle - fy.atan2(fx)).rem_euclid(TAU);
        (turned * POSES as f32 / TAU).round() as u32 % POSES
    }

    /// Whether the player would be in the way of bodies there.
    fn touches_the_player(&self, places: &[(usize, (f32, f32), u32)]) -> bool {
        let player = self.player_cells();
        places.iter().any(|&(b, at, pose)| self.body_at(b, at, pose).0.iter().any(|(_, s)| s.covers_any(player)))
    }

    /// Puts the train there. Its engine, there and that way, wounds who is ahead of it on
    /// its rails; all else shoves aside. False, and nothing done, if someone is held
    /// against the rock: thrown off, they get out of the way.
    fn put_train(
        &mut self,
        places: &[(usize, (f32, f32), u32)],
        engine: (f32, f32),
        way: f32,
        events: &mut Events,
    ) -> bool {
        let (px, py) = (self.player.x, self.player.y);
        // Away from the nearest body.
        let nearest = places.iter().min_by(|a, b| {
            let far = |p: &(f32, f32)| (p.0 - px).hypot(p.1 - py);
            far(&a.1).total_cmp(&far(&b.1))
        });
        let (_, (mx, my), _) = *nearest.expect("a train has bodies");
        let (dx, dy) = (px - mx, py - my);
        let far = dx.hypot(dy).max(1.0);
        let out = (dx / far, dy / far);
        let (sin, cos) = way.sin_cos();
        let (ahead, aside) =
            ((px - engine.0) * cos + (py - engine.1) * sin, ((px - engine.0) * -sin + (py - engine.1) * cos).abs());
        if ahead > 20.0 && aside < WOUNDS {
            let near = self.box_around_player(TURNING_BITES);
            let its_place = places.iter().find(|p| p.0 == 0);
            let bites = its_place
                .is_some_and(|&(b, at, pose)| self.body_at(b, at, pose).0.iter().any(|(_, s)| s.covers_any(near)));
            if bites {
                self.hit_player((out.0 * 0.8 + cos * 0.4, out.1 * 0.8 + sin * 0.4), events);
            }
        }
        let pushes = [1.0f32, 2.0, 3.0, 4.0, 6.0].into_iter().flat_map(|by| {
            [0.0f32, 0.7, -0.7, 1.4, -1.4].map(|a| {
                let (sin, cos) = a.sin_cos();
                (by * (out.0 * cos - out.1 * sin), by * (out.0 * sin + out.1 * cos))
            })
        });
        if self.place_bodies(places, pushes) {
            return true;
        }
        // Held, in the hollow between two carriages that bend or against the rock: hurt, and
        // spat out as far as it takes.
        self.hit_player(out, events);
        let far = (2..=7).flat_map(|k| {
            (0..16).map(move |a| {
                let (sin, cos) = (a as f32 * TAU / 16.0).sin_cos();
                (4.0 * k as f32 * cos, 4.0 * k as f32 * sin)
            })
        });
        self.place_bodies(places, far)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn rails_stay_off_the_walls_wherever_the_player_goes() {
        for room in [(100, 100, 520, 316), (100, 100, 376, 400)] {
            let (wide, high) = ((room.2 - room.0) as f32, (room.3 - room.1) as f32);
            for seed in 0..600 {
                let mut rng = Rng::new(seed);
                let heading = if wide > high { 0.0 } else { PI / 2.0 };
                let mut rails = Rails::under(middle(room), heading, false, 0, vec![0.0, 62.0, 114.0, 166.0]);
                let mut player = middle(room);
                for k in 0..8000 {
                    if k % 90 == 0 {
                        player = (room.0 as f32 + rng.unit() * wide, room.1 as f32 + rng.unit() * high);
                    }
                    rails.lay(room, player);
                    let &(x, y) = rails.points.last().unwrap();
                    let least =
                        (x - room.0 as f32).min(room.2 as f32 - x).min(y - room.1 as f32).min(room.3 as f32 - y);
                    assert!(least > FROM_WALLS - 3.0, "seed {seed}, cell {k}: {least} cells from a wall");
                }
            }
        }
    }
}
