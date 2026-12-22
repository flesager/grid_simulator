// SPDX-License-Identifier: GPL-3.0-or-later
//! Carcinos, the crab: it goes sideways to bring a claw in front of the
//! player, then rushes at them.

use super::Moved;
use crate::arena::{Arena, Events};
use crate::boss::carcinos::Act;
use crate::tuning::{
    BOSS_HURRY, BOSS_REST, BOSS_RETREAT_SPEED, BOSS_SPEED, BOSS_STRIKE_MORE, BOSS_STRIKE_RANGE, BOSS_STRIKE_SPEED,
    BOSS_TURNING, BOSS_TURNS_FROM, BOSS_WARNING,
};

impl Arena {
    /// The crab acts for one tick; what it does next.
    pub(super) fn run_carcinos(&mut self, act: Act, tick: u64, inside: bool, events: &mut Events) -> Act {
        let (forward, limbs) = (self.forward(), self.limbs_left());
        let (side, away) = self.player_side();
        let in_front = side == self.boss.as_ref().expect("a boss").facing;
        match act {
            // Beside or behind it: it makes room, never shutting the player
            // in against a wall, then turns to face them.
            Act::Following { next } if !in_front => {
                self.face_player(side, away, events);
                Act::Following { next: next.max(tick + BOSS_WARNING / 2) }
            }
            Act::Following { next } => {
                self.boss.as_mut().expect("a boss").flanked = 0;
                // Sideways only, to bring the part it strikes with in front
                // of the player; faster once hurt.
                let part = self.striking_part();
                let (off, ahead) = self.player_from(part);
                let hurry = if limbs < 2 { BOSS_HURRY } else { 1.0 };
                let mut held = false;
                if off.abs() > 2.0 {
                    let step = off.signum() as i64;
                    let side = if forward.0 == 0 { (step, 0) } else { (0, step) };
                    held = self.move_boss(side, BOSS_SPEED * hurry, false, events) == Moved::Blocked;
                }
                let ready = self.lined_up(part) && (0.0..BOSS_STRIKE_RANGE).contains(&ahead);
                if held && !ready {
                    let side = self.player_flank();
                    Act::Turning { side, until: tick + BOSS_TURNING }
                } else if tick >= next && ready {
                    Act::Warning { at: tick + BOSS_WARNING, part }
                } else {
                    Act::Following { next }
                }
            }
            Act::Turning { until, .. } if tick >= until => Act::Following { next: tick },
            Act::Turning { side, until } => {
                let away = self.sides().into_iter().find(|s| s.0 == side).expect("four sides").1;
                if away >= BOSS_TURNS_FROM && self.turn_boss(side) {
                    Act::Following { next: tick + BOSS_WARNING / 2 }
                } else {
                    self.make_room(side, true, events);
                    Act::Turning { side, until }
                }
            }
            Act::Warning { at, part } if tick >= at => {
                // As far as the player is now, and a little more.
                let far = self.player_from(part).1.max(0.0) as u32 + BOSS_STRIKE_MORE;
                let left = far.min(BOSS_STRIKE_RANGE as u32);
                Act::Striking { left, gone: 0 }
            }
            Act::Striking { left, gone } => match self.move_boss(forward, BOSS_STRIKE_SPEED, true, events) {
                Moved::Not => Act::Striking { left, gone },
                Moved::Step if left > 1 => Act::Striking { left: left - 1, gone: gone + 1 },
                Moved::Step => Act::Retreating { left: gone + 1 },
                // Stopped by the rock short of the player: from another side.
                Moved::Blocked if inside && self.player_from(self.striking_part()).1 > 0.0 => {
                    Act::Turning { side: self.player_flank(), until: tick + BOSS_TURNING }
                }
                Moved::Blocked => Act::Retreating { left: gone },
            },
            Act::Retreating { left } if left == 0 || !in_front => Act::Following { next: tick + BOSS_REST },
            Act::Retreating { left } => {
                match self.move_boss((-forward.0, -forward.1), BOSS_RETREAT_SPEED, false, events) {
                    Moved::Step => Act::Retreating { left: left - 1 },
                    Moved::Not => Act::Retreating { left },
                    Moved::Blocked => Act::Following { next: tick + BOSS_REST },
                }
            }
            Act::Warning { .. } => act,
        }
    }
}
