// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays the bosses of the kit: goes through the steps of their fight.

use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events, Zone};
use crate::boss::bakunawa::POSES;
use crate::boss::kit::{Do, Move, Play, Recipe, Shot, Stage};
use crate::boss::{Act, BossKind, Memory, Mood, Role};
use crate::tuning::{PLANTED_LEANS, SHOT_LEVELS};
use std::f32::consts::{PI, TAU};

impl Arena {
    /// It acts for one tick; what it does next.
    pub(super) fn run_kit(&mut self, recipe: &'static Recipe, play: Play, tick: u64, events: &mut Events) -> Play {
        self.shake_off(self.is_by_its_parts(PLANTED_LEANS));
        let play = self.next_step(recipe, play, tick);
        let Some(step) = recipe.step(play) else { return play };
        if tick == play.from {
            self.kit_does(step.does);
        }
        match step.moves {
            Move::Still => {}
            Move::Swing(fast) => {
                let done = (tick - play.from) as f32 / (play.until - play.from) as f32;
                let speed = fast * recipe.stages[play.stage].pace * (PI * done).sin().max(0.1);
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let way = if room.2 - room.0 >= room.3 - room.1 { (play.way, 0) } else { (0, play.way) };
                self.move_boss(way, speed, false, events);
            }
            Move::Turn { every, ahead } => {
                if (tick - play.from).is_multiple_of(every) {
                    self.turn_toward(ahead, events);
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
        let lasts = |stage: &Stage, step: usize| (stage.steps[step].lasts as f32 / stage.pace) as u64;
        if stage != play.stage {
            let until = tick + lasts(&recipe.stages[stage], 0);
            return Play { stage, step: 0, from: tick, until, ..play };
        }
        if tick < play.until {
            return play;
        }
        let steps = recipe.stages[stage].steps;
        let step = play.step.wrapping_add(1) % steps.len();
        let swung = play.step != usize::MAX && matches!(steps[play.step].moves, Move::Swing(_));
        Play {
            step,
            from: tick,
            until: tick + lasts(&recipe.stages[stage], step),
            way: if swung { -play.way } else { play.way },
            ..play
        }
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
            Do::Nothing | Do::Blow(_) => {}
            Do::Ring { count, shot } => {
                let toward = (self.player.y - cy).atan2(self.player.x - cx);
                (0..count).for_each(|k| self.throw_shot((cx, cy), toward + k as f32 * TAU / count as f32, shot));
            }
            Do::Shoot { from, shot } => {
                let part = self.boss.as_ref().expect("a boss").named(from).find(|&i| !self.structures[i].is_broken());
                if let Some((x, y)) = part.map(|i| self.structures[i].center()) {
                    self.throw_shot((x, y), (self.player.y - y).atan2(self.player.x - x), shot);
                }
            }
            Do::Squall { after, half, crossed } => {
                for lane in self.squall_lanes(half, crossed) {
                    self.call_strike(lane, after);
                }
            }
        }
    }

    /// Throws one that way from a point of the boss, once clear of it.
    fn throw_shot(&mut self, from: (f32, f32), angle: f32, shot: Shot) {
        let Shot { color, speed, radius, waits } = shot;
        if let Some(at) = self.way_out(from, angle, radius) {
            let thrown = Projectile::new(at, (speed * angle.cos(), speed * angle.sin()), SHOT_LEVELS[color]);
            self.projectiles.push(thrown.of_radius(radius).waiting(waits));
        }
    }

    /// The point it turns round, in map cells, and the way it points, in radians:
    /// downward as it is drawn.
    fn points(&self) -> ((f32, f32), f32) {
        let boss = self.boss.as_ref().expect("a boss");
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let Memory::Turned(pose) = boss.memory else { return (super::middle(self.boss_box()), PI / 2.0) };
        let (w, h) = boss.kind.size(lair.boss.facing);
        let (x, y) = lair.boss.corner;
        let (fx, fy) = crate::structure::outward(lair.boss.facing);
        ((x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0), fy.atan2(fx) + pose as f32 * TAU / POSES as f32)
    }

    /// The lanes of a squall: from wall to wall, the way it points, and across.
    fn squall_lanes(&self, half: f32, crossed: bool) -> Vec<Zone> {
        const FAR: f32 = 170.0;
        let ((x, y), angle) = self.points();
        let lane = |angle: f32| {
            let (dx, dy) = (FAR * angle.cos(), FAR * angle.sin());
            Zone::Lane { from: (x - dx, y - dy), to: (x + dx, y + dy), half }
        };
        [Some(lane(angle)), crossed.then(|| lane(angle + PI / 2.0))].into_iter().flatten().collect()
    }

    /// How far a squall pushes the player, in cells per tick: the way it points, in
    /// its lane, never out of the room.
    pub(super) fn squall(&self) -> Option<(f32, f32)> {
        let boss = self.boss.as_ref()?;
        let (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) = (boss.kind, boss.mood) else { return None };
        let Do::Blow(strong) = recipe.step(play)?.does else { return None };
        let called = recipe.stages[play.stage].steps.iter().find_map(|s| match s.does {
            Do::Squall { half, crossed, .. } => Some((half, crossed)),
            _ => None,
        });
        let (half, crossed) = called?;
        let at = (self.player.x, self.player.y);
        let lane = self.squall_lanes(half, crossed).into_iter().find(|lane| lane.depth(at) > 0.0)?;
        let Zone::Lane { from, to, .. } = lane else { return None };
        let long = (to.0 - from.0).hypot(to.1 - from.1);
        let (px, py) = (strong * (to.0 - from.0) / long, strong * (to.1 - from.1) / long);
        self.is_in_the_lair(at.0 + 10.0 * px, at.1 + 10.0 * py).then_some((px, py))
    }

    /// Turns one step toward the player, or where they will be.
    fn turn_toward(&mut self, ahead: u64, events: &mut Events) {
        let (pivot, angle) = self.points();
        let (x, y) = if ahead > 0 { self.player_soon(ahead) } else { (self.player.x, self.player.y) };
        let off = ((y - pivot.1).atan2(x - pivot.0) - angle + PI).rem_euclid(TAU) - PI;
        let Memory::Turned(pose) = self.boss.as_ref().expect("a boss").memory else { return };
        if off.abs() > TAU / POSES as f32 {
            let next = if off > 0.0 { pose + 1 } else { pose + POSES - 1 } % POSES;
            self.turn_round(pivot, next, |_| true, off > 0.0, None, events);
        }
    }
}
