// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sampo: planted in the middle of its room, it never moves. One of its
//! three millstones grinds at a time, and throws what it grinds: salt, flour or
//! money. Only that one can be broken; at rest, they reflect. The last one
//! left never stops.

use crate::arena::Arena;
use crate::arena::projectiles::Projectile;
use crate::boss::sampo::{Act, STONES};
use crate::tuning::{
    BOSS_TURNS_AFTER, COIN_BOUNCES, COIN_RADIUS, COIN_SPEED, FLOUR_RADIUS, FLOUR_SPEED, SALT_RADIUS, SALT_SPEED,
    SAMPO_CHANGES, SAMPO_FURY, SAMPO_GRINDS, SAMPO_LEANS, SAMPO_RESTS, SAMPO_SPARES, SAMPO_TOUGH, SAMPO_WAITS,
    SHOT_LEVELS,
};

/// What a stone throws at once.
struct Throw {
    /// How many, the angle between two, in degrees, and the ticks between two.
    count: usize,
    apart: f32,
    delay: u32,
    speed: f32,
    radius: f32,
    bounces: u32,
}

/// Salt in bursts, one behind the other; flour in clouds; coins that bounce.
const THROWS: [Throw; 3] = [
    Throw { count: 3, apart: 0.0, delay: 16, speed: SALT_SPEED, radius: SALT_RADIUS, bounces: 0 },
    Throw { count: 7, apart: 16.0, delay: 0, speed: FLOUR_SPEED, radius: FLOUR_RADIUS, bounces: 0 },
    Throw { count: 3, apart: 38.0, delay: 0, speed: COIN_SPEED, radius: COIN_RADIUS, bounces: COIN_BOUNCES },
];

impl Arena {
    /// The mill acts for one tick; what it does next.
    pub(super) fn run_sampo(&mut self, act: Act, tick: u64) -> Act {
        self.shake_off();
        let left = STONES.iter().filter(|s| self.stands(s)).count();
        match act {
            // Broken while it was grinding, or about to.
            Act::Grinding { stone, .. } | Act::Changing { stone, .. } if !self.stands(STONES[stone]) => {
                self.change(stone, tick)
            }
            Act::Changing { stone, at } if tick >= at => {
                Act::Grinding { stone, until: tick + SAMPO_GRINDS[left - 1], throws: tick + SAMPO_RESTS[stone] / 2 }
            }
            Act::Changing { .. } => act,
            Act::Grinding { stone, until, .. } if left > 1 && tick >= until => self.change(stone, tick),
            Act::Grinding { stone, until, throws } if tick >= throws => {
                self.throw(stone);
                // The last one is furious.
                let rest = SAMPO_RESTS[stone] as f32 * if left == 1 { SAMPO_FURY } else { 1.0 };
                Act::Grinding { stone, until, throws: tick + rest as u64 }
            }
            Act::Grinding { .. } => act,
        }
    }

    /// The stone that grinds now, if any: the only one waves can hurt.
    pub(super) fn grinding(&self) -> Option<&'static str> {
        use crate::boss::{Act as Any, Mood};
        match self.boss.as_ref()?.mood {
            Mood::Fighting(Any::Sampo(Act::Grinding { stone, .. })) => Some(STONES[stone]),
            _ => None,
        }
    }

    /// On to the next stone standing after this one.
    fn change(&self, stone: usize, tick: u64) -> Act {
        let after = (1..=STONES.len()).map(|k| (stone + k) % STONES.len());
        let stone = after.into_iter().find(|&k| self.stands(STONES[k])).unwrap_or(stone);
        Act::Changing { stone, at: tick + SAMPO_CHANGES }
    }

    /// Throws what this stone grinds at the player, over the mill if they are
    /// on another side of it.
    fn throw(&mut self, stone: usize) {
        let (cx, cy) = super::middle(self.boss_box());
        let toward = (self.player.y - cy).atan2(self.player.x - cx);
        let Throw { count, apart, delay, speed, radius, bounces } = THROWS[stone];
        for k in 0..count {
            let angle = toward + (k as f32 - (count - 1) as f32 / 2.0) * apart.to_radians();
            let Some((x, y)) = self.way_out((cx, cy), angle, radius) else { continue };
            if (self.player.x - x).hypot(self.player.y - y) < SAMPO_SPARES {
                continue;
            }
            // All seen before they go.
            let waits = SAMPO_WAITS + k as u32 * delay;
            let thrown = Projectile::new((x, y), (speed * angle.cos(), speed * angle.sin()), SHOT_LEVELS[stone]);
            let thrown = thrown.of_radius(radius).bouncing(bounces).tough(SAMPO_TOUGH[stone]).waiting(waits);
            self.projectiles.push(thrown);
        }
    }

    /// It cannot turn nor make room: someone who leans on it, or hides between
    /// its roots, is thrown off, unhurt.
    fn shake_off(&mut self) {
        let near = self.sides().into_iter().all(|(_, away)| away < SAMPO_LEANS);
        let boss = self.boss.as_mut().expect("a boss");
        boss.flanked = if near { boss.flanked + 1 } else { 0 };
        if boss.flanked >= BOSS_TURNS_AFTER {
            boss.flanked = 0;
            let (side, _) = self.player_side();
            self.shove(side);
        }
    }
}
