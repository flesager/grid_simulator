// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays the bosses of the kit: goes through the steps of their fight.

use crate::arena::projectiles::Projectile;
use crate::arena::winds::to_the_wall;
use crate::arena::{Arena, Events, Wind, Zone, unit};
use crate::boss::drawing::{POSES, turned_further};
use crate::boss::kit::{ASIDE, Do, GLOWS, Ground, Move, Play, Recipe, Shot, Stage};
use crate::boss::{Act, Body, BossKind, Mood, Part, Role};
use crate::structure::Rect;
use crate::tuning::{PLANTED_LEANS, SHOT_LEVELS};
use std::f32::consts::{PI, TAU};

/// The lock the lamps of a boss's room belong to: it has no door.
pub(crate) const LAMPS: usize = usize::MAX;

/// A part of a boss that acts in turn with others: a pipe, a vent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InTurn {
    /// Its number among the structures.
    pub body: usize,
    /// Its middle, in map cells, and its color.
    pub at: (f32, f32),
    pub color: Option<f32>,
    pub stands: bool,
    /// How near it is to act, from 0 to 1, once it shows it; and the ticks since it did.
    pub near: Option<f32>,
    pub since: Option<u64>,
    /// Whether waves can hurt it now.
    pub bare: bool,
}

impl Arena {
    /// It acts for one tick; what it does next.
    pub(super) fn run_kit(&mut self, recipe: &'static Recipe, play: Play, tick: u64, events: &mut Events) -> Play {
        let near = self.is_by_its_parts(PLANTED_LEANS);
        self.shake_off(near);
        let mut play = self.next_step(recipe, play, tick);
        if let Some(rule) = recipe.rule {
            rule(self, &mut play, tick, events);
        }
        let Some(step) = recipe.step(play) else { return play };
        // Its rule just chose another step: from the next tick on.
        if play.from > tick {
            return play;
        }
        let since = ((tick - play.from) as f32 * recipe.stages[play.stage].pace) as u64;
        let before = ((tick - play.from) as f32 - 1.0) * recipe.stages[play.stage].pace;
        for timed in step.does {
            // Each of its ticks at its own pace: none is skipped.
            let first = if tick == play.from { 0 } else { before as u64 + 1 };
            if (first..=since).any(|t| timed.is_due(t)) {
                self.kit_does(timed.does, recipe.stages[play.stage].pace, &mut play);
            }
        }
        match step.moves {
            // What it does is its own rule's.
            Move::Still | Move::Rule(_) | Move::Tune { .. } => {}
            Move::Swing { .. } => {
                let done = (tick - play.from) as f32 / (play.until - play.from) as f32;
                // As a pendulum: all the way, by the end of the step.
                let speed = play.swings / (play.until - play.from) as f32 * PI / 2.0 * (PI * done).sin();
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let way = if room.2 - room.0 >= room.3 - room.1 { (play.way, 0) } else { (0, play.way) };
                self.move_body(play.body, way, speed, false, events);
            }
            Move::Stalk { speed, ahead } => {
                let ((x, y), (cx, cy)) = (self.player_in(ahead), self.body_middle(play.body));
                let (dx, dy) = (x - cx, y - cy);
                // The longer way first, by jerks, as such machines go.
                let way = if dx.abs() > dy.abs().max(2.0) {
                    (dx.signum() as i64, 0)
                } else {
                    (0, if dy.abs() > 2.0 { dy.signum() as i64 } else { 0 })
                };
                if way != (0, 0) {
                    self.move_body(play.body, way, speed, false, events);
                }
            }
            Move::Leap { by } => {
                let share = (since as f32 / by as f32).min(1.0);
                let (from, to) = (play.left, play.aimed);
                let at = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
                let (cx, cy) = self.body_middle(play.body);
                self.shift_body(play.body, ((at.0 - cx).round() as i64, (at.1 - cy).round() as i64));
            }
            Move::Prowl { speed, far } => {
                self.turn_by(play.body, 3, 0, 0.0, false, events);
                let ((x, y), (cx, cy)) = ((self.player.x, self.player.y), self.body_middle(play.body));
                let (dx, dy) = (x - cx, y - cy);
                let away = dx.hypot(dy).max(1.0);
                // Round them, and nearer or farther.
                let back = ((away - far) * 0.04).clamp(-1.0, 1.0);
                let way = play.way as f32;
                self.step_toward(
                    play.body,
                    (-dy / away * way + dx / away * back, dx / away * way + dy / away * back),
                    speed,
                    events,
                );
            }
            Move::Flock(shape) => {
                let pace = recipe.stages[play.stage].pace;
                let done = (tick - play.from) as f32 * pace / step.lasts as f32;
                self.fly_as(shape, step.warns, done, pace, events);
            }
            Move::Rails { speed, backward } => self.run_on_rails(speed, backward, events),
            Move::Necks(act) => self.move_necks(act, tick == play.from, play.until - play.from),
            Move::Flutter { speed } => {
                let ((x, y), (cx, cy)) = (play.prey, self.body_middle(play.body));
                let (dx, dy) = (x - cx, y - cy);
                let far = dx.hypot(dy);
                // Never straight: it sways as it goes.
                let sway = 0.9 * (tick as f32 * 0.05).sin();
                let (sin, cos) = (dy.atan2(dx) + sway).sin_cos();
                let fast = speed.min(far * 0.05) * recipe.stages[play.stage].pace;
                // Whole cells at a time, one tick in so many.
                const EVERY: u64 = 4;
                if tick.is_multiple_of(EVERY) && far > 4.0 {
                    let by = fast * EVERY as f32;
                    self.shift_body(play.body, ((cos * by).round() as i64, (sin * by).round() as i64));
                }
            }
            Move::Bolt { speed } => {
                self.turn_by(play.body, 8, 0, 0.0, true, events);
                let (cx, cy) = self.body_middle(play.body);
                let (dx, dy) = (cx - self.player.x, cy - self.player.y);
                let away = dx.hypot(dy).max(1.0);
                self.step_toward(play.body, (dx / away, dy / away), speed, events);
            }
            Move::Hide { every } => {
                if (tick - play.from).is_multiple_of(every) {
                    self.turn_by(play.body, 1, 0, 0.0, true, events);
                }
            }
            Move::Rear => self.rear(&mut play, tick),
            Move::Gallop { to, speed } => {
                let speed = speed * recipe.stages[play.stage].pace;
                self.gallop(&mut play, to, speed, tick);
            }
            Move::Settle { ahead } if tick == play.from => self.settle_its_way(&mut play, ahead),
            Move::Settle { .. } => {}
            Move::Roll { speed } => {
                let speed = speed * recipe.stages[play.stage].pace;
                self.roll(&mut play, speed, tick);
            }
            Move::Lope { speed } => {
                let (body, way) = (play.body, play.way as f32);
                if tick == play.from {
                    self.takes_its_mark(&mut play, body);
                }
                let speed = speed * recipe.stages[play.stage].pace;
                self.lap(&mut play, body, speed, way);
            }
            Move::Eye { ahead, .. } => {
                let body = play.body;
                if tick == play.from {
                    self.settle_a_run(&mut play, body, ahead);
                }
                self.turn_to_its_way(&play, body, 4);
            }
            Move::Dash { speed, .. } => {
                let (speed, body) = (speed * recipe.stages[play.stage].pace, play.body);
                if self.run_on(&mut play, body, speed, 4) {
                    play.until = tick + 1;
                }
                self.run_over(play.body, events);
            }
            Move::LineUp { speed, across } => {
                if tick == play.from {
                    self.choose_a_line(&mut play, across);
                }
                let speed = speed * recipe.stages[play.stage].pace;
                self.line_up(&mut play, speed);
            }
            Move::Hum { .. } | Move::Own { .. } | Move::Pack { .. } => {}
            Move::Meet { speed, .. } => {
                let speed = speed * recipe.stages[play.stage].pace;
                if self.rush_together(&mut play, speed, events) {
                    play.until = tick + 1;
                }
            }
            Move::Part { speed } => self.part(&mut play, speed),
            Move::Crouch if tick == play.from => self.settle_a_mast(&mut play),
            Move::Crouch => {}
            Move::LeapToTheMast => self.leap_to_the_mast(&mut play, tick, events),
            Move::AimAtAMesh { radius, after } if tick == play.from => self.settle_a_mesh(&mut play, radius, after),
            Move::AimAtAMesh { .. } => {}
            Move::HopToTheMesh => self.hop_to_the_mesh(&mut play, tick),
            Move::Drive { speed } => self.drive_the_cart(since as f32 * speed, events),
            Move::Walk { speed } => self.walk_the_man(speed * recipe.stages[play.stage].pace, events),
            Move::Kite(act) => self.fly_the_kite(&mut play, act, tick),
            Move::Spin { every, steps } => {
                // One more each time one is due, at its pace.
                let done = |ticks: f32| (ticks.max(0.0) as u64 / every).min(steps);
                let pace = recipe.stages[play.stage].pace;
                if done((tick - play.from) as f32 * pace) > done((tick - play.from) as f32 * pace - pace) {
                    let next = turned_further(self.boss.as_ref().expect("a boss").bodies[play.body].pose, 1);
                    self.turn_round(play.body, self.points(play.body).0, next, |_| true, None, events);
                }
            }
            Move::Sway { every, most } => {
                let pose = self.boss.as_ref().expect("a boss").bodies[play.body].pose;
                // How far it leans now, to one side or to the other.
                let half = POSES as i64 / 2;
                let leans = (pose as i64 + half).rem_euclid(POSES as i64) - half;
                if tick == play.from {
                    play.way = if leans > 0 { -1 } else { 1 };
                }
                if (tick - play.from).is_multiple_of(every) && leans != play.way * most as i64 {
                    let next = (pose as i64 + play.way).rem_euclid(POSES as i64) as u32;
                    self.turn_round(play.body, self.points(play.body).0, next, |_| true, None, events);
                }
            }
            Move::Turn { every, ahead, beside } => {
                if (tick - play.from).is_multiple_of(every) {
                    self.turn_by(play.body, 1, ahead, beside, false, events);
                }
            }
        }
        play
    }

    /// The step after this one if it is over, or the first of the next stage once
    /// it lost enough.
    fn next_step(&self, recipe: &'static Recipe, play: Play, tick: u64) -> Play {
        // Nothing left of that body: another takes its place.
        let body = if self.body_box(play.body).is_some() { play.body } else { self.first_body() };
        let play = Play { body, ..play };
        let stage = self.stage_of(recipe);
        // Not in the air: it comes down first, but for what never does.
        let aloft = self.is_body_aloft(play.body) && !recipe.line && !recipe.swims && !recipe.stays_aloft;
        let begins = |step: usize| {
            let stage = if aloft { play.stage } else { stage };
            let Stage { steps, pace, .. } = &recipe.stages[stage];
            // Long enough for all it has to do, down to its last tick.
            let until = tick + sooner(steps[step].lasts - 1, *pace) + 1;
            // To the end it is the farther from.
            let (way, swings) = match steps[step].moves {
                Move::Swing { margin } => self.swing_from_here(play.body, margin),
                _ => (play.way, play.swings),
            };
            Play { stage, step, from: tick, until, way, swings, ..play }
        };
        // Nor halfway through a turn.
        let turns = recipe.step(play).is_some_and(|step| matches!(step.moves, Move::Spin { .. })) && tick < play.until;
        let aside = recipe.keeps_aside && play.aside().is_some() && tick < play.until;
        if stage != play.stage && !aloft && !turns && !aside {
            begins(0)
        } else if tick < play.until {
            play
        } else {
            // After a step aside, from the first, or from where it was; it stays in its stage while it is
            // in the air.
            let next = play.step.wrapping_add(1);
            let count = recipe.stages[if aloft { play.stage } else { stage }].steps.len();
            begins(if next <= ASIDE || play.step == usize::MAX {
                next % count
            } else if recipe.goes_on {
                play.then % count
            } else {
                0
            })
        }
    }

    /// The first of these parts that is left, by its place among them; as many as they are if none is: how
    /// far a fight is that goes from one to the next. What is only away counts as left.
    pub(crate) fn first_left(&self, names: &[&'static str]) -> usize {
        let left = |name: &&'static str| {
            self.boss.as_ref().is_some_and(|b| b.named(name).any(|i| !self.structures[i].is_destroyed()))
        };
        names.iter().position(left).unwrap_or(names.len())
    }

    /// The stage it is in, by what is left of it: a rule that leads aside as something breaks says
    /// so itself, or the next stage would begin at once.
    pub(crate) fn stage_of(&self, recipe: &Recipe) -> usize {
        let colored = self.boss.as_ref().expect("a boss").that_count();
        let standing = colored.filter(|&i| !self.structures[i].is_destroyed()).count();
        recipe.stages.iter().position(|s| standing >= s.standing).unwrap_or(recipe.stages.len() - 1)
    }

    /// The way to the farther end of its room, along the long way, and how far it
    /// can go there, so many cells left before the wall.
    fn swing_from_here(&self, body: usize, margin: f32) -> (i64, f32) {
        let ((x0, y0, x1, y1), room) = (self.box_or_all(body), self.lair.as_ref().expect("a boss has a lair").room);
        let (before, after) = if room.2 - room.0 >= room.3 - room.1 {
            (x0 as f32 - room.0 as f32, room.2 as f32 - x1 as f32)
        } else {
            (y0 as f32 - room.1 as f32, room.3 as f32 - y1 as f32)
        };
        if after >= before { (1, (after - margin).max(0.0)) } else { (-1, (before - margin).max(0.0)) }
    }

    /// Whether waves can hurt this part of it now: open in this step, and a core only
    /// once the limbs of its body are gone.
    pub(super) fn is_open_now(&self, i: usize) -> bool {
        let Some(boss) = self.boss.as_ref() else { return false };
        let (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) = (boss.kind, boss.mood) else { return false };
        let part = boss.parts.iter().find(|p| p.number == i);
        let shut = part.is_some_and(|core| {
            let holds = |p: &&Part| p.role == Role::Limb && p.body == core.body;
            core.role == Role::Core
                && !recipe.only_cores
                && boss.parts.iter().filter(holds).any(|p| !self.structures[p.number].is_broken())
        });
        let shut = shut
            || recipe.one_by_one
                && part.is_some_and(|p| {
                    let before = boss.parts.iter().take_while(|o| o.number != p.number);
                    let before = before.filter(|o| o.role == Role::Limb && o.body == p.body);
                    before.map(|o| o.number).any(|o| !self.structures[o].is_broken())
                });
        let open = recipe.step(play).map_or(&[][..], |step| step.open);
        // Of those that are bare in turn, the ones that just acted: once they have.
        let waits = part
            .and_then(|p| recipe.in_turn.iter().position(|name| *name == p.name))
            .is_some_and(|k| !(play.acts[k]..play.bare[k]).contains(&self.tick));
        let last = (0..self.body_count()).rev().find(|&b| self.body_box(b).is_some());
        let held = recipe.chain && part.is_some_and(|p| Some(p.body) != last);
        let necked = recipe.necks && self.is_under_a_neck(i);
        !shut && !held && !necked && !waits && open.iter().any(|name| boss.named(name).any(|n| n == i))
    }

    /// Does it, at that pace: what it calls comes as much sooner as its steps go
    /// faster.
    fn kit_does(&mut self, does: Do, pace: f32, play: &mut Play) {
        let (cx, cy) = self.body_middle(play.body);
        match does {
            Do::Ring { count, shot, ahead } => {
                let (x, y) = self.player_in(ahead);
                let toward = (y - cy).atan2(x - cx);
                (0..count)
                    .for_each(|k| self.throw_shot(play.body, (cx, cy), toward + k as f32 * TAU / count as f32, shot));
            }
            Do::Fan { count, spread, shot, ahead } => {
                let ((x, y), from) = (self.player_in(ahead), self.points(play.body).0);
                let toward = (y - from.1).atan2(x - from.0);
                let aside = |k: usize| (k as f32 - (count as f32 - 1.0) / 2.0) * spread;
                // Out of all of it: a gap between two parts leads to another body.
                (0..count).for_each(|k| {
                    let angle = toward + aside(k);
                    if let Some(at) = self.way_out_of_its_box(play.body, from, angle, shot.radius) {
                        self.throw_from(at, angle, shot, 13.0);
                    }
                });
            }
            Do::RingOf { body, count, shot, ahead } => {
                let ((x, y), (bx, by)) = (self.player_in(ahead), self.body_middle(body));
                let toward = (y - by).atan2(x - bx);
                let angle = |k: usize| toward + k as f32 * TAU / count as f32;
                (0..count).for_each(|k| self.throw_shot(body, (bx, by), angle(k), shot));
            }
            Do::Shed { name, count } => self.shed(play, name, count),
            Do::Regrow { name } => self.regrow(play, name),
            Do::Shoot { from, shot, ahead } => {
                let (px, py) = self.player_in(ahead);
                let parts = &self.boss.as_ref().expect("a boss").parts;
                let part = parts.iter().find(|p| p.name == from && !self.structures[p.number].is_broken());
                if let Some((body, (x, y))) = part.map(|p| (p.body, self.structures[p.number].center())) {
                    self.throw_shot(body, (x, y), (py - y).atan2(px - x), shot);
                }
            }
            Do::Aim { ahead, apart } => {
                play.left = (cx, cy);
                play.prey = self.player_in(ahead);
                let near = self.landing_near(play.body, play.prey, apart);
                play.aimed = self.ground_near(play.body, near, apart).unwrap_or(near);
            }
            Do::TakeOff => self.leave_the_ground(play.body),
            Do::Land => self.land(play.body),
            Do::Strike { ground, after } => {
                let zone = self.zone_of(ground, play);
                self.call_strike(zone, sooner(after, pace));
            }
            Do::Wind { ground, after, lasts, strong } => {
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let zone = self.zone_of(ground, play);
                let (dx, dy) = match zone {
                    Zone::Lane { from, to, .. } => (to.0 - from.0, to.1 - from.1),
                    _ => {
                        let (_, angle) = self.points(play.body);
                        (angle.cos(), angle.sin())
                    }
                };
                let long = dx.hypot(dy).max(0.01);
                let from = self.tick + sooner(after, pace);
                let push = (strong * dx / long, strong * dy / long);
                self.winds.push(Wind { zone, push, from, until: from + lasts, room });
            }
        }
    }

    /// How far beside the middle of the boss the player is, or will be in so many ticks, from a
    /// line ahead of it so far beside too, in cells.
    pub(crate) fn player_beside(&self, beside: f32, ahead: u64) -> f32 {
        let (((x, y), angle), (px, py)) = (self.points(0), self.player_in(ahead));
        (py - y) * angle.cos() - (px - x) * angle.sin() - beside
    }

    /// Strikes a lane straight ahead of it, from so far ahead of its middle to the wall, so far
    /// beside it.
    pub(crate) fn strike_ahead(&mut self, (beside, out): (f32, f32), half: f32, after: u64) {
        let ((x, y), angle) = self.points(0);
        let (sin, cos) = angle.sin_cos();
        let from = (x - beside * sin + out * cos, y + beside * cos + out * sin);
        let far = to_the_wall(self.lair.as_ref().expect("a boss has a lair").room, from, (cos, sin));
        self.call_strike(Zone::Lane { from, to: (from.0 + far * cos, from.1 + far * sin), half }, after);
    }

    /// The way from the point it turns round to that part of it, one cell long.
    pub(crate) fn way_to_a_part(&self, name: &'static str) -> Option<(f32, f32)> {
        let i = self.boss.as_ref()?.named(name).next()?;
        let ((x, y), (cx, cy)) = (self.points(0).0, self.structures[i].center());
        let long = (cx - x).hypot(cy - y).max(1.0);
        Some(((cx - x) / long, (cy - y) / long))
    }

    /// How far that part of it is from a point.
    pub(crate) fn far_from_a_part(&self, name: &str, (x, y): (f32, f32)) -> f32 {
        let i = self.boss.as_ref().and_then(|b| b.parts.iter().find(|p| p.name == name)).map(|p| p.number);
        i.map(|i| self.structures[i].center()).map_or(f32::MAX, |c| (c.0 - x).hypot(c.1 - y))
    }

    /// The point so far past the middle of that part of it, seen from what it turns round.
    fn beyond(&self, name: &'static str, far: f32) -> Option<(f32, f32)> {
        let i = self.boss.as_ref()?.named(name).next()?;
        let ((x, y), (cx, cy)) = (self.points(0).0, self.structures[i].center());
        let long = (cx - x).hypot(cy - y).max(1.0);
        Some((cx + far * (cx - x) / long, cy + far * (cy - y) / long))
    }

    /// Strikes the ground so far past that part of it, on so wide a disc.
    pub(crate) fn strike_beyond(&mut self, name: &'static str, far: f32, radius: f32, after: u64) {
        if let Some(at) = self.beyond(name, far) {
            self.call_strike(Zone::Disc { at, radius }, after);
        }
    }

    /// So many drops all round there, from where it splashes: not where one goes to fire at it.
    pub(crate) fn splash_beyond(&mut self, name: &'static str, far: f32, count: usize, shot: Shot) {
        let Some(at) = self.beyond(name, far) else { return };
        for k in 0..count {
            let angle = (k as f32 + 0.5) * TAU / count as f32;
            self.throw_from((at.0 + 18.0 * angle.cos(), at.1 + 18.0 * angle.sin()), angle, shot, 16.0);
        }
    }

    /// Throws one straight at the player, from outside its box.
    pub(crate) fn throw_at_the_player(&mut self, shot: Shot) {
        let (x, y) = self.points(0).0;
        let angle = (self.player.y - y).atan2(self.player.x - x);
        if let Some(at) = self.way_out_of_its_box(0, (x, y), angle, shot.radius) {
            self.throw_from(at, angle, shot, 13.0);
        }
    }

    /// So many side by side at the player, from outside its box: that far apart, in radians.
    pub(crate) fn fan_from_the_boss(&mut self, count: usize, spread: f32, shot: Shot) {
        let from = super::middle(self.boss_box());
        let toward = (self.player.y - from.1).atan2(self.player.x - from.0);
        let body = self.first_body();
        for k in 0..count {
            let angle = toward + (k as f32 - (count as f32 - 1.0) / 2.0) * spread;
            if let Some(at) = self.way_out_of_its_box(body, from, angle, shot.radius) {
                self.throw_from(at, angle, shot, 16.0);
            }
        }
    }

    /// So many all round it, from outside its box, on paths that curve by so much a tick.
    pub(crate) fn throw_curling(&mut self, count: usize, from: f32, curl: f32, shot: Shot) {
        let middle = self.points(0).0;
        for k in 0..count {
            let angle = from + k as f32 * TAU / count as f32;
            if let Some(at) = self.way_out_of_its_box(0, middle, angle, shot.radius) {
                let before = self.projectiles.len();
                self.throw_from(at, angle, shot, 13.0);
                if let Some(thrown) = self.projectiles.get_mut(before) {
                    *thrown = (*thrown).curling(curl);
                }
            }
        }
    }

    /// The middle of its room, in map cells.
    pub(crate) fn middle_of_the_lair(&self) -> (f32, f32) {
        super::middle(self.lair.as_ref().expect("a boss has a lair").room)
    }

    /// How wide its room is, and how high, in cells.
    pub(crate) fn size_of_the_lair(&self) -> (f32, f32) {
        let (x0, y0, x1, y1) = self.lair.as_ref().expect("a boss has a lair").room;
        ((x1 - x0) as f32, (y1 - y0) as f32)
    }

    /// The nearest place to a point that is so far from the walls of its room, as far as it lets
    /// one.
    pub(crate) fn within_the_walls(&self, (x, y): (f32, f32), far: f32) -> (f32, f32) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let hold = |v: f32, low: usize, high: usize| {
            let far = far.min((high - low) as f32 / 2.0);
            v.clamp(low as f32 + far, high as f32 - far)
        };
        (hold(x, room.0, room.2), hold(y, room.1, room.3))
    }

    /// The point of the wall of its room, or of a niche of it, on the way from there through there.
    pub(crate) fn on_to_the_wall(&self, from: (f32, f32), through: (f32, f32)) -> (f32, f32) {
        let way = unit((through.0 - from.0, through.1 - from.1)).unwrap_or((0.0, 1.0));
        let long = to_the_wall(self.lair.as_ref().expect("a boss has a lair").room, from, way);
        (from.0 + long * way.0, from.1 + long * way.1)
    }

    /// So many side by side from one of its bodies, from outside its box, at the player, or at
    /// where they will be in so many ticks.
    pub(crate) fn fan_from_a_body(&mut self, body: usize, (count, spread): (usize, f32), shot: Shot, ahead: u64) {
        let (from, to) = (self.points(body).0, self.player_in(ahead));
        let toward = (to.1 - from.1).atan2(to.0 - from.0);
        for k in 0..count {
            let angle = toward + (k as f32 - (count as f32 - 1.0) / 2.0) * spread;
            if let Some(at) = self.way_out_of_its_box(body, from, angle, shot.radius) {
                self.throw_from(at, angle, shot, 16.0);
            }
        }
    }

    /// One of its bodies turns to a point, at once.
    pub(crate) fn look_at(&mut self, body: usize, (px, py): (f32, f32)) {
        let ((x, y), angle) = self.points(body);
        let off = ((py - y).atan2(px - x) - angle + PI).rem_euclid(TAU) - PI;
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        let pose = turned_further(pose, (off * POSES as f32 / TAU).round() as i64);
        self.place_bodies(&[(body, (x, y), pose)], [(4.0, 0.0), (-4.0, 0.0), (0.0, 4.0), (0.0, -4.0)]);
    }

    /// Strikes the ground there, on so wide a disc.
    pub(crate) fn strike_there(&mut self, at: (f32, f32), radius: f32, after: u64) {
        self.call_strike(Zone::Disc { at, radius }, after);
    }

    /// What it was about to strike, it does not.
    pub(crate) fn call_off_the_strikes(&mut self) {
        self.strikes.clear();
    }

    /// Its parts of this name fall off, at once.
    pub(crate) fn tear_off(&mut self, name: &'static str, events: &mut Events) {
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        for i in parts.into_iter().filter(|&i| !self.structures[i].is_broken()).collect::<Vec<_>>() {
            self.structures[i].fall();
            self.break_structure(i, events);
        }
    }

    /// How worn its part of this name is, from 0 to 1.
    pub(crate) fn wear_of(&self, name: &'static str) -> f32 {
        let i = self.boss.as_ref().and_then(|b| b.named(name).next());
        i.map_or(0.0, |i| self.structures[i].damage())
    }

    /// Its part of this name loses that much of its strength, and breaks if that was the last of it.
    pub(crate) fn wear_it(&mut self, name: &'static str, share: f32) {
        let parts: Vec<usize> = self.boss.as_ref().expect("a boss").named(name).collect();
        for i in parts {
            self.structures[i].wound(share);
            if self.structures[i].damage() >= 1.0 && !self.structures[i].is_destroyed() {
                self.break_part(i);
            }
        }
    }

    /// Its part of this name is as new.
    pub(crate) fn mend_it(&mut self, name: &'static str) {
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        parts.into_iter().for_each(|i| self.structures[i].mend(1.0));
    }

    /// A body turns to face that way, in radians, so many steps of its drawing at most.
    pub(crate) fn turn_by_hand(&mut self, body: usize, angle: f32, most: i64, events: &mut Events) {
        let off = (angle - self.points(body).1 + PI).rem_euclid(TAU) - PI;
        let steps = ((off * POSES as f32 / TAU).round() as i64).clamp(-most, most);
        if steps != 0 {
            self.turn_further(body, steps, events);
        }
    }

    /// A body turns so many steps of its drawing further, round its point.
    pub(crate) fn turn_further(&mut self, body: usize, steps: i64, events: &mut Events) {
        let next = turned_further(self.boss.as_ref().expect("a boss").bodies[body].pose, steps);
        self.turn_round(body, self.points(body).0, next, |_| true, None, events);
    }

    /// Strikes the ground where the player will be in so many ticks.
    pub(crate) fn strike_the_player(&mut self, radius: f32, ahead: u64, after: u64) {
        self.call_strike(Zone::Disc { at: self.player_in(ahead), radius }, after);
    }

    /// A number no two fights share, or nearly: from where the player is, and when.
    pub(crate) fn somewhere(&self) -> u64 {
        self.tick ^ ((self.player.x * 16.0) as u64) << 5 ^ ((self.player.y * 16.0) as u64) << 9
    }

    /// Throws one from its front, so far beside its middle, that much aside of straight ahead.
    pub(crate) fn sound_a_note(&mut self, beside: f32, aside: f32, shot: Shot) {
        let ((x, y), angle) = self.points(0);
        let (sin, cos) = angle.sin_cos();
        let out = 29.0 + shot.radius + 2.0;
        let from = (x - beside * sin + out * cos, y + beside * cos + out * sin);
        self.throw_from(from, angle + aside, shot, 24.0);
    }

    /// The parts of the boss that act in turn, as they are now: none if it has none. Asleep, none
    /// of them is about to.
    pub fn in_turn(&self) -> Vec<InTurn> {
        let Some(boss) = self.boss.as_ref() else { return Vec::new() };
        let BossKind::Kit(recipe) = boss.kind else { return Vec::new() };
        let (acts, bare) = self.kit_play().map_or(([0; 8], [0; 8]), |(_, play)| (play.acts, play.bare));
        let each = |(k, name): (usize, &&'static str)| {
            let i = boss.named(name).next()?;
            let (acts, bare, now) = (acts[k], bare[k], self.tick);
            Some(InTurn {
                body: i,
                at: self.structures[i].center(),
                color: self.structures[i].color(),
                stands: !self.structures[i].is_broken(),
                near: (now < acts && acts < now + GLOWS).then(|| 1.0 - (acts - now) as f32 / GLOWS as f32),
                since: (acts > 0).then(|| now.checked_sub(acts)).flatten(),
                bare: (acts..bare).contains(&now),
            })
        };
        recipe.in_turn.iter().enumerate().filter_map(each).collect()
    }

    /// The boss told as data that fights, and where it is in its fight.
    fn kit_play(&self) -> Option<(&'static Recipe, Play)> {
        match self.boss.as_ref().map(|b| (b.kind, b.mood))? {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) => Some((recipe, play)),
            _ => None,
        }
    }

    /// A body follows another one, the points they turn round at the same place.
    pub(crate) fn bring_along(&mut self, body: usize, other: usize) {
        let whole = |b: usize| self.body_box(b).is_some();
        if whole(body) && whole(other) && self.points(body).0 != self.points(other).0 {
            let at = self.points(other).0;
            let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
            // Whoever leans on it is taken along, or let through aside.
            let (from, (px, py)) = (self.points(body).0, (self.player.x - at.0, self.player.y - at.1));
            let (along, away) = ((at.0 - from.0, at.1 - from.1), px.hypot(py).max(1.0));
            let out = |by: f32| (by * px / away, by * py / away);
            let pushes = [(0.0, 0.0), along, out(2.0), out(4.0), out(7.0), (-out(4.0).1, out(4.0).0)];
            self.place_bodies(&[(body, at, pose)], pushes);
        }
    }

    /// Where a body of the boss is, the point it turns round, and how far it has turned from how
    /// it is drawn, in radians: for what is only drawn of it.
    pub fn boss_body(&self, body: usize) -> Option<((f32, f32), f32)> {
        let turned = self.boss.as_ref()?.bodies.get(body)?.pose as f32 * TAU / POSES as f32;
        Some((self.points(body).0, turned))
    }

    /// The point one of its bodies turns round, on the map.
    pub(crate) fn point_of(&self, body: usize) -> (f32, f32) {
        self.points(body).0
    }

    /// Whether a part of the boss of this name still stands.
    pub fn boss_has(&self, name: &str) -> bool {
        let named = |p: &&Part| p.name == name && !self.structures[p.number].is_broken();
        self.boss.as_ref().is_some_and(|b| b.parts.iter().any(|p| named(&p)))
    }

    /// Whether waves can hurt that part of it now.
    pub fn boss_part_is_bare(&self, name: &str) -> bool {
        let part = self.boss.as_ref().and_then(|b| b.parts.iter().find(|p| p.name == name));
        part.is_some_and(|p| !self.structures[p.number].is_broken() && !self.is_sheltered(p.number))
    }

    /// Whether the player is that near to the point a body turns round.
    pub(crate) fn is_near_a_body(&self, body: usize, far: f32) -> bool {
        let (x, y) = self.points(body).0;
        (self.player.x - x).hypot(self.player.y - y) < far
    }

    /// Strikes all round that point, in so many ticks.
    pub(crate) fn strike_round_a_body(&mut self, body: usize, radius: f32, after: u64) {
        self.call_strike(Zone::Disc { at: self.points(body).0, radius }, after);
    }

    /// Where the player is, or will be in so many ticks.
    fn player_in(&self, ahead: u64) -> (f32, f32) {
        if ahead == 0 {
            return (self.player.x, self.player.y);
        }
        // Round the middle of the room, wherever it is itself.
        self.player_round(super::middle(self.lair.as_ref().expect("a boss has a lair").room), ahead)
    }

    /// Throws one that way from a point of one of its bodies, once clear of it.
    pub(super) fn throw_shot(&mut self, body: usize, from: (f32, f32), angle: f32, shot: Shot) {
        if let Some(at) = self.way_out_of(body, from, angle, shot.radius) {
            self.throw_from(at, angle, shot, 24.0);
        }
    }

    /// Throws one from there, but if that is nearer than so many cells to the player.
    pub(super) fn throw_from(&mut self, at: (f32, f32), angle: f32, shot: Shot, spares: f32) {
        let Shot { color, speed, radius, waits, bounces } = shot;
        if (at.0 - self.player.x).hypot(at.1 - self.player.y) > spares {
            let thrown = Projectile::new(at, (speed * angle.cos(), speed * angle.sin()), SHOT_LEVELS[color]);
            self.projectiles.push(thrown.of_radius(radius).bouncing(bounces).waiting(waits));
        }
    }

    /// The point a body turns round, in map cells, and the way it points, in radians.
    pub(super) fn points(&self, body: usize) -> ((f32, f32), f32) {
        let boss = self.boss.as_ref().expect("a boss");
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let Body { corner: (x, y), pose, pivot, .. } = boss.bodies[body];
        let (fx, fy) = crate::structure::outward(lair.boss.facing);
        let turned = pose as f32 * TAU / POSES as f32;
        ((x as f32 + pivot.0, y as f32 + pivot.1), fy.atan2(fx) + turned)
    }

    /// Some ground, now, on the map.
    fn zone_of(&self, ground: Ground, play: &Play) -> Zone {
        match ground {
            Ground::Aimed { radius } => Zone::Disc { at: play.aimed, radius },
            Ground::Shock { inner, outer } => Zone::Ring { at: play.aimed, inner, outer },
            Ground::Sole { beyond } => {
                let (x0, y0, x1, y1) = self.box_or_all(play.body);
                let ((w, h), (x, y)) = (((x1 - x0) as f32 / 2.0, (y1 - y0) as f32 / 2.0), play.aimed);
                let (dx, dy) = if w > h { (w + beyond, 0.0) } else { (0.0, h + beyond) };
                Zone::Lane { from: (x - dx, y - dy), to: (x + dx, y + dy), half: w.min(h) + beyond }
            }
            Ground::Prey { radius } => Zone::Disc { at: play.prey, radius },
            Ground::Under { radius } => Zone::Disc { at: self.body_middle(play.body), radius },
            Ground::Lane { half, beside, across } => {
                let ((x, y), angle) = self.points(play.body);
                let (x, y) = (x - beside * angle.sin(), y + beside * angle.cos());
                let angle = if across { angle + PI / 2.0 } else { angle };
                // From wall to wall, the niches too, not in the rooms beyond.
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let (ux, uy) = (angle.cos(), angle.sin());
                let (back, ahead) = (to_the_wall(room, (x, y), (-ux, -uy)), to_the_wall(room, (x, y), (ux, uy)));
                let ((x0, y0), (x1, y1)) = ((x - back * ux, y - back * uy), (x + ahead * ux, y + ahead * uy));
                Zone::Lane { from: (x0, y0), to: (x1, y1), half }
            }
        }
    }

    /// One step at most in that direction, along the axis it is the farther behind
    /// on.
    fn step_toward(&mut self, body: usize, (dx, dy): (f32, f32), speed: f32, events: &mut Events) {
        let along = if ((self.tick % 1024) as f32 * 0.618_034).fract() * (dx.abs() + dy.abs()) < dx.abs() {
            (dx.signum() as i64, 0)
        } else {
            (0, dy.signum() as i64)
        };
        if self.move_body(body, along, speed, false, events) == super::Moved::Blocked {
            // Along the wall, then.
            let other = if along.0 == 0 { (dx.signum() as i64, 0) } else { (0, dy.signum() as i64) };
            self.move_body(body, other, speed, false, events);
        }
    }

    /// The nearest place to a point where it could come down, its middle there, that
    /// far at least from the walls.
    pub(super) fn landing_near(&self, body: usize, (x, y): (f32, f32), apart: f32) -> (f32, f32) {
        let ((x0, y0, x1, y1), room) = (self.box_or_all(body), self.lair.as_ref().expect("a boss has a lair").room);
        let (w, h) = ((x1 - x0) as f32 / 2.0 + 2.0, (y1 - y0) as f32 / 2.0 + 2.0);
        // In the middle, if the room is too small for that.
        let (half_w, half_h) = ((room.2 - room.0) as f32 / 2.0, (room.3 - room.1) as f32 / 2.0);
        let (w, h) = (w.max(apart).min(half_w), h.max(apart).min(half_h));
        (x.clamp(room.0 as f32 + w, room.2 as f32 - w), y.clamp(room.1 as f32 + h, room.3 as f32 - h))
    }

    /// The lamps of the boss's room, by number.
    pub fn lamps(&self) -> Vec<usize> {
        (0..self.structures.len()).filter(|&i| self.is_a_lamp_of_the_boss(i)).collect()
    }

    /// Whether this structure, by number, is one of them.
    pub fn is_a_lamp_of_the_boss(&self, i: usize) -> bool {
        self.structures[i].as_trigger().is_some_and(|t| t.lock == LAMPS)
    }

    /// The lamp that is lit, if one is, and its middle.
    pub(crate) fn lit_lamp(&self) -> Option<(usize, (f32, f32))> {
        let lit = self.lamps().into_iter().find(|&i| self.structures[i].is_on())?;
        Some((lit, self.structures[lit].center()))
    }

    /// Lights a lamp, or sets off a trigger, at once.
    #[cfg(test)]
    pub(crate) fn light(&mut self, lamp: usize) {
        self.structures[lamp].shock(1.0);
        self.structures[lamp].switch_on(self.tick);
        if self.structures[lamp].is_broken() {
            // The head of a hammer that is up takes no wave.
            self.structures[lamp].seal(self.tick);
        }
    }

    pub(crate) fn put_out(&mut self, lamp: usize) {
        self.structures[lamp].switch_off();
    }

    /// Where the highest wave of the room is, far enough from the player not to be
    /// the start of a shot: if it is higher than this.
    pub(crate) fn strongest_wave(&self, least: f32) -> Option<(f32, f32)> {
        const NEAR: f32 = 100.0;
        self.strongest_wave_in(self.lair.as_ref()?.room, NEAR, least)
    }

    /// The same in any room, that far from the player at least.
    pub(in crate::arena) fn strongest_wave_in(
        &self,
        (left, top, right, bottom): Rect,
        near: f32,
        least: f32,
    ) -> Option<(f32, f32)> {
        const GRID: usize = 12;
        let places = (top..bottom).step_by(GRID).flat_map(|y| (left..right).step_by(GRID).map(move |x| (x, y)));
        let apart = |&(x, y): &(usize, usize)| (x as f32 - self.player.x).hypot(y as f32 - self.player.y) > near;
        let heard = places.filter(apart).map(|(x, y)| (self.value(x, y).abs(), (x as f32, y as f32)));
        heard.filter(|h| h.0 > least).max_by(|a, b| a.0.total_cmp(&b.0)).map(|h| h.1)
    }

    /// Where the player will be in so many ticks.
    pub(crate) fn player_soon_at(&self, ahead: u64) -> (f32, f32) {
        self.player_in(ahead)
    }

    /// The middle of the boss, and the nearest place to a point where it could come
    /// down.
    pub(crate) fn boss_at(&self) -> (f32, f32) {
        super::middle(self.boss_box())
    }

    pub(crate) fn boss_down_near(&self, at: (f32, f32)) -> (f32, f32) {
        let near = self.landing_near(0, at, 0.0);
        self.ground_near(0, near, 0.0).unwrap_or(near)
    }

    /// How much of the ground round it a wave of this color stirs: out of a few
    /// dozen places.
    pub(crate) fn feels(&self, wavelength: std::ops::RangeInclusive<f32>) -> usize {
        let (x0, y0, x1, y1) = self.boss_box();
        self.stirred_in((x0.saturating_sub(8), y0.saturating_sub(8), x1 + 8, y1 + 8), wavelength)
    }

    /// Whether a wave of this color stirs the ground round a point, so far from it.
    pub(crate) fn feels_there(&self, (x, y): (f32, f32), far: f32, wavelength: std::ops::RangeInclusive<f32>) -> bool {
        let side = |v: f32| v.max(0.0) as usize;
        self.stirred_in((side(x - far), side(y - far), side(x + far), side(y + far)), wavelength) > 1
    }

    /// In how many places of a box, 12 cells apart, waves of these colors are high.
    pub(in crate::arena) fn stirred_in(
        &self,
        (x0, y0, x1, y1): Rect,
        wavelength: std::ops::RangeInclusive<f32>,
    ) -> usize {
        const STRONG: f32 = 0.1;
        let (xs, ys) = (x0..x1.min(self.width), y0..y1.min(self.height));
        let cells = ys.step_by(12).flat_map(|y| xs.clone().step_by(12).map(move |x| (x, y)));
        let stirred = |&(x, y): &(usize, usize)| {
            self.value(x, y).abs() > STRONG && self.local_wavelength(x, y).is_some_and(|w| wavelength.contains(&w))
        };
        cells.filter(stirred).count()
    }

    /// Turns a body so many steps toward the player, or where they will be; or its back
    /// to them.
    fn turn_by(&mut self, body: usize, steps: u32, ahead: u64, beside: f32, back: bool, events: &mut Events) {
        let (pivot, angle) = self.points(body);
        let (x, y) = self.player_in(ahead);
        let (dx, dy) = (x - pivot.0, y - pivot.1);
        let aims = dy.atan2(dx) - (beside / dx.hypot(dy).max(beside.abs() + 1.0)).asin();
        let aims = if back { aims + PI } else { aims };
        let off = (aims - angle + PI).rem_euclid(TAU) - PI;
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        let steps = steps.min((off.abs() * POSES as f32 / TAU) as u32);
        if steps > 0 {
            let next = turned_further(pose, if off > 0.0 { steps as i64 } else { -(steps as i64) });
            self.turn_round(body, pivot, next, |_| true, None, events);
        }
    }
}

/// So many ticks at a pace of 1, at this one.
fn sooner(ticks: u64, pace: f32) -> u64 {
    (ticks as f32 / pace).ceil() as u64
}
