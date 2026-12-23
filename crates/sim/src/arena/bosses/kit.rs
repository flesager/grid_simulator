// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays the bosses of the kit: goes through the steps of their fight.

use super::NICHES;
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events, Zone};
use crate::boss::bakunawa::POSES;
use crate::boss::kit::{Do, Ground, Move, Play, Recipe, Shot, Stage};
use crate::boss::{Act, BossKind, Memory, Mood, Role};
use crate::tuning::{PLANTED_LEANS, SHOT_LEVELS};
use std::f32::consts::{PI, TAU};

/// A wind over some ground of a boss's room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    pub zone: Zone,
    /// In cells per tick.
    pub push: (f32, f32),
    /// It blows from one tick to another.
    pub from: u64,
    pub until: u64,
}

impl Arena {
    /// The winds that blow, or are about to.
    pub fn winds(&self) -> &[Wind] {
        &self.winds
    }

    /// It acts for one tick; what it does next.
    pub(super) fn run_kit(&mut self, recipe: &'static Recipe, play: Play, tick: u64, events: &mut Events) -> Play {
        self.shake_off(self.is_by_its_parts(PLANTED_LEANS));
        self.winds.retain(|w| tick < w.until);
        let mut play = self.next_step(recipe, play, tick);
        if let Some(rule) = recipe.rule {
            rule(self, &mut play, tick, events);
        }
        let Some(step) = recipe.step(play) else { return play };
        let since = ((tick - play.from) as f32 * recipe.stages[play.stage].pace) as u64;
        let before = ((tick - play.from) as f32 - 1.0) * recipe.stages[play.stage].pace;
        for timed in step.does {
            // Each of its ticks at its own pace: none is skipped.
            let first = if tick == play.from { 0 } else { before as u64 + 1 };
            if (first..=since).any(|t| timed.is_due(t)) {
                self.kit_does(timed.does);
            }
        }
        match step.moves {
            Move::Still => {}
            Move::Swing { .. } => {
                let done = (tick - play.from) as f32 / (play.until - play.from) as f32;
                // As a pendulum: all the way, by the end of the step.
                let speed = play.swings / (play.until - play.from) as f32 * PI / 2.0 * (PI * done).sin();
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let way = if room.2 - room.0 >= room.3 - room.1 { (play.way, 0) } else { (0, play.way) };
                self.move_boss(way, speed, false, events);
            }
            Move::Turn { every, ahead, beside } => {
                if (tick - play.from).is_multiple_of(every) {
                    self.turn_toward(ahead, beside, events);
                }
            }
        }
        play
    }

    /// The step after this one if it is over, or the first of the next stage once
    /// it lost enough.
    fn next_step(&self, recipe: &'static Recipe, play: Play, tick: u64) -> Play {
        let boss = self.boss.as_ref().expect("a boss");
        let colored = boss.parts(Role::Limb).chain(boss.parts(Role::Core));
        let standing = colored.filter(|&i| !self.structures[i].is_broken()).count();
        let stage = recipe.stages.iter().position(|s| standing >= s.standing).unwrap_or(recipe.stages.len() - 1);
        let begins = |step: usize| {
            let Stage { steps, pace, .. } = &recipe.stages[stage];
            let until = tick + (steps[step].lasts as f32 / pace).max(1.0) as u64;
            // To the end it is the farther from.
            let (way, swings) = match steps[step].moves {
                Move::Swing { margin } => self.swing_from_here(margin),
                _ => (play.way, play.swings),
            };
            Play { stage, step, from: tick, until, way, swings, ..play }
        };
        if stage != play.stage {
            begins(0)
        } else if tick < play.until {
            play
        } else {
            begins(play.step.wrapping_add(1) % recipe.stages[stage].steps.len())
        }
    }

    /// The way to the farther end of its room, along the long way, and how far it
    /// can go there, so many cells left before the wall.
    fn swing_from_here(&self, margin: f32) -> (i64, f32) {
        let ((x0, y0, x1, y1), room) = (self.boss_box(), self.lair.as_ref().expect("a boss has a lair").room);
        let (before, after) = if room.2 - room.0 >= room.3 - room.1 {
            (x0 as f32 - room.0 as f32, room.2 as f32 - x1 as f32)
        } else {
            (y0 as f32 - room.1 as f32, room.3 as f32 - y1 as f32)
        };
        if after >= before { (1, (after - margin).max(0.0)) } else { (-1, (before - margin).max(0.0)) }
    }

    /// Whether waves can hurt this part of it now: open in this step, and its core
    /// only once its limbs are gone.
    pub(super) fn is_open_now(&self, i: usize) -> bool {
        let Some(boss) = self.boss.as_ref() else { return false };
        let (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) = (boss.kind, boss.mood) else { return false };
        let core = boss.parts(Role::Core).any(|c| c == i);
        let open = recipe.step(play).map_or(&[][..], |step| step.open);
        !(core && self.limbs_left() > 0) && open.iter().any(|name| boss.named(name).any(|n| n == i))
    }

    fn kit_does(&mut self, does: Do) {
        let (cx, cy) = super::middle(self.boss_box());
        match does {
            Do::Ring { count, shot, ahead } => {
                let (x, y) = self.player_in(ahead);
                let toward = (y - cy).atan2(x - cx);
                (0..count).for_each(|k| self.throw_shot((cx, cy), toward + k as f32 * TAU / count as f32, shot));
            }
            Do::Shoot { from, shot, ahead } => {
                let (px, py) = self.player_in(ahead);
                let part = self.boss.as_ref().expect("a boss").named(from).find(|&i| !self.structures[i].is_broken());
                if let Some((x, y)) = part.map(|i| self.structures[i].center()) {
                    self.throw_shot((x, y), (py - y).atan2(px - x), shot);
                }
            }
            Do::Strike { ground, after } => {
                let zone = self.zone_of(ground);
                self.call_strike(zone, after);
            }
            Do::Wind { ground, after, lasts, strong } => {
                let zone = self.zone_of(ground);
                let (dx, dy) = match zone {
                    Zone::Lane { from, to, .. } => (to.0 - from.0, to.1 - from.1),
                    _ => {
                        let (_, angle) = self.points();
                        (angle.cos(), angle.sin())
                    }
                };
                let long = dx.hypot(dy).max(0.01);
                let from = self.tick + after;
                let push = (strong * dx / long, strong * dy / long);
                self.winds.push(Wind { zone, push, from, until: from + lasts });
            }
        }
    }

    /// Where the player is, or will be in so many ticks.
    fn player_in(&self, ahead: u64) -> (f32, f32) {
        if ahead > 0 { self.player_soon(ahead) } else { (self.player.x, self.player.y) }
    }

    /// Throws one that way from a point of the boss, once clear of it.
    fn throw_shot(&mut self, from: (f32, f32), angle: f32, shot: Shot) {
        let Shot { color, speed, radius, waits } = shot;
        if let Some(at) = self.way_out(from, angle, radius) {
            let thrown = Projectile::new(at, (speed * angle.cos(), speed * angle.sin()), SHOT_LEVELS[color]);
            self.projectiles.push(thrown.of_radius(radius).waiting(waits));
        }
    }

    /// The point it turns round, in map cells, and the way it points, in radians.
    fn points(&self) -> ((f32, f32), f32) {
        let boss = self.boss.as_ref().expect("a boss");
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let (w, h) = boss.kind.size(lair.boss.facing);
        let (x, y) = boss.corner;
        let (fx, fy) = crate::structure::outward(lair.boss.facing);
        let turned = if let Memory::Turned(pose) = boss.memory { pose as f32 * TAU / POSES as f32 } else { 0.0 };
        ((x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0), fy.atan2(fx) + turned)
    }

    /// Some ground, now, on the map.
    fn zone_of(&self, ground: Ground) -> Zone {
        match ground {
            Ground::Lane { half, beside, across } => {
                let ((x, y), angle) = self.points();
                let (x, y) = (x - beside * angle.sin(), y + beside * angle.cos());
                let angle = if across { angle + PI / 2.0 } else { angle };
                // From wall to wall, the niches too, not in the rooms beyond.
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let [left, top] = [room.0, room.1].map(|v| v as f32 - NICHES);
                let [right, bottom] = [room.2, room.3].map(|v| v as f32 + NICHES);
                let (ux, uy) = (angle.cos(), angle.sin());
                let to_wall = |ux: f32, uy: f32| {
                    let across = if ux > 0.0 { right - x } else { left - x } / ux;
                    let along = if uy > 0.0 { bottom - y } else { top - y } / uy;
                    // Along an axis, the other one never ends it.
                    let far = |v: f32| if v.is_finite() { v.max(0.0) } else { f32::MAX };
                    far(across).min(far(along))
                };
                let (back, ahead) = (to_wall(-ux, -uy), to_wall(ux, uy));
                let ((x0, y0), (x1, y1)) = ((x - back * ux, y - back * uy), (x + ahead * ux, y + ahead * uy));
                Zone::Lane { from: (x0, y0), to: (x1, y1), half }
            }
        }
    }

    /// How far the winds push the player, in cells per tick: never out of the
    /// room.
    pub(super) fn blown(&self) -> (f32, f32) {
        let at = (self.player.x, self.player.y);
        let blows = |w: &&Wind| (w.from..w.until).contains(&self.tick) && w.zone.depth(at) > 0.0;
        let all = self.winds.iter().filter(blows);
        let (px, py) = all.fold((0.0, 0.0), |sum, w| (sum.0 + w.push.0, sum.1 + w.push.1));
        if self.is_in_the_lair(at.0 + 10.0 * px, at.1 + 10.0 * py) { (px, py) } else { (0.0, 0.0) }
    }

    /// Turns one step toward the player, or where they will be.
    fn turn_toward(&mut self, ahead: u64, beside: f32, events: &mut Events) {
        let (pivot, angle) = self.points();
        let (x, y) = self.player_in(ahead);
        let (dx, dy) = (x - pivot.0, y - pivot.1);
        let aims = dy.atan2(dx) - (beside / dx.hypot(dy).max(beside.abs() + 1.0)).asin();
        let off = (aims - angle + PI).rem_euclid(TAU) - PI;
        let Memory::Turned(pose) = self.boss.as_ref().expect("a boss").memory else { return };
        if off.abs() > TAU / POSES as f32 {
            let next = if off > 0.0 { pose + 1 } else { pose + POSES - 1 } % POSES;
            self.turn_round(pivot, next, |_| true, off > 0.0, None, events);
        }
    }
}
