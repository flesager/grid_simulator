// SPDX-License-Identifier: GPL-3.0-or-later
//! The necks of the Hydra: two halves each, that turn round their joints; the stump a
//! cut one leaves, and what grows from it.

use super::Moving;
use crate::arena::{Arena, Wind, Zone};
use crate::boss::drawing::POSES;
use crate::boss::kit::Shot;
use crate::boss::kit::hydra::{NECKS, REACH, STUMPS, UPPER_AT, bodies_of};
use crate::structure::outward;
use std::f32::consts::{PI, TAU};

/// What they are doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NeckAct {
    Sways,
    /// One of them draws back, the ground it is about to strike shown: the second time in a
    /// row, always where they are going.
    Aims {
        again: bool,
    },
    Strikes,
}

/// How long a stump has before it grows back, in ticks: 6 s.
const GROWS_AFTER: u64 = 1080;
/// How long before a neck grows she blows who is among the roots away, how long it waits
/// for them at most, in ticks; how far that is before the stumps, in cells, and how
/// strong, in cells per tick.
const BLOWS: u64 = 200;
const WAITS: u64 = 200;
const ROOTS: f32 = 52.0;
const BREATH: f32 = 1.3;
/// How far from one another their heads are, in cells: the ship goes between two; and how
/// far they sway, all together, as weeds in a stream. Less where the room is narrow.
const HEADS_APART: f32 = 45.0;
const SWAYS: f32 = 26.0;
/// How much each half bends, in radians, and how far from straight ahead a neck goes.
const BENDS: f32 = 0.2;
/// From the root of a neck to the middle of its head, in cells, and half as wide as it is
/// and as a neck needs beside it.
const REACHES: f32 = 96.0;
const HALF_A_HEAD: f32 = 14.0;
const MOST: f32 = 1.05;
/// How fast they turn as they sway, and as they strike, in radians per tick.
const TURNS: f32 = 0.012;
const SNAPS: f32 = 0.09;
/// Half the width of the ground a head strikes, in cells, and how far beyond its nose.
const HALF: f32 = 13.0;
const BEYOND: f32 = 32.0;
/// What a neck leaves between it and a wall, in cells: the ship goes by.
const A_WAY: usize = 14;
/// How wide the venom that falls on them is, from its middle, in cells.
const PUDDLE: f32 = 24.0;
/// How far from its elbow the head of a neck is, in cells.
const HEADS_AT: f32 = 46.0;
/// What a head spits at who is out of its reach.
const VENOM: Shot = Shot { color: 1, speed: 0.75, radius: 4.5, waits: 30, bounces: 0 };

/// A neck, standing or not.
#[derive(Clone, Copy, Debug)]
struct Neck {
    /// The stump it grows from, and how far beside its middle; none while it is cut.
    place: Option<(usize, f32)>,
    /// The way its halves point, from straight ahead, in radians.
    low: f32,
    high: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Necks {
    necks: [Neck; 5],
    /// The tick each stump was laid bare at.
    bare: [Option<u64>; 3],
    /// The one that strikes, where to, whether they are out of its reach, and the last
    /// one that did.
    striker: Option<usize>,
    toward: f32,
    spits: bool,
    last: usize,
}

impl Necks {
    fn first() -> Self {
        let neck = |k: usize| Neck { place: (k < 3).then_some((k, 0.0)), low: 0.0, high: 0.0 };
        Self { necks: std::array::from_fn(neck), bare: [None; 3], striker: None, toward: 0.0, spits: false, last: 4 }
    }
}

impl Arena {
    fn the_necks(&self) -> Option<&Necks> {
        if let Some(Moving::Necks(all)) = &self.moving { Some(all) } else { None }
    }

    /// Whether a neck stands on the stump of this number among the structures: nothing
    /// hurts it then.
    pub(super) fn is_under_a_neck(&self, i: usize) -> bool {
        let boss = self.boss.as_ref().expect("a boss");
        let Some(stump) = STUMPS.iter().position(|name| boss.named(name).any(|n| n == i)) else { return false };
        let first = |k: &Necks| {
            k.necks
                .iter()
                .enumerate()
                .any(|(n, neck)| neck.place.is_some_and(|p| p.0 == stump) && self.stands(NECKS[n]))
        };
        self.the_necks().map_or_else(|| self.stands(NECKS[stump]), first)
    }

    /// The share of its time a bare stump has left before it grows, by number among the
    /// structures.
    pub fn stump_left(&self, i: usize) -> Option<f32> {
        let boss = self.boss.as_ref()?;
        let stump = STUMPS.iter().position(|name| boss.named(name).any(|n| n == i))?;
        let bare = self.the_necks()?.bare[stump]?;
        Some(1.0 - (self.tick.saturating_sub(bare)) as f32 / GROWS_AFTER as f32)
    }

    /// They move for a tick: `begins` as an act does.
    pub(crate) fn move_necks(&mut self, act: NeckAct, begins: bool, lasts: u64) {
        let moving = if let Some(Moving::Necks(all)) = self.moving.take() { Some(all) } else { None };
        let mut all = moving.unwrap_or_else(Necks::first);
        let tick = self.tick;
        self.count_stumps(&mut all);
        let me = (self.player.x, self.player.y);
        if begins {
            match act {
                NeckAct::Sways => all.striker = None,
                NeckAct::Aims { again } => self.aim_a_neck(&mut all, lasts, again),
                NeckAct::Strikes => {
                    if let Some(k) = all.striker.filter(|_| all.spits) {
                        let [_, high] = bodies_of(k);
                        // From its mouth.
                        let ((x, y), way) = self.points(high);
                        let from = (x + HEADS_AT * way.cos(), y + HEADS_AT * way.sin());
                        let angle = (me.1 - from.1).atan2(me.0 - from.0);
                        self.throw_shot(high, from, angle, VENOM);
                    }
                }
            }
        }
        // One tick in two: twice as far.
        if !tick.is_multiple_of(2) {
            self.moving = Some(Moving::Necks(all));
            return;
        }
        let was = all.clone();
        let heads = self.places_of_the_heads(&all);
        for (k, neck) in all.necks.iter_mut().enumerate() {
            let Some((stump, aside)) = neck.place else { continue };
            // Straight to the place of its head, in two bends that make up for each other.
            let straight = -((heads[k] - self.beside_the_middle(stump, aside)) / REACHES).clamp(-0.9, 0.9).asin();
            let bends = BENDS * (tick as f32 * 0.017 + k as f32 * 0.2).sin();
            let sways = (straight + bends, straight - bends * UPPER_AT / (REACHES - UPPER_AT));
            let (low, high, fast) = match act {
                _ if all.striker != Some(k) || all.spits => (sways.0, sways.1, TURNS),
                // Folded, then straight.
                NeckAct::Aims { .. } => {
                    let side = if all.toward > 0.0 { -1.0 } else { 1.0 };
                    (all.toward + 0.75 * side, all.toward - 0.85 * side, 2.0 * TURNS)
                }
                _ => (all.toward, all.toward, SNAPS),
            };
            let turn = |from: f32, to: f32| from + (to.clamp(-MOST, MOST) - from).clamp(-2.0 * fast, 2.0 * fast);
            (neck.low, neck.high) = (turn(neck.low, low), turn(neck.high, high));
        }
        self.keep_in_the_room(&was, &mut all);
        if !self.place_necks(&all) {
            // Held by someone against the rock: they wait.
            all.necks = was.necks;
        }
        self.moving = Some(Moving::Necks(all));
    }

    /// What was cut since, and what grows.
    fn count_stumps(&mut self, all: &mut Necks) {
        for (k, name) in NECKS.into_iter().enumerate() {
            let Some((stump, _)) = all.necks[k].place.filter(|_| !self.stands(name)) else { continue };
            all.necks[k].place = None;
            if all.striker == Some(k) {
                // Its head does not come down.
                all.striker = None;
                self.strikes.clear();
            }
            let held = all.necks.iter().any(|n| n.place.is_some_and(|p| p.0 == stump));
            if !held && self.stands(STUMPS[stump]) {
                all.bare[stump] = Some(self.tick);
            }
        }
        for (stump, name) in STUMPS.into_iter().enumerate() {
            if !self.stands(name) {
                all.bare[stump] = None;
            }
            let Some(bare) = all.bare[stump] else { continue };
            // Nobody among the roots as one grows, or they would be held there: she blows
            // them out first, and it waits for them.
            if self.tick == bare + GROWS_AFTER - BLOWS {
                self.blow_them_out();
            }
            let there = self.is_among_the_roots() && self.tick < bare + GROWS_AFTER + WAITS;
            if self.tick < bare + GROWS_AFTER || there {
                continue;
            }
            // Two in its place, as long as there are five at most.
            let free: Vec<usize> = (0..NECKS.len()).filter(|&k| all.necks[k].place.is_none()).take(2).collect();
            let before = all.clone();
            for (n, &k) in free.iter().enumerate() {
                let aside = if free.len() == 2 { [-9.0, 9.0][n] } else { 0.0 };
                all.necks[k] = Neck { place: Some((stump, aside)), low: 0.0, high: 0.0 };
            }
            let parts: Vec<usize> = free.iter().flat_map(|&k| self.parts_of_a_neck(k)).collect();
            parts.iter().for_each(|&i| self.structures[i].grow_back(0.0));
            if self.place_necks(all) {
                all.bare[stump] = None;
            } else {
                // Someone is there: a moment later.
                parts.iter().for_each(|&i| self.structures[i].fall());
                *all = before;
            }
        }
    }

    /// How far a neck starts beside the middle of the trunk, in cells.
    fn beside_the_middle(&self, stump: usize, aside: f32) -> f32 {
        35.0 * (stump as f32 - 1.0) + aside
    }

    /// How far beside the middle of the trunk each head is now: in the order of their roots,
    /// evenly over the room, for none to cross another nor to shut the way between two.
    fn places_of_the_heads(&self, all: &Necks) -> [f32; 5] {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let trunk = &self.boss.as_ref().expect("a boss").bodies[0];
        let (sx, sy) = {
            let (fx, fy) = self.ahead_of_the_trunk();
            (fy, -fx)
        };
        let (tx, ty) = (trunk.corner.0 as f32 + trunk.pivot.0, trunk.corner.1 as f32 + trunk.pivot.1);
        // Its walls, on each side of the trunk.
        let beside = |x: usize, y: usize| (x as f32 - tx) * sx + (y as f32 - ty) * sy;
        let (a, b) = (beside(room.0, room.1), beside(room.2, room.3));
        let spare = HALF_A_HEAD + A_WAY as f32;
        let (low, high) = (a.min(b) + spare, a.max(b) - spare);
        let mut order: Vec<(f32, usize)> = (0..NECKS.len())
            .filter_map(|k| all.necks[k].place.map(|(stump, aside)| (self.beside_the_middle(stump, aside), k)))
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let between = order.len().saturating_sub(1) as f32;
        let apart = HEADS_APART.min((high - low) / between.max(1.0));
        let room_to_sway = ((high - low - between * apart) / 2.0).clamp(0.0, SWAYS);
        let sways = room_to_sway * (self.tick as f32 * 0.011).sin();
        // Where the roots are, if the room lets them: one alone is before its stump.
        let mean = order.iter().map(|o| o.0).sum::<f32>() / order.len().max(1) as f32;
        let half = between * apart / 2.0 + room_to_sway;
        let middle = mean.clamp((low + half).min((low + high) / 2.0), (high - half).max((low + high) / 2.0));
        let mut heads = [0.0; 5];
        for (rank, (_, k)) in order.into_iter().enumerate() {
            heads[k] = middle + (rank as f32 - between / 2.0) * apart + sways;
        }
        heads
    }

    /// The ground before the stumps, as wide as they are together: from their tips on.
    fn roots(&self) -> Zone {
        let (fx, fy) = self.ahead_of_the_trunk();
        let (x, y) = self.root_of(Neck { place: Some((1, 0.0)), low: 0.0, high: 0.0 });
        let at = |far: f32| (x + far * fx, y + far * fy);
        Zone::Lane { from: at(-34.0), to: at(ROOTS), half: 58.0 }
    }

    fn is_among_the_roots(&self) -> bool {
        self.roots().depth((self.player.x, self.player.y)) > 0.0
    }

    /// A breath, seen as a wind, from the stumps on, until a neck grows.
    fn blow_them_out(&mut self) {
        let (fx, fy) = self.ahead_of_the_trunk();
        let (from, until) = (self.tick, self.tick + BLOWS + WAITS);
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        self.winds.push(Wind { zone: self.roots(), push: (BREATH * fx, BREATH * fy), from, until, room });
    }

    fn parts_of_a_neck(&self, neck: usize) -> Vec<usize> {
        let boss = self.boss.as_ref().expect("a boss");
        let bodies = bodies_of(neck);
        boss.parts.iter().filter(|p| bodies.contains(&p.body)).map(|p| p.number).collect()
    }

    /// The one that can, not the one that just did if there is another: at the player,
    /// or where they are going one time in two.
    fn aim_a_neck(&mut self, all: &mut Necks, lasts: u64, again: bool) {
        let ahead = if (self.tick / 64).is_multiple_of(2) && !again { 0 } else { lasts };
        let (x, y) = self.player_soon_at(ahead);
        let (fx, fy) = self.ahead_of_the_trunk();
        let off = |(rx, ry): (f32, f32)| {
            let (dx, dy) = (x - rx, y - ry);
            ((fx * dy - fy * dx).atan2(dx * fx + dy * fy), dx.hypot(dy))
        };
        let standing: Vec<usize> = (0..NECKS.len()).filter(|&k| all.necks[k].place.is_some()).collect();
        let others = standing.iter().filter(|&&k| k != all.last || standing.len() == 1);
        let Some((&k, (angle, far))) =
            others.map(|k| (k, off(self.root_of(all.necks[*k])))).min_by(|a, b| a.1.0.abs().total_cmp(&b.1.0.abs()))
        else {
            // Not one left: her venom still falls, until the last stump is closed.
            all.striker = None;
            self.call_strike(Zone::Disc { at: (x, y), radius: PUDDLE }, lasts);
            return;
        };
        (all.striker, all.last, all.toward) = (Some(k), k, angle);
        all.spits = far > REACH + BEYOND || angle.abs() > MOST + 0.25;
        if all.spits {
            // Venom falls where they are, or will be, beside her too, where no head turns.
            self.call_strike(Zone::Disc { at: (x, y), radius: PUDDLE }, lasts);
        } else {
            let (rx, ry) = self.root_of(all.necks[k]);
            let (sin, cos) = (fy.atan2(fx) + angle).sin_cos();
            let far = REACH + BEYOND;
            let zone = Zone::Lane { from: (rx, ry), to: (rx + far * cos, ry + far * sin), half: HALF };
            self.call_strike(zone, lasts);
        }
    }

    /// The way its front is, one cell long.
    fn ahead_of_the_trunk(&self) -> (f32, f32) {
        outward(self.boss.as_ref().expect("a boss").facing)
    }

    /// Where a neck starts from.
    fn root_of(&self, neck: Neck) -> (f32, f32) {
        let (stump, aside) = neck.place.expect("a neck that stands");
        // As the first neck of that stump is drawn.
        let home = self.lair.as_ref().expect("a boss has a lair").boss.bodies[bodies_of(stump)[0]];
        let (fx, fy) = self.ahead_of_the_trunk();
        // Beside: to its left as it is drawn.
        let (sx, sy) = (fy, -fx);
        let at = (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1);
        (at.0 + aside * sx, at.1 + aside * sy)
    }

    /// Where the bodies of a neck go, and the step of their turn.
    fn places_of(&self, k: usize, neck: Neck) -> [(usize, (f32, f32), u32); 2] {
        let (rx, ry) = self.root_of(neck);
        let (fx, fy) = self.ahead_of_the_trunk();
        let (sin, cos) = (fy.atan2(fx) + neck.low).sin_cos();
        let elbow = (rx + UPPER_AT * cos, ry + UPPER_AT * sin);
        let pose = |angle: f32| (angle.rem_euclid(TAU) * POSES as f32 / TAU).round() as u32 % POSES;
        let [low, high] = bodies_of(k);
        [(low, (rx, ry), pose(neck.low)), (high, elbow, pose(neck.high))]
    }

    /// One that would go into the rock, or shut the way along a wall, stays as it was.
    fn keep_in_the_room(&self, was: &Necks, all: &mut Necks) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        for k in 0..NECKS.len() {
            if all.necks[k].place.is_none() {
                continue;
            }
            let fits = |neck: Neck| {
                self.places_of(k, neck).into_iter().all(|(b, at, pose)| {
                    let parts = self.body_at(b, at, pose).0;
                    let leaves_a_way = parts.iter().all(|(_, s)| {
                        let (x0, y0, x1, y1) = s.bounds();
                        x0 >= room.0 + A_WAY && y0 >= room.1 + A_WAY && x1 + A_WAY <= room.2 && y1 + A_WAY <= room.3
                    });
                    leaves_a_way && self.is_off_the_rock(&parts)
                })
            };
            if !fits(all.necks[k]) {
                all.necks[k] = was.necks[k];
            }
        }
    }

    /// All of them at once: they go over one another.
    fn place_necks(&mut self, all: &Necks) -> bool {
        let mut places = Vec::new();
        for (k, neck) in all.necks.iter().enumerate().filter(|(_, n)| n.place.is_some()) {
            places.extend(self.places_of(k, *neck));
        }
        let pushes = (0..8).flat_map(|far| {
            (0..16).map(move |a| {
                let ((sin, cos), far) = ((a as f32 * PI / 8.0).sin_cos(), [1, 2, 3, 5, 8, 12, 18, 26][far] as f32);
                (far * cos, far * sin)
            })
        });
        self.place_bodies(&places, pushes)
    }
}
