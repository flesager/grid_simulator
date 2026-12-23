// SPDX-License-Identifier: GPL-3.0-or-later
//! The Eagle at the End of the Sky: all bone from the front, all feathers from
//! behind. It glides round the room, its back to who follows it; then stops
//! before the player and beats its wings: the gust pushes them away, and
//! feathers come with it. Its feathers gone, it falls, and pecks.

use super::{Moved, middle};
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::eagle::{ARMS, Act, TIPS};
use crate::boss::{Role, next};
use crate::footprint::Side;
use crate::structure::{Rect, outward};
use crate::tuning::{
    BOSS_TURNING, BOSS_TURNS_AFTER, EAGLE_BEATS, EAGLE_FACES, EAGLE_FEATHERS_EVERY, EAGLE_GLIDES, EAGLE_GUST,
    EAGLE_HEAVY, EAGLE_HOPS, EAGLE_KEEPS, EAGLE_LAME, EAGLE_LEGS, EAGLE_PECK, EAGLE_PECK_RESTS, EAGLE_PECK_SPEED,
    EAGLE_PECK_WARNING, EAGLE_REACH, EAGLE_SHEDS, EAGLE_SPEED, EAGLE_WARNING, FEATHER_SPEED, SHED_SPEED, SHOT_LEVELS,
};

/// How far to the side of the player its feathers fall in turn, in cells: on
/// them, then where they may dodge to.
const FALLS: [f32; 4] = [0.0, 24.0, -24.0, 0.0];
/// How near the edge of the room the gust stops pushing, in cells.
const EDGE: f32 = 8.0;
/// No feather starts nearer to the player, in cells.
const FEATHERS_SPARE: f32 = 24.0;
/// Half the width its beak strikes in, in cells: its wings only push.
const BEAK: f32 = 18.0;
/// How near its head sweeps aside who is in its way, in cells.
const SWEEPS: f32 = 6.0;
/// How far ahead of its box a feather starts, in cells.
const FEATHERS_FROM: f32 = 6.0;

impl Arena {
    /// The eagle acts for one tick; what it does next.
    pub(super) fn run_eagle(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        let (side, away) = self.player_side();
        let in_front = self.is_in_front((side, away));
        if self.limbs_left() == 0 {
            return self.run_fallen_eagle(act, tick, (side, away), events);
        }
        match act {
            Act::Gliding { legs, until } if legs == 0 || tick >= until => Act::Facing { until: tick + EAGLE_FACES },
            Act::Gliding { legs, until } => {
                if tick.is_multiple_of(EAGLE_SHEDS) {
                    self.shed_feather((tick / EAGLE_SHEDS) as usize);
                }
                if self.glide(tick, events) {
                    Act::Gliding { legs, until }
                } else {
                    Act::Gliding { legs: legs - 1, until }
                }
            }
            // Level with them first, as far as the walls let it: no corner is out
            // of the wind.
            Act::Facing { until } if in_front => {
                if tick < until && matches!(self.sidle(EAGLE_SPEED, events), Some(Moved::Step | Moved::Not)) {
                    act
                } else {
                    Act::Warning { at: tick + EAGLE_WARNING }
                }
            }
            // It cannot get round to them: off again.
            Act::Facing { until } if tick >= until => self.take_off(tick),
            Act::Facing { until } => {
                self.face_player_after(BOSS_TURNS_AFTER / 2, side, away, events);
                Act::Facing { until }
            }
            Act::Warning { at } if tick >= at => Act::Beating { until: tick + EAGLE_BEATS },
            Act::Beating { until } if tick >= until => self.take_off(tick),
            Act::Beating { until } => {
                let left = until - tick;
                if left.is_multiple_of(EAGLE_FEATHERS_EVERY) {
                    self.drop_feather((left / EAGLE_FEATHERS_EVERY) as usize);
                }
                act
            }
            Act::Warning { .. } => act,
            // Never without its feathers gone.
            Act::Fallen { .. }
            | Act::Rounding { .. }
            | Act::Aiming { .. }
            | Act::Pecking { .. }
            | Act::Drawing { .. } => self.take_off(tick),
        }
    }

    /// Off round the room, to so many walls, for so long at most.
    fn take_off(&self, tick: u64) -> Act {
        Act::Gliding { legs: EAGLE_LEGS, until: tick + EAGLE_GLIDES }
    }

    /// Flies on, and turns by a quarter once near a wall: false then. Lame, it
    /// drifts to the side of the wing that lost its blue feathers.
    fn glide(&mut self, tick: u64, events: &mut Events) -> bool {
        let (fx, fy) = self.forward();
        let speed = if self.lame_side().is_some() { EAGLE_SPEED * EAGLE_LAME } else { EAGLE_SPEED };
        // Who is in its way is swept aside, not carried off out of the room.
        let (side, away) = self.player_side();
        if side == self.boss.as_ref().expect("a boss").facing && away < SWEEPS {
            self.shove(self.player_flank());
        }
        if self.has_way((fx, fy), EAGLE_KEEPS) {
            // Three steps on, one aside.
            let aside = self.lame_side().filter(|_| tick.is_multiple_of(4)).map(|side| {
                let (x, y) = outward(side);
                (x as i64, y as i64)
            });
            if aside.is_some_and(|way| self.move_boss(way, speed, false, events) != Moved::Blocked)
                || self.move_boss((fx, fy), speed, false, events) != Moved::Blocked
            {
                return true;
            }
        }
        let boss = self.boss.as_ref().expect("a boss");
        let to = next(boss.facing);
        if tick < boss.turns_from {
            return true;
        }
        if self.turn_boss(to) {
            return false;
        }
        // The player, or a rock, is in the way of its wings: off toward the
        // middle, where there is room.
        let (side, _) = self.player_side();
        self.make_room(side, false, events);
        true
    }

    /// Rushes on: its beak strikes, its wings only push.
    fn peck(&mut self, body: usize, events: &mut Events) -> Moved {
        let strikes = self.player_from(body).0.abs() < BEAK;
        self.move_boss(self.forward(), EAGLE_PECK_SPEED, strikes, events)
    }

    /// The side it flies askew to: that of the only wing without its blue
    /// feathers.
    fn lame_side(&self) -> Option<Side> {
        let [left, right] = TIPS.map(|t| self.stands(t));
        // Drawn face down, its left wing is on the left.
        let left_side = next(self.boss.as_ref()?.facing);
        match (left, right) {
            (false, true) => Some(left_side),
            (true, false) => Some(next(next(left_side))),
            _ => None,
        }
    }

    /// The gust, while it beats its wings and the player is before it: how far
    /// it pushes them, in cells per tick. Half as strong without the blue
    /// feathers of a wing, and again without the others.
    pub(super) fn gust(&self) -> Option<(f32, f32)> {
        let boss = self.boss.as_ref().filter(|b| b.is_beating())?;
        let (x0, y0, x1, y1) = self.boss_box();
        let (x, y) = (self.player.x, self.player.y);
        let across = match boss.facing {
            Side::Top | Side::Bottom => (x0 as f32..x1 as f32).contains(&x),
            Side::Left | Side::Right => (y0 as f32..y1 as f32).contains(&y),
        };
        let (_, away) = self.sides().into_iter().find(|s| s.0 == boss.facing)?;
        let lost = TIPS.into_iter().filter(|&t| !self.stands(t)).count();
        let strength = EAGLE_GUST * 0.5f32.powi(lost as i32);
        let (fx, fy) = outward(boss.facing);
        // Never out of the room, by the way in: the fight would be over.
        let (left, top, right, bottom) = self.lair.as_ref()?.room;
        let (to_x, to_y) = (x + fx * EDGE, y + fy * EDGE);
        let stays = (left as f32..right as f32).contains(&to_x) && (top as f32..bottom as f32).contains(&to_y);
        (across && away >= 0.0 && stays).then_some((fx * strength, fy * strength))
    }

    /// Where the wind of its wings blows, while it beats them, for the
    /// display: from the front of its box to the end of the room (left, top,
    /// right, bottom), and the way it goes.
    pub fn wind(&self) -> Option<(Rect, Side)> {
        let boss = self.boss.as_ref().filter(|b| b.is_beating())?;
        let ((x0, y0, x1, y1), (left, top, right, bottom)) = (self.boss_box(), self.lair.as_ref()?.room);
        let blown = match boss.facing {
            Side::Top => (x0, top.min(y0), x1, y0),
            Side::Bottom => (x0, y1, x1, bottom.max(y1)),
            Side::Left => (left.min(x0), y0, x0, y1),
            Side::Right => (x1, y0, right.max(x1), y1),
        };
        Some((blown, boss.facing))
    }

    /// A feather comes down with the wind, the `k`-th before the last: toward
    /// the player or beside them.
    fn drop_feather(&mut self, k: usize) {
        let (x0, y0, x1, y1) = self.boss_box();
        let (fx, fy) = outward(self.boss.as_ref().expect("a boss").facing);
        let ahead = |near: usize, far: usize, way: f32| {
            if way > 0.0 { far as f32 + FEATHERS_FROM } else { near as f32 - FEATHERS_FROM }
        };
        let aside = FALLS[k % FALLS.len()];
        // Before its wings, level with the player.
        let at = if fx == 0.0 {
            ((self.player.x + aside).clamp(x0 as f32, x1 as f32), ahead(y0, y1, fy))
        } else {
            (ahead(x0, x1, fx), (self.player.y + aside).clamp(y0 as f32, y1 as f32))
        };
        self.fly_feather(k, at, (fx * FEATHER_SPEED, fy * FEATHER_SPEED));
    }

    /// In flight, it loses one now and then, toward who follows it.
    fn shed_feather(&mut self, k: usize) {
        let (x0, y0, x1, y1) = self.boss_box();
        let (cx, cy) = middle((x0, y0, x1, y1));
        let (fx, fy) = outward(self.boss.as_ref().expect("a boss").facing);
        let half = ((x1 - x0) as f32 * fx.abs() + (y1 - y0) as f32 * fy.abs()) / 2.0 + FEATHERS_FROM;
        let at = (cx - fx * half, cy - fy * half);
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        let far = dx.hypot(dy).max(1.0);
        // Behind its tail only.
        if dx * fx + dy * fy < 0.0 {
            self.fly_feather(k, at, (dx / far * SHED_SPEED, dy / far * SHED_SPEED));
        }
    }

    /// A feather starts from there, of a color it still has, the `k`-th in
    /// turn: not against the player, who could not see it come.
    fn fly_feather(&mut self, k: usize, at: (f32, f32), velocity: (f32, f32)) {
        let [blue, green, _] = SHOT_LEVELS;
        let of = |names: [&'static str; 2], color| names.iter().any(|n| self.stands(n)).then_some(color);
        let colors: Vec<f32> = [of(TIPS, blue), of(ARMS, green)].into_iter().flatten().collect();
        let Some(&color) = colors.get(k % colors.len().max(1)) else { return };
        let far = (self.player.x - at.0).hypot(self.player.y - at.1);
        if far >= FEATHERS_SPARE && self.has_room_to_fly(at.0, at.1) {
            self.projectiles.push(Projectile::new(at, velocity, color));
        }
    }

    /// It lost its feathers: on the ground, it turns to the player, hops to
    /// them, and pecks who is near its beak.
    fn run_fallen_eagle(&mut self, act: Act, tick: u64, player: (Side, f32), events: &mut Events) -> Act {
        let (side, away) = player;
        let in_front = self.is_in_front(player);
        let forward = self.forward();
        let body = self.boss.as_ref().expect("a boss").parts(Role::Core).next().expect("a core");
        match act {
            Act::Fallen { next } if !in_front => {
                self.face_player_after(EAGLE_HEAVY, side, away, events);
                Act::Fallen { next: next.max(tick + EAGLE_PECK_WARNING / 2) }
            }
            Act::Fallen { next } => {
                self.boss.as_mut().expect("a boss").flanked = 0;
                match self.sidle(EAGLE_HOPS, events) {
                    // A wall holds its wing: from another side.
                    Some(Moved::Blocked) if !self.lined_up(body) => {
                        return Act::Rounding { side: self.player_flank(), until: tick + BOSS_TURNING };
                    }
                    // Level with them, or as near as a wall lets it.
                    None | Some(Moved::Blocked) if away > EAGLE_REACH / 2.0 => {
                        self.move_boss(forward, EAGLE_HOPS, false, events);
                    }
                    _ => {}
                }
                if tick >= next && away < EAGLE_REACH && self.lined_up(body) {
                    Act::Aiming { at: tick + EAGLE_PECK_WARNING }
                } else {
                    act
                }
            }
            Act::Rounding { until, .. } if tick >= until => Act::Fallen { next: tick },
            Act::Rounding { side, .. } => {
                if self.come_from(side, events) {
                    Act::Fallen { next: tick + EAGLE_PECK_WARNING / 2 }
                } else {
                    act
                }
            }
            Act::Aiming { at } if tick >= at => Act::Pecking { left: EAGLE_PECK, gone: 0 },
            Act::Aiming { .. } => act,
            Act::Pecking { left, gone } => match self.peck(body, events) {
                Moved::Not => act,
                Moved::Step if left > 1 => Act::Pecking { left: left - 1, gone: gone + 1 },
                Moved::Step => Act::Drawing { left: gone + 1 },
                // A wing caught in the rock: from another side.
                Moved::Blocked if gone == 0 => Act::Rounding { side: self.player_flank(), until: tick + BOSS_TURNING },
                Moved::Blocked => Act::Drawing { left: gone },
            },
            Act::Drawing { left: 0 } => Act::Fallen { next: tick + EAGLE_PECK_RESTS },
            Act::Drawing { left } => match self.move_boss((-forward.0, -forward.1), EAGLE_SPEED, false, events) {
                Moved::Not => act,
                Moved::Step => Act::Drawing { left: left - 1 },
                Moved::Blocked => Act::Fallen { next: tick + EAGLE_PECK_RESTS },
            },
            // It just fell.
            _ => Act::Fallen { next: tick + EAGLE_PECK_RESTS },
        }
    }
}
