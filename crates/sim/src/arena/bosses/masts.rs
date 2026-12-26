// SPDX-License-Identifier: GPL-3.0-or-later
//! Masts in the room of a boss that hides behind them: it goes round the one it holds, and leaps
//! to another one, over everything, through where the player is.

use crate::arena::{Arena, Events};
use crate::boss::drawing::POSES;
use crate::boss::kit::Play;
use std::f32::consts::{FRAC_PI_2, TAU};

/// What of it is in the way as it leaps, from the mast it holds: ahead of it, behind it, and on
/// each side, in cells.
const AHEAD: f32 = 20.0;
const BEHIND: f32 = 60.0;
const ASIDE: f32 = 34.0;

impl Arena {
    /// The middles of the masts of the boss's room, in map cells.
    pub fn masts(&self) -> &[(f32, f32)] {
        &self.masts
    }

    pub(crate) fn plant_a_mast(&mut self, at: (f32, f32)) {
        self.masts.push(at);
    }

    /// Settles the mast it goes to: of the others, that whose way passes the nearest to the
    /// player.
    pub(super) fn settle_a_mast(&mut self, play: &mut Play) {
        let (from, p) = (self.points(play.body).0, (self.player.x, self.player.y));
        let off = |to: (f32, f32)| {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let along = (((p.0 - from.0) * dx + (p.1 - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (p.0 - from.0 - along * dx).hypot(p.1 - from.1 - along * dy)
        };
        let others = self.masts.iter().copied().filter(|m| (m.0 - from.0).hypot(m.1 - from.1) > 20.0);
        play.aimed = others.min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(from);
    }

    /// Leaps there, its hands first, down just before the step ends; whoever is on its way is run over.
    pub(super) fn leap_to_the_mast(&mut self, play: &mut Play, tick: u64, events: &mut Events) {
        let (since, by) = (tick - play.from, play.until - play.from - 2);
        if since == 0 {
            play.left = self.points(play.body).0;
            self.leave_the_ground(play.body);
        }
        if since > by {
            return;
        }
        let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
        let share = since as f32 / by as f32;
        let at = (x0 + (x1 - x0) * share, y0 + (y1 - y0) * share);
        let way = (y1 - y0).atan2(x1 - x0);
        // It is drawn with its front down.
        let pose = ((way - FRAC_PI_2).rem_euclid(TAU) * POSES as f32 / TAU).round() as u32 % POSES;
        self.fly_there(play.body, at, pose);
        let (sin, cos) = way.sin_cos();
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        let (along, aside) = (dx * cos + dy * sin, dy * cos - dx * sin);
        if (-BEHIND..AHEAD).contains(&along) && aside.abs() < ASIDE {
            let out = if aside < 0.0 { -1.0 } else { 1.0 };
            self.hit_player((-sin * out, cos * out), events);
        }
        if since == by {
            self.come_down_there(play.body);
        }
    }

    /// How far on each side of its line it is in the way.
    pub(super) fn leaps_as_wide_as() -> f32 {
        ASIDE
    }
}
