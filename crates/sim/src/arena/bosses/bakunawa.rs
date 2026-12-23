// SPDX-License-Identifier: GPL-3.0-or-later
//! Bakunawa: it turns round the last moon, and spits crescents that go round it
//! too. Its belly emptied of its six moons, its body falls; the last moon, whole
//! again, turns red into violet: into its throat, as its head goes by.

use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::bakunawa::{Act, FULL_MOON, HEAD, LAST_MOON, MOONS, POSES, THROAT, turned_by};
use crate::boss::{Memory, Role};
use crate::structure::Structure;
use crate::tuning::{
    BAKUNAWA_BITES, BAKUNAWA_HURRY, BAKUNAWA_LANES, BAKUNAWA_REACH, BAKUNAWA_RESTS, BAKUNAWA_STEPS, BAKUNAWA_WAITS,
    BAKUNAWA_WARNING, CRESCENT_RADIUS, CRESCENT_SPEED, PLANTED_LEANS, SHOT_LEVELS,
};

/// How far from the moon the inside of its ring is, in cells.
const INSIDE: f32 = 36.0;
/// How far from the moon who it swallowed is spat out, in cells.
const SPAT_OUT: f32 = 78.0;

impl Arena {
    /// The serpent acts for one tick; what it does next.
    pub(super) fn run_bakunawa(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        self.shake_off(self.is_by_its_parts(PLANTED_LEANS));
        let moons = MOONS.iter().filter(|m| self.stands(m)).count();
        if moons == 0 && self.stands(LAST_MOON) {
            self.fill_the_moon(events);
        }
        // Faster and faster as it loses them.
        let hurry = 1.0 + BAKUNAWA_HURRY * (MOONS.len() - moons) as f32;
        let every = (BAKUNAWA_STEPS as f32 / hurry).max(1.0) as u64;
        if tick.is_multiple_of(every) {
            self.turn_on(events);
        }
        if moons > 0 {
            self.swallow(events);
        }
        match act {
            Act::Circling { spits } if tick >= spits => Act::Warning { at: tick + BAKUNAWA_WARNING },
            Act::Warning { at } if tick >= at => {
                self.spit_crescents(1 + moons.div_ceil(2));
                Act::Circling { spits: tick + BAKUNAWA_RESTS }
            }
            act => act,
        }
    }

    /// The middle of the last moon: what it turns round.
    fn moon(&self) -> (f32, f32) {
        let boss = self.boss.as_ref().expect("a boss");
        self.structures[boss.named(LAST_MOON).next().expect("the last moon")].center()
    }

    /// One step more round the moon. The player in its way is swept along; its
    /// head bites.
    fn turn_on(&mut self, events: &mut Events) {
        let (Some(boss), Some(lair)) = (self.boss.as_ref(), self.lair.as_ref()) else { return };
        let Memory::Turned(pose) = boss.memory else { return };
        let pose = (pose + 1) % POSES;
        // All that turns: not the moon, nor what is not there yet.
        let turns = |name: &str| name != LAST_MOON && !FULL_MOON.contains(&name);
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = (boss.parts.iter().zip(&lair.structures))
            .filter(|(p, _)| turns(p.name) && !self.structures[p.number].is_broken())
            .map(|(p, s)| (p.number, s.clone()))
            .unzip();
        let (mx, my) = self.moon();
        let parts: Vec<(usize, Structure)> = numbers.into_iter().zip(turned_by(&drawn, (mx, my), pose)).collect();
        // Rock in its way, never seen: it waits.
        if !self.is_clear(&parts) {
            return;
        }
        // The way the ring goes where the player is, and out of it.
        let (dx, dy) = (self.player.x - mx, self.player.y - my);
        let far = dx.hypot(dy).max(1.0);
        let (out, along) = ((dx / far, dy / far), (-dy / far, dx / far));
        let head: Vec<usize> = boss.named(HEAD).chain(boss.named(THROAT)).collect();
        let near = self.box_around_player(BAKUNAWA_BITES);
        if parts.iter().any(|(i, s)| head.contains(i) && s.covers_any(near)) {
            self.hit_player((out.0 * 0.6 + along.0 * 0.8, out.1 * 0.6 + along.1 * 0.8), events);
        }
        // Along with it, or aside, a little more each time.
        let pushes = [2.0f32, 3.0, 4.0, 6.0].into_iter().flat_map(|by| {
            [(1.0f32, 0.0f32), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7)]
                .map(|(a, o)| (by * (a * along.0 + o * out.0), by * (a * along.1 + o * out.1)))
        });
        let moved = pushes.into_iter().any(|push| self.place_parts(parts.clone(), Some(push)));
        if moved {
            self.boss.as_mut().expect("a boss").memory = Memory::Turned(pose);
        } else {
            // Held against the rock by its body: thrown back over it.
            self.hit_player((-along.0, -along.1), events);
        }
    }

    /// Someone who slipped inside its ring is swallowed, and spat out on the
    /// other side of its body.
    fn swallow(&mut self, events: &mut Events) {
        let (mx, my) = self.moon();
        let (dx, dy) = (self.player.x - mx, self.player.y - my);
        let far = dx.hypot(dy);
        if far >= INSIDE {
            return;
        }
        let angle = dy.atan2(dx);
        let places = (0..64).map(|k| {
            let aside = (k as f32 / 2.0).ceil() * if k % 2 == 0 { 0.1 } else { -0.1 };
            let (sin, cos) = (angle + aside).sin_cos();
            ((cos, sin), (mx + SPAT_OUT * cos, my + SPAT_OUT * sin))
        });
        if let Some((way, (x, y))) = places.into_iter().find(|&(_, (x, y))| self.fits(x, y)) {
            (self.player.x, self.player.y) = (x, y);
            self.hit_player(way, events);
        }
    }

    /// The six moons are out of its belly: the last one is whole.
    fn fill_the_moon(&mut self, events: &mut Events) {
        // Nobody under it.
        self.swallow(events);
        let boss = self.boss.as_ref().expect("a boss");
        let last: Vec<usize> = boss.named(LAST_MOON).collect();
        let full: Vec<usize> = FULL_MOON.iter().flat_map(|m| boss.named(m)).collect();
        for i in last {
            self.structures[i].fall();
            self.clear_cells(i);
        }
        for i in full {
            self.structures[i].grow_back(0.0);
            self.fill_cells(i);
        }
    }

    /// Crescents out of its mouth that go round the moon as it does, each at its
    /// own distance, one way and the other in turn, blue and green: one where the
    /// player is, the others beside.
    fn spit_crescents(&mut self, count: usize) {
        let (mx, my) = self.moon();
        let boss = self.boss.as_ref().expect("a boss");
        let (x, y) = self.structures[boss.parts(Role::Core).next().expect("a throat")].center();
        let mouth = (y - my).atan2(x - mx);
        let (low, high) = BAKUNAWA_REACH;
        let player = (self.player.x - mx).hypot(self.player.y - my).clamp(low, high);
        // One straight at the player: no corner is out of its reach.
        let toward = (self.player.y - y).atan2(self.player.x - x);
        if let Some(at) = self.way_out((x, y), toward, CRESCENT_RADIUS) {
            let velocity = (CRESCENT_SPEED * toward.cos(), CRESCENT_SPEED * toward.sin());
            let thrown = Projectile::new(at, velocity, SHOT_LEVELS[0]).of_radius(CRESCENT_RADIUS);
            self.projectiles.push(thrown.waiting(BAKUNAWA_WAITS));
        }
        for k in 0..count {
            // The first where the player is, the others on either side.
            let far = (player + BAKUNAWA_LANES[k % BAKUNAWA_LANES.len()]).max(low);
            let way = if k % 2 == 0 { 1.0 } else { -1.0 };
            // A little beside its head, not to go through it.
            let (sin, cos) = (mouth + way * 0.35).sin_cos();
            let at = (mx + far * cos, my + far * sin);
            if !self.has_room_for(at, CRESCENT_RADIUS) {
                continue;
            }
            let velocity = (-sin * way * CRESCENT_SPEED, cos * way * CRESCENT_SPEED);
            // Once round, no more.
            let turn = way * CRESCENT_SPEED / far;
            let lasts = (0.9 * std::f32::consts::TAU / turn.abs()) as u32;
            let thrown = Projectile::new(at, velocity, SHOT_LEVELS[k % 2]).of_radius(CRESCENT_RADIUS);
            self.projectiles.push(thrown.curling(turn).lasting(lasts).waiting(BAKUNAWA_WAITS));
        }
    }
}
