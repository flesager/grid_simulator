// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bonnacon, the bull of the bestiaries: it runs from the player, its
//! rump to them, and fires balls of fire in a fan: blue ones, and a red one
//! in the middle that blue does not stop.

use super::{Moved, middle};
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::bonnacon::Act;
use crate::structure::outward;
use crate::tuning::{
    BALL_SPEED, BALLS_FAN, BALLS_FIRST_AWAY, BALLS_REST, BALLS_WARNING, BONNACON_KEEPS, BONNACON_SPEED, BONNACON_SWAY,
    BONNACON_SWAYS_EVERY, SHOT_LEVELS,
};

impl Arena {
    /// The bull acts for one tick; what it does next.
    pub(super) fn run_bonnacon(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        let haunches = self.limbs_left();
        let (side, away) = self.player_side();
        // With no haunch left it sits: it only turns.
        if !self.is_in_front((side, away)) {
            self.face_player(side, away, events);
        } else {
            self.boss.as_mut().expect("a boss").flanked = 0;
            if haunches > 0 {
                self.run_away(tick, away, events);
            }
        }
        match act {
            Act::Fleeing { next } if tick >= next => Act::Warning { at: tick + BALLS_WARNING },
            Act::Warning { at } if tick >= at => {
                // Fewer once lame; sitting, all of them, and more often.
                self.fire_balls(if haunches == 1 { 3 } else { 5 });
                Act::Fleeing { next: tick + if haunches == 0 { BALLS_REST / 2 } else { BALLS_REST } }
            }
            act => act,
        }
    }

    /// Keeps its distance from the player, trotting from side to side.
    fn run_away(&mut self, tick: u64, away: f32, events: &mut Events) {
        let (fx, fy) = self.forward();
        if away < BONNACON_KEEPS && self.move_boss((-fx, -fy), BONNACON_SPEED, false, events) != Moved::Blocked {
            return;
        }
        // Cornered, or far enough: across, about where the player is.
        let (cx, cy) = middle(self.boss_box());
        let sway = if (tick / BONNACON_SWAYS_EVERY).is_multiple_of(2) { BONNACON_SWAY } else { -BONNACON_SWAY };
        let off = if fx == 0 { self.player.x + sway - cx } else { self.player.y + sway - cy };
        if off.abs() > 2.0 {
            let step = off.signum() as i64;
            let aside = if fx == 0 { (step, 0) } else { (0, step) };
            if self.move_boss(aside, BONNACON_SPEED, false, events) == Moved::Blocked && away > BONNACON_KEEPS / 2.0 {
                // Its horns and legs held by the rock: a step out of it.
                self.move_boss((fx, fy), BONNACON_SPEED, false, events);
            }
        }
    }

    /// Fires `count` balls (an odd number) at the player, in a fan, from the
    /// middle of its rear.
    fn fire_balls(&mut self, count: usize) {
        let (x0, y0, x1, y1) = self.boss_box();
        let (cx, cy) = middle((x0, y0, x1, y1));
        let (out_x, out_y) = outward(self.boss.as_ref().expect("a boss").facing);
        let half = ((x1 - x0) as f32 * out_x.abs() + (y1 - y0) as f32 * out_y.abs()) / 2.0;
        let from = (cx + out_x * (half + BALLS_FIRST_AWAY), cy + out_y * (half + BALLS_FIRST_AWAY));
        let toward = (self.player.y - from.1).atan2(self.player.x - from.0);
        for k in 0..count {
            let angle = toward + (k as f32 - (count - 1) as f32 / 2.0) * BALLS_FAN.to_radians();
            let velocity = (BALL_SPEED * angle.cos(), BALL_SPEED * angle.sin());
            let color = if k == count / 2 { SHOT_LEVELS[2] } else { SHOT_LEVELS[0] };
            self.projectiles.push(Projectile::new(from, velocity, color));
        }
    }
}
