// SPDX-License-Identifier: GPL-3.0-or-later
//! The Great Ear: it sees nothing, it hears. It strikes where a shot was fired
//! from, a moment later, and turns there. Each sensor broken makes it deaf to
//! a color. A player who keeps silent is not heard, for a while.

use crate::arena::{Arena, Events, Shot};
use crate::boss::great_ear::{Act, SENSORS};
use crate::footprint::Side;
use crate::tuning::{
    EAR_ANSWERS_AFTER, EAR_ANSWERS_EVERY, EAR_BLENDS, EAR_LEADS_EVERY, EAR_LISTENS, EAR_LISTENS_DEAF, EAR_TURNS_AFTER,
};

impl Arena {
    /// The station acts for one tick; what it does next.
    pub(super) fn run_great_ear(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        self.shake_off(self.is_by_its_box());
        let Act::Listening { mut side, mut turns, mut answers, mut quiet, mut answered } = act;
        // The last thing it heard this tick.
        if let Some(at) = self.noise(events) {
            let from = self.side_of(at);
            if side != Some(from) {
                (side, turns) = (Some(from), tick + EAR_TURNS_AFTER);
            }
            quiet = tick;
            if tick >= answers {
                answered += 1;
                // Now and then, not where they were but where they are going.
                let ahead = answered.is_multiple_of(EAR_LEADS_EVERY);
                self.call_strike(if ahead { self.player_soon(EAR_ANSWERS_AFTER) } else { at }, EAR_ANSWERS_AFTER);
                answers = tick + EAR_ANSWERS_EVERY;
            }
        }
        // Silent for long: it hears them breathe. Sooner once it is deaf to all
        // three colors.
        let deaf = !SENSORS.iter().any(|s| self.stands(s));
        if tick >= quiet + if deaf { EAR_LISTENS_DEAF } else { EAR_LISTENS } {
            self.call_strike((self.player.x, self.player.y), EAR_ANSWERS_AFTER);
            quiet = tick;
        }
        if let Some(to) = side.filter(|_| tick >= turns)
            && (self.boss.as_ref().expect("a boss").facing == to || self.turn_boss(to))
        {
            side = None;
        }
        Act::Listening { side, turns, answers, quiet, answered }
    }

    /// Where the last thing it can hear this tick was: a shot of a color it has
    /// the sensor of, or a bomb. Both cannons together are green, and nothing
    /// else.
    fn noise(&self, events: &Events) -> Option<(f32, f32)> {
        let together = |cannon: usize| {
            let since = self.player.cannons()[1 - cannon].fired_at().map(|at| self.tick - at);
            since.is_some_and(|ticks| ticks < EAR_BLENDS)
        };
        let color = |s: &Shot| if together(s.cannon) { 1 } else { 2 * s.cannon };
        let shot = events.fired.iter().rev().find(|s| self.stands(SENSORS[color(s)]));
        let shot = shot.map(|s| (s.at.0 as f32 + 0.5, s.at.1 as f32 + 0.5));
        shot.or(self.bomb.as_ref().filter(|_| events.bomb_dropped).map(|b| b.at()))
    }

    /// Where the player will be in so many ticks if they go on round the boss as
    /// they do now: as far from it, farther along their circle.
    fn player_soon(&self, ticks: u64) -> (f32, f32) {
        let (cx, cy) = super::middle(self.boss_box());
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        let (vx, vy) = self.player.velocity;
        let far = dx.hypot(dy).max(1.0);
        // How fast they go round, in radians per tick.
        let turn = (dx * vy - dy * vx) / (far * far) * ticks as f32;
        let (sin, cos) = turn.sin_cos();
        (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
    }

    /// The side of the boss a point is on.
    fn side_of(&self, (x, y): (f32, f32)) -> Side {
        let (cx, cy) = super::middle(self.boss_box());
        let (dx, dy) = (x - cx, y - cy);
        match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
            (true, true, _) => Side::Right,
            (true, false, _) => Side::Left,
            (false, _, true) => Side::Bottom,
            (false, _, false) => Side::Top,
        }
    }
}
