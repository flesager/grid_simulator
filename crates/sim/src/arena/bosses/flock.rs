// SPDX-License-Identifier: GPL-3.0-or-later
//! The flock of the Murmuration: where each bird goes for them all to make a shape.

use super::{Moving, middle};
use crate::arena::{Arena, Events};
use crate::boss::drawing::POSES;
use crate::boss::kit::murmuration::BIRDS;
use crate::structure::outward;
use std::f32::consts::{PI, TAU};

/// What they make together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Tight in the middle of the room, turning.
    Ball,
    /// A great bird that dives across the room.
    Arrow,
    /// Round the player, with a gap: it closes.
    Ring,
    /// Across the room, with a hole: it sweeps it.
    Wall,
}

/// How fast a bird flies to its place, and the shapes across the room, in cells per tick.
const TO_ITS_PLACE: f32 = 1.5;
const DIVES: f32 = 1.3;
const SWEEPS: f32 = 0.85;
/// The ring, as it is shown then shut, how fast its middle follows the player as it
/// closes, and the share of it that is open.
const RING: (f32, f32) = (82.0, 14.0);
const FOLLOWS: f32 = 0.22;
const GAP: f32 = 0.26;
/// The hole of the wall, in cells, and how far from the rock they keep their middle.
const HOLE: f32 = 46.0;
/// How long the arrow is, in cells.
const LONG: f32 = 94.0;
const FROM_WALLS: f32 = 10.0;

/// The birds that fly, and the shape they are in.
#[derive(Clone, Debug)]
pub(crate) struct Flock {
    /// Where each is, and the way it looks, in radians.
    birds: Vec<((f32, f32), f32)>,
    shape: Shape,
    shown: bool,
    /// The tick they began to make it.
    since: u64,
    /// What the shape goes from, its way, and where its gap is.
    from: (f32, f32),
    way: f32,
    gap: f32,
    /// How far it went, and how far it can go.
    gone: f32,
    most: f32,
}

impl Arena {
    /// They fly for a tick as that shape, shown for now or on its way, that share of the
    /// step done.
    pub(crate) fn fly_as(&mut self, shape: Shape, shown: bool, done: f32, pace: f32, events: &mut Events) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (cx, cy) = middle(room);
        let me = (self.player.x, self.player.y);
        let birds: Vec<usize> = (0..self.body_count()).filter(|&b| self.body_box(b).is_some()).collect();
        let flying = if let Some(Moving::Flock(flock)) = self.moving.take() { Some(flock) } else { None };
        let mut flock = flying.unwrap_or_else(|| {
            let birds = (0..self.body_count()).map(|b| self.points(b)).collect();
            Flock {
                birds,
                shape: Shape::Ball,
                shown: false,
                since: self.tick,
                from: (cx, cy),
                way: 0.0,
                gap: 0.0,
                gone: 0.0,
                most: 0.0,
            }
        });
        let wide = room.2 - room.0 >= room.3 - room.1;
        if (flock.shape, flock.shown) != (shape, shown) {
            if shown || shape == Shape::Ball {
                // From the farther end of the room, or against the player's way round it.
                let (dx, dy) = (me.0 - cx, me.1 - cy);
                flock.way = match shape {
                    Shape::Wall if wide => {
                        if dx > 0.0 {
                            0.0
                        } else {
                            PI
                        }
                    }
                    Shape::Wall => {
                        if dy > 0.0 {
                            PI / 2.0
                        } else {
                            -PI / 2.0
                        }
                    }
                    _ => dy.atan2(dx),
                };
                flock.gap = (self.tick % 1024) as f32 * 0.618_034 % 1.0;
            }
            if flock.shape != shape || shown {
                flock.since = self.tick;
            }
            (flock.shape, flock.shown, flock.gone) = (shape, shown, 0.0);
        }
        let (sin, cos) = flock.way.sin_cos();
        let ring = if shown { RING.0 } else { RING.0 + (RING.1 - RING.0) * done.min(1.0) };
        // All of it in the room: birds against the rock would pile up on the player.
        let whole = |(x, y): (f32, f32), far: f32| {
            let kept = |v: f32, low: usize, high: usize| {
                let far = (far + FROM_WALLS).min((high - low) as f32 / 2.0);
                v.clamp(low as f32 + far, high as f32 - far)
            };
            (kept(x, room.0, room.2), kept(y, room.1, room.3))
        };
        if shown {
            flock.from = match shape {
                Shape::Ball => (cx, cy),
                Shape::Ring => whole(me, RING.0),
                // As far back as the room goes, in line with the player.
                Shape::Arrow | Shape::Wall => {
                    let back =
                        |half: f32, u: f32| if u.abs() < 0.01 { f32::MAX } else { (half - FROM_WALLS) / u.abs() };
                    let far = back((room.2 - room.0) as f32 / 2.0, cos).min(back((room.3 - room.1) as f32 / 2.0, sin));
                    // The whole of the arrow before the wall, its beak ahead.
                    let long = if shape == Shape::Arrow { LONG.min(far) } else { 0.0 };
                    flock.most = 2.0 * far - long;
                    (cx - (far - long) * cos, cy - (far - long) * sin)
                }
            };
        } else {
            let speed = match shape {
                Shape::Arrow => DIVES,
                Shape::Wall => SWEEPS,
                Shape::Ball | Shape::Ring => 0.0,
            };
            // Until the first of them is at the other wall.
            flock.gone = (flock.gone + pace * speed).min(flock.most);
        }
        if shape == Shape::Ring && !shown {
            let (dx, dy) = (me.0 - flock.from.0, me.1 - flock.from.1);
            let far = dx.hypot(dy).max(1e-3);
            let by = (FOLLOWS * pace).min(far);
            flock.from = whole((flock.from.0 + dx / far * by, flock.from.1 + dy / far * by), ring);
        }
        let count = birds.len();
        let turn = self.tick as f32 * 0.012;
        let place = |rank: usize| -> ((f32, f32), f32) {
            let share = |k: usize, n: usize| k as f32 / n.max(1) as f32;
            match shape {
                Shape::Ball => {
                    // One in the middle, some round it, the others round them.
                    let inner = count.min(6);
                    let (far, angle) = match rank {
                        0 if count > 1 => (0.0, 0.0),
                        k if k < inner => (24.0, share(k - 1, inner - 1) * TAU + turn),
                        k => (47.0, share(k - inner, count - inner) * TAU + turn),
                    };
                    ((cx + far * angle.cos(), cy + far * angle.sin()), angle + PI / 2.0)
                }
                Shape::Arrow => {
                    let (_, (x, y), _) = BIRDS[rank];
                    let (aside, back) = (x as f32 - 64.0, y as f32 - 101.0 + flock.gone);
                    ((flock.from.0 + back * cos - aside * sin, flock.from.1 + back * sin + aside * cos), flock.way)
                }
                Shape::Ring => {
                    let far = ring;
                    let open = GAP * TAU;
                    let angle = flock.gap * TAU + 0.5 * done + open / 2.0 + share(rank, count - 1) * (TAU - open);
                    let at = (flock.from.0 + far * angle.cos(), flock.from.1 + far * angle.sin());
                    (at, angle + PI)
                }
                Shape::Wall => {
                    let (low, high) = if wide { (room.1, room.3) } else { (room.0, room.2) };
                    let (low, high) = (low as f32 + FROM_WALLS, high as f32 - FROM_WALLS);
                    let hole = low + flock.gap * (high - low - HOLE);
                    let along = low + share(rank, count - 1) * (high - low - HOLE);
                    let along = if along < hole { along } else { along + HOLE };
                    let at = if wide {
                        (flock.from.0 + flock.gone * cos, along)
                    } else {
                        (along, flock.from.1 + flock.gone * sin)
                    };
                    (at, flock.way)
                }
            }
        };
        let within = |v: f32, low: usize, high: usize| v.clamp(low as f32 + FROM_WALLS, high as f32 - FROM_WALLS);
        // One in two at each tick, twice as far: a tick has no time for all of them. The
        // others have their place in the list too, or they would be in the way.
        let near = self.box_around_player(1.0);
        let mut touching = None;
        let were = flock.birds.clone();
        let mut places = Vec::new();
        for (rank, &b) in birds.iter().enumerate() {
            let ((x, y), looked) = flock.birds[b];
            let mut to = ((x, y), looked);
            if (b as u64 + self.tick).is_multiple_of(2) {
                let ((gx, gy), looks) = place(rank);
                let (dx, dy) = (within(gx, room.0, room.2) - x, within(gy, room.1, room.3) - y);
                let far = dx.hypot(dy);
                let by = (2.0 * TO_ITS_PLACE * pace).min(far);
                let (ux, uy) = if far > 0.0 { (dx / far, dy / far) } else { (0.0, 0.0) };
                // Where it flies, or as the others once it is there.
                let looks = if far > 6.0 { dy.atan2(dx) } else { looks };
                let there = |((x, y), looks): ((f32, f32), f32)| self.body_at(b, (x, y), self.bird_pose(looks)).0;
                let touches = |to| there(to).iter().any(|(_, s)| s.covers_any(near));
                // A wing in the rock would hold them all: as it was turned, or not this time.
                let fits = |to: &((f32, f32), f32)| self.is_off_the_rock(&there(*to));
                let straight = ((x + ux * by, y + uy * by), looks);
                if touches(straight) {
                    // It wounds who it reaches, and goes round them: birds that stop against
                    // someone end up all round them.
                    touching.get_or_insert((x, y));
                    let by = 2.0 * TO_ITS_PLACE * pace;
                    let round = [0.8f32, -0.8, 1.57, -1.57, 2.4, -2.4, PI].map(|turn| {
                        let (sin, cos) = turn.sin_cos();
                        let (ax, ay) = (x + by * (ux * cos - uy * sin), y + by * (ux * sin + uy * cos));
                        ((within(ax, room.0, room.2), within(ay, room.1, room.3)), looked)
                    });
                    to = round.into_iter().find(|to| fits(to) && !touches(*to)).unwrap_or(to);
                } else {
                    to =
                        [straight, (straight.0, looked)].into_iter().find(|to| fits(to) && !touches(*to)).unwrap_or(to);
                }
            }
            flock.birds[b] = to;
            places.push((b, to.0, self.bird_pose(to.1)));
        }
        // But not as they turn, nor on their way to a shape: it is shown first.
        let attacks = !shown && shape != Shape::Ball;
        if let Some((x, y)) = touching.filter(|_| attacks) {
            let (dx, dy) = (me.0 - x, me.1 - y);
            let far = dx.hypot(dy).max(1.0);
            self.hit_player((dx / far, dy / far), events);
        }
        // Never seen: where they are drawn is where they are, then.
        if !self.place_bodies(&places, [(0.0, 0.0)]) {
            flock.birds = were;
        }
        self.moving = Some(Moving::Flock(flock));
    }

    /// The step of its turn a bird looks that way at: one of sixteen, for it to keep it
    /// from one tick to the next.
    fn bird_pose(&self, angle: f32) -> u32 {
        const WAYS: u32 = 16;
        let (fx, fy) = outward(self.lair.as_ref().expect("a boss has a lair").boss.facing);
        let turned = (angle - fy.atan2(fx)).rem_euclid(TAU);
        (turned * WAYS as f32 / TAU).round() as u32 % WAYS * (POSES / WAYS)
    }
}

#[cfg(test)]
impl Arena {
    fn the_flock(&self) -> Option<&Flock> {
        if let Some(Moving::Flock(flock)) = &self.moving { Some(flock) } else { None }
    }

    /// How far from its place the bird the farthest from it is drawn, in cells.
    pub(crate) fn astray(&self) -> f32 {
        let Some(flock) = self.the_flock() else { return 0.0 };
        let standing = (0..self.body_count()).filter(|&b| self.body_box(b).is_some());
        let off = standing.map(|b| {
            let ((x, y), (px, py)) = (flock.birds[b].0, self.points(b).0);
            (x - px).hypot(y - py)
        });
        off.fold(0.0, f32::max)
    }

    /// Where someone who reads the shape goes, once they have seen it for so long: off the
    /// way of the arrow, out by the gap of the ring, to the hole of the wall.
    pub(crate) fn way_out_of_the_flock(&self, reacts: u64) -> Option<(f32, f32)> {
        let flock = self.the_flock().filter(|f| self.tick >= f.since + reacts)?;
        let room = self.lair.as_ref()?.room;
        let me = (self.player.x, self.player.y);
        let (dx, dy) = (me.0 - flock.from.0, me.1 - flock.from.1);
        let (sin, cos) = flock.way.sin_cos();
        let unit = |(x, y): (f32, f32)| {
            let far = x.hypot(y).max(1e-3);
            (x / far, y / far)
        };
        match flock.shape {
            Shape::Ball => None,
            Shape::Arrow => {
                let (ahead, aside) = (dx * cos + dy * sin - flock.gone, -dx * sin + dy * cos);
                // Toward the side with room, if they are right in the middle.
                let (cx, cy) = middle(room);
                // One side for good when they are on the very line.
                let to_the_middle = -(me.0 - cx) * -sin - (me.1 - cy) * cos;
                let to_the_middle = if to_the_middle.abs() > 2.0 { to_the_middle } else { 1.0 };
                let side = if aside.abs() > 2.0 { aside } else { to_the_middle };
                (ahead > -LONG && aside.abs() < 78.0).then_some((-sin * side.signum(), cos * side.signum()))
            }
            Shape::Ring => {
                let angle = flock.gap * TAU + 0.25;
                let gap = (flock.from.0 + 116.0 * angle.cos() - me.0, flock.from.1 + 116.0 * angle.sin() - me.1);
                (dx.hypot(dy) < RING.0 + 18.0).then_some(unit(gap))
            }
            Shape::Wall => {
                let wide = room.2 - room.0 >= room.3 - room.1;
                let (low, high) = if wide { (room.1, room.3) } else { (room.0, room.2) };
                let (low, high) = (low as f32 + FROM_WALLS, high as f32 - FROM_WALLS);
                let hole = low + flock.gap * (high - low - HOLE) + HOLE / 2.0;
                let off = hole - if wide { me.1 } else { me.0 };
                let passed = dx * cos + dy * sin < flock.gone - 16.0;
                let way = if wide { (0.0, off.signum()) } else { (off.signum(), 0.0) };
                (!passed).then_some(if off.abs() < 5.0 { (0.0, 0.0) } else { way })
            }
        }
    }
}
