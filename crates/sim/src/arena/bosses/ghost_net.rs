// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ghost Net: it drifts to the player, mouth first, and spits out what it
//! swallowed. Its bag is only open on its mouth; the wings shut on who goes in
//! and stays. A wing whose floats are gone hangs open; a wing torn off, the
//! net whirls and spits all around.

use super::Moved;
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::ghost_net::{
    Act, HALF_SHUT, SHUT, SIDES, SIZE, is_against_a_tip, is_before_the_mouth, is_in_the_mouth, is_past_the_tips, shift,
};
use crate::boss::{Memory, Role, drawn, turned};
use crate::footprint::{Footprint, Side};
use crate::structure::Structure;
use crate::tuning::{
    BOSS_TURNING, BOSS_TURNS_AFTER, BOSS_TURNS_FROM, BOTTLE_SPEED, BUOY_SPEED, BUOY_SWAY, NET_DRAG, NET_FAN, NET_GAPES,
    NET_LEAVES, NET_LURES, NET_MISSED, NET_NEAR, NET_OPENS, NET_RESTS, NET_RING, NET_RING_RESTS, NET_SHUTS, NET_SPARES,
    NET_SPEED, NET_SWAY, NET_SWAYS_EVERY, NET_WARNING, SHOT_LEVELS,
};

/// How far from its bag it is still the net at most, in cells, and how far out
/// of it what it spits can start.
const NET_REACHES: u32 = 120;
const OUT_OF_IT: u32 = 12;
/// What it spits, in turn: buoys, and bottles from this one on (see `catch`).
const BOTTLE: usize = 1;

impl Arena {
    /// The net acts for one tick; what it does next.
    pub(super) fn run_ghost_net(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        let held = !self.work_wings(act, tick);
        if !SIDES.iter().all(|s| self.stands(s.wing)) {
            return self.whirl(act, tick, events);
        }
        let caught = self.in_the_mouth();
        // A wing hangs open without its floats: nothing to fear in there.
        let bites = caught && self.can_shut();
        match act {
            // Out in time.
            Act::Luring { .. } | Act::Shutting if !caught => Act::Missed { until: tick + NET_MISSED },
            Act::Missed { until } if tick >= until => Act::Warning { at: tick + NET_WARNING, shuts: tick },
            Act::Luring { .. } | Act::Shutting if !bites => Act::Drifting { fires: tick + NET_RESTS / 2, shuts: tick },
            Act::Luring { at } if tick >= at => Act::Shutting,
            Act::Shutting => {
                let shut = matches!(self.boss.as_ref().expect("a boss").memory, Memory::Shut([SHUT, SHUT]));
                if !held && !shut {
                    return Act::Shutting;
                }
                // Shut, or held open by the player's own body: it bites.
                let (x, y) = self.forward();
                self.hit_player((x as f32, y as f32), events);
                Act::Drifting { fires: tick + NET_RESTS, shuts: tick + NET_RESTS }
            }
            Act::Drifting { shuts, .. } | Act::Warning { shuts, .. } if bites && tick >= shuts => {
                Act::Luring { at: tick + NET_LURES }
            }
            // Its mouth is full: it does not spit.
            Act::Drifting { .. } if bites => act,
            Act::Warning { at, shuts } if tick >= at => {
                self.spit(caught);
                Act::Drifting { fires: tick + NET_RESTS, shuts }
            }
            Act::Drifting { fires, shuts } => {
                let (side, away) = self.player_side();
                let before = self.is_in_front((side, away)) || self.player_on_the_net().is_some_and(is_past_the_tips);
                if !caught && !before {
                    // Beside it, one only has to see it turn.
                    self.face_player(side, away, events);
                    return Act::Drifting { fires: fires.max(tick + NET_WARNING), shuts };
                }
                let held = !caught && self.drift(tick, events);
                match () {
                    _ if tick >= fires => Act::Warning { at: tick + NET_WARNING, shuts },
                    // No longer than it takes to spit again.
                    _ if held => Act::Turning { side: self.player_flank(), until: fires.min(tick + BOSS_TURNING) },
                    _ => act,
                }
            }
            Act::Turning { until, .. } if tick >= until => Act::Drifting { fires: tick, shuts: tick },
            Act::Turning { side, until } => {
                if self.come_from(side, events) {
                    Act::Drifting { fires: tick + NET_WARNING, shuts: tick }
                } else {
                    Act::Turning { side, until }
                }
            }
            Act::Whirling { .. } => Act::Drifting { fires: tick, shuts: tick },
            Act::Warning { .. } | Act::Luring { .. } | Act::Missed { .. } => act,
        }
    }

    /// How much of its speed the player keeps: the mesh holds who is in the
    /// mouth of the net.
    pub(in crate::arena) fn drag(&self) -> f32 {
        if self.in_the_mouth() && self.can_shut() { NET_DRAG } else { 1.0 }
    }

    /// Whether both wings of the net have floats left to pull them.
    fn can_shut(&self) -> bool {
        SIDES.iter().all(|s| self.stands(s.floats))
    }

    /// Whether the player is in the mouth of the net, if that is the boss.
    fn in_the_mouth(&self) -> bool {
        self.player_on_the_net().is_some_and(is_in_the_mouth)
    }

    /// Where the player would be on the drawing of the net, if that is the
    /// boss and it is awake.
    fn player_on_the_net(&self) -> Option<(f32, f32)> {
        let boss = self.boss.as_ref().filter(|b| matches!(b.memory, Memory::Shut(_)) && b.is_awake())?;
        let (x, y) = (self.player.x - boss.corner.0 as f32, self.player.y - boss.corner.1 as f32);
        let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
        Some(match boss.facing {
            Side::Bottom => (x, y),
            Side::Top => (w - x, h - y),
            Side::Right => (w - y, x),
            Side::Left => (y, h - x),
        })
    }

    /// Whether any part of this name still stands.
    fn stands(&self, name: &'static str) -> bool {
        self.boss.as_ref().is_some_and(|b| b.named(name).any(|i| !self.structures[i].is_broken()))
    }

    /// Goes to the player, swaying. True if a wall keeps it from getting them
    /// in front of its mouth.
    fn drift(&mut self, tick: u64, events: &mut Events) -> bool {
        let (off, ahead) = self.player_from(self.bag());
        let (fx, fy) = self.forward();
        // Someone held against the rock by the tip of a wing: a step back, for
        // them to get out.
        let leaves = NET_LEAVES as f32;
        if self.player_on_the_net().is_some_and(|p| is_against_a_tip(p, leaves)) {
            self.move_boss((-fx, -fy), NET_SPEED, false, events);
            return false;
        }
        let beat = tick / NET_SWAYS_EVERY;
        let sway = if (beat / 2).is_multiple_of(2) { NET_SWAY } else { -NET_SWAY };
        let to = off + sway;
        let far = off.abs() > 2.0 * NET_SWAY;
        if to.abs() > 2.0 && (far || beat.is_multiple_of(2)) {
            let step = to.signum() as i64;
            let aside = if fx == 0 { (step, 0) } else { (0, step) };
            let held = self.move_boss(aside, NET_SPEED, false, events) == Moved::Blocked;
            let settled = tick >= self.boss.as_ref().expect("a boss").turns_from + NET_RESTS;
            if held && far && settled {
                return true;
            }
            if !held {
                return false;
            }
        }
        // Never so near a wall that nobody could get out between them.
        if ahead > NET_NEAR && self.has_way((fx, fy), NET_LEAVES) {
            self.move_boss((fx, fy), NET_SPEED, false, events);
        }
        false
    }

    /// Spits what it swallowed at the player, in a fan: slow blue buoys that
    /// sway, green bottles between them; more once a wing hangs. At who is
    /// `caught` in its mouth, so near, one bottle.
    fn spit(&mut self, caught: bool) {
        let (x, y) = self.structures[self.bag()].center();
        let toward = (self.player.y - y).atan2(self.player.x - x);
        if caught {
            return self.spit_that_way(BOTTLE, toward, 0.0);
        }
        let count = if self.can_shut() { 3 } else { 5 };
        for k in 0..count {
            // A bottle in the middle: a buoy sways past who does not move.
            self.spit_that_way(
                k + count / 2 + BOTTLE,
                toward + (k as f32 - (count - 1) as f32 / 2.0) * NET_FAN.to_radians(),
                0.0,
            );
        }
    }

    /// It lost a wing: spits all around, then turns by a quarter, and again.
    fn whirl(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        let facing = self.boss.as_ref().expect("a boss").facing;
        let Act::Whirling { at, to, .. } = act else {
            return Act::Whirling { at: tick + NET_RING_RESTS, to: facing, shows: false };
        };
        let turns = tick >= self.boss.as_ref().expect("a boss").turns_from;
        if facing != to && turns && !self.turn_boss(to) {
            // The player, or a rock, is in the way.
            let (side, away) = self.player_side();
            let near = away < BOSS_TURNS_FROM;
            let boss = self.boss.as_mut().expect("a boss");
            boss.flanked += 1;
            if boss.flanked >= BOSS_TURNS_AFTER {
                boss.flanked = 0;
                self.shove(side);
            }
            self.make_room(side, near, events);
        }
        if tick < at {
            return Act::Whirling { at, to, shows: tick + NET_WARNING >= at };
        }
        self.spit_around();
        let next = match facing {
            Side::Top => Side::Right,
            Side::Right => Side::Bottom,
            Side::Bottom => Side::Left,
            Side::Left => Side::Top,
        };
        Act::Whirling { at: tick + NET_RING_RESTS, to: next, shows: false }
    }

    fn spit_around(&mut self) {
        // Not twice the same ways.
        let first = self.tick as f32 * 0.1;
        for k in 0..NET_RING {
            self.spit_that_way(k, first + k as f32 * std::f32::consts::TAU / NET_RING as f32, NET_SPARES);
        }
    }

    /// Spits one thing that way, from where the line from its bag leaves the
    /// net: out of its mouth, or over its wings. Nothing if a wall is there, or
    /// the player nearer than `spares`: they could not see it come.
    fn spit_that_way(&mut self, k: usize, angle: f32, spares: f32) {
        let (cx, cy) = self.structures[self.bag()].center();
        let place = |far: u32| (cx + far as f32 * angle.cos(), cy + far as f32 * angle.sin());
        let last = (0..NET_REACHES).rev().find(|&far| self.is_in_the_net(place(far)));
        let out = last.map_or(0, |far| far + 1);
        let clear = |&(x, y): &(f32, f32)| self.has_room_to_fly(x, y);
        let Some(from) = (out..out + OUT_OF_IT).map(place).find(clear) else { return };
        if (self.player.x - from.0).hypot(self.player.y - from.1) >= spares {
            self.projectiles.push(catch(k, from, angle));
        }
    }

    /// Its bag, by number among the structures.
    fn bag(&self) -> usize {
        self.boss.as_ref().expect("a boss").parts(Role::Core).next().expect("a boss has a core")
    }

    /// Whether a part of the boss is there.
    fn is_in_the_net(&self, (x, y): (f32, f32)) -> bool {
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let (x, y) = (x as usize, y as usize);
        let boss = self.boss.as_ref().expect("a boss");
        let mut standing = boss.every_part().map(|i| &self.structures[i]).filter(|s| !s.is_broken());
        standing.any(|s| s.covers_any((x, y, x + 1, y + 1)))
    }

    /// Moves each wing toward where it wants to be: shut on the player, fast
    /// behind one who got out; wide open before one who comes near; else half shut, its bag
    /// sheltered. One without its floats hangs open. False if something holds
    /// them.
    fn work_wings(&mut self, act: Act, tick: u64) -> bool {
        let Some(Memory::Shut(shut)) = self.boss.as_ref().map(|b| b.memory) else { return true };
        if !tick.is_multiple_of(if act == Act::Shutting { NET_SHUTS } else { NET_OPENS }) {
            return true;
        }
        let whole = SIDES.iter().all(|s| self.stands(s.wing));
        let near = self.player_on_the_net().is_some_and(|p| is_before_the_mouth(p, NET_GAPES));
        let wanted = |k: usize| match () {
            _ if !whole || !self.stands(SIDES[k].floats) => 0,
            _ if matches!(act, Act::Shutting | Act::Missed { .. }) => SHUT,
            _ if near => 0,
            _ => HALF_SHUT,
        };
        let step = |k: usize| {
            if shut[k] < wanted(k) { shut[k] + 1 } else { shut[k].saturating_sub((shut[k] > wanted(k)) as u32) }
        };
        let next = [step(0), step(1)];
        // One held by the rock does not hold the other.
        let ways = [next, [next[0], shut[1]], [shut[0], next[1]]];
        next == shut || ways.into_iter().filter(|&w| w != shut).any(|w| self.move_wings(shut, w))
    }

    /// Puts the wings, shut that far `from`, a step further or nearer, the
    /// player in their way pushed along: false, and nothing done, if something
    /// holds them.
    fn move_wings(&mut self, from: [u32; 2], shut: [u32; 2]) -> bool {
        let (Some(boss), Some(lair)) = (self.boss.as_ref(), self.lair.as_ref()) else { return false };
        let (facing, corner) = (boss.facing, boss.corner);
        let open = &lair.way(facing).2;
        // The parts of each wing, by number, as they would be.
        let moved = |k: usize| -> Vec<(usize, Structure)> {
            let of_it = |name| name == SIDES[k].wing;
            let parts = boss.parts.iter().zip(open).filter(|(p, _)| of_it(p.name) || p.hangs_on.is_some_and(of_it));
            let standing = parts.filter(|(p, _)| !self.structures[p.number].is_broken());
            let place = |c: (usize, usize)| {
                let (x, y) = drawn(c, SIZE, facing);
                let x = if k == 0 { x + shift(y, shut[0]) } else { x - shift(y, shut[1]) };
                let (x, y) = turned((x, y), SIZE, facing);
                (x + corner.0, y + corner.1)
            };
            standing.map(|(p, s)| (p.number, s.reshaped(place))).collect()
        };
        let wings = [moved(0), moved(1)];
        let mut player = self.player_cells();
        let on = |wing: &[(usize, Structure)], player| wing.iter().any(|(_, s)| s.covers_any(player));
        let touched = [on(&wings[0], player), on(&wings[1], player)];
        if touched[0] || touched[1] {
            // Along the rows of the drawing, the way the wing goes.
            let ((x0, y0), (x1, y1)) = (turned((0, 0), SIZE, facing), turned((1, 0), SIZE, facing));
            let way = if touched[0] { shut[0] as f32 - from[0] as f32 } else { from[1] as f32 - shut[1] as f32 };
            let (dx, dy) = (way * (x1 as f32 - x0 as f32), way * (y1 as f32 - y0 as f32));
            let (x, y) = (self.player.x + dx, self.player.y + dy);
            if touched == [true, true] || !self.fits(x, y) {
                return false;
            }
            let was = (self.player.x, self.player.y);
            (self.player.x, self.player.y) = (x, y);
            player = self.player_cells();
            if wings.iter().any(|w| on(w, player)) {
                (self.player.x, self.player.y) = was;
                return false;
            }
        }
        let mut others = self.structures.iter().filter(|s| !s.is_broken() && !s.is_of_a_boss());
        if others.any(|o| wings.iter().flatten().any(|(_, s)| s.overlaps(o))) {
            return false;
        }
        let wings: Vec<(usize, Structure)> = wings.into_iter().flatten().collect();
        wings.iter().for_each(|&(i, _)| self.clear_cells(i));
        for (i, s) in wings {
            self.structures[i].turn_into(s);
            self.fill_cells(i);
        }
        self.boss.as_mut().expect("a boss").memory = Memory::Shut(shut);
        true
    }
}

/// One of the things it swallowed, spat that way: buoys and bottles in turn.
fn catch(k: usize, from: (f32, f32), angle: f32) -> Projectile {
    let (speed, color) =
        if k.is_multiple_of(2) { (BUOY_SPEED, SHOT_LEVELS[0]) } else { (BOTTLE_SPEED, SHOT_LEVELS[1]) };
    let thrown = Projectile::new(from, (speed * angle.cos(), speed * angle.sin()), color);
    if k.is_multiple_of(2) { thrown.swaying(BUOY_SWAY) } else { thrown }
}

impl Structure {
    /// The same part once each of its cells has gone to its `place`.
    fn reshaped(&self, place: impl Fn((usize, usize)) -> (usize, usize)) -> Structure {
        let (shape, at) = Footprint::from_cells(self.cells().map(&place)).expect("a part has cells");
        let marks = self.marks().and_then(|(marks, (x, y))| {
            let (left, top) = (self.position().0 + x, self.position().1 + y);
            Footprint::from_cells(marks.cells().map(|(x, y)| place((x + left, y + top))))
        });
        self.with_shape(at, shape).of_a_boss(marks)
    }
}
