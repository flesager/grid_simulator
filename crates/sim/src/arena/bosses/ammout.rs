// SPDX-License-Identifier: GPL-3.0-or-later
//! Ammout, the Devourer of the scales: she walks to the player and charges
//! straight on; a wall she runs into stuns her. Her jaws and her mane must be
//! hurt evenly.

use super::{Moved, middle};
use crate::arena::{Arena, Events};
use crate::boss::Memory;
use crate::boss::ammout::{Act, JAWS, MANE};
use crate::tuning::{
    AMMOUT_BACKS, AMMOUT_BALANCE, AMMOUT_CHARGE_SPEED, AMMOUT_GROWN_HURT, AMMOUT_GROWS_AFTER, AMMOUT_HEALING,
    AMMOUT_NEAR, AMMOUT_REST, AMMOUT_SPEED, AMMOUT_STUNNED, AMMOUT_TURNS_AFTER, AMMOUT_WARNING, BOSS_TURNING,
};

/// Farther than any room is long, in cells.
const ACROSS: u32 = 400;
/// How far around her box her crash into a wall is felt, in cells.
const CRASH_REACHES: f32 = 8.0;

impl Arena {
    /// The Devourer acts for one tick; what she does next.
    pub(super) fn run_ammout(&mut self, act: Act, tick: u64, inside: bool, events: &mut Events) -> Act {
        let cramped = self.weigh(tick);
        let (side, away) = self.player_side();
        let in_front = self.is_in_front((side, away));
        // Room for the limb that grows back, if there is any behind her.
        if cramped && matches!(act, Act::Stalking { .. }) {
            let (x, y) = self.forward();
            if self.move_boss((-x, -y), AMMOUT_SPEED, false, events) != Moved::Blocked {
                return act;
            }
        }
        match act {
            Act::Stalking { next } if !in_front => {
                self.face_player_after(AMMOUT_TURNS_AFTER, side, away, events);
                Act::Stalking { next: next.max(tick + AMMOUT_WARNING / 2) }
            }
            Act::Stalking { next } => {
                self.boss.as_mut().expect("a boss").flanked = 0;
                let held = self.walk_to_player(events);
                let ready = self.lined_up(self.striking_part());
                // A corner: from another side first; just turned, she charges
                // all the same, along the wall.
                let just_turned = tick < self.boss.as_ref().expect("a boss").turns_from + AMMOUT_REST;
                if held && !ready && just_turned && tick >= next {
                    Act::Warning { at: tick + AMMOUT_WARNING }
                } else if held && !ready && !just_turned {
                    Act::Turning { side: self.player_flank(), until: tick + BOSS_TURNING }
                } else if tick >= next && ready {
                    Act::Warning { at: tick + AMMOUT_WARNING }
                } else {
                    Act::Stalking { next }
                }
            }
            Act::Turning { until, .. } if tick >= until => Act::Stalking { next: tick },
            Act::Turning { side, until } => {
                if self.come_from(side, events) {
                    Act::Stalking { next: tick + AMMOUT_WARNING / 2 }
                } else {
                    Act::Turning { side, until }
                }
            }
            Act::Warning { at } if tick >= at => Act::Charging { left: ACROSS },
            Act::Charging { left } => match self.move_boss(self.forward(), AMMOUT_CHARGE_SPEED, true, events) {
                Moved::Not => Act::Charging { left },
                Moved::Step if left > 1 => Act::Charging { left: left - 1 },
                Moved::Step => Act::Stalking { next: tick + AMMOUT_REST },
                // The rock by the way in stops her too, the player gone.
                Moved::Blocked if inside => {
                    self.crash(events);
                    Act::Stunned { until: tick + AMMOUT_STUNNED }
                }
                Moved::Blocked => Act::Stalking { next: tick + AMMOUT_REST },
            },
            Act::Stunned { until } if tick >= until => Act::Backing { left: AMMOUT_BACKS },
            // Off the wall, so that nobody is shut in between them.
            Act::Backing { left: 0 } => Act::Stalking { next: tick + AMMOUT_REST / 2 },
            Act::Backing { left } => {
                let (x, y) = self.forward();
                match self.move_boss((-x, -y), AMMOUT_SPEED, false, events) {
                    Moved::Not => Act::Backing { left },
                    Moved::Step => Act::Backing { left: left - 1 },
                    Moved::Blocked => Act::Stalking { next: tick + AMMOUT_REST / 2 },
                }
            }
            Act::Warning { .. } | Act::Stunned { .. } => act,
        }
    }

    /// She runs into a wall: a player between her limbs then, or against
    /// them, is hit and thrown toward the middle of the room.
    fn crash(&mut self, events: &mut Events) {
        let near = self.sides().into_iter().all(|(_, away)| away < CRASH_REACHES);
        if near {
            let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
            let (dx, dy) = (cx - self.player.x, cy - self.player.y);
            let far = dx.hypot(dy).max(1.0);
            self.hit_player((dx / far, dy / far), events);
        }
    }

    /// Lines up with the player, and comes nearer. True if a wall keeps her
    /// from lining up.
    fn walk_to_player(&mut self, events: &mut Events) -> bool {
        let forward = self.forward();
        let (off, ahead) = self.player_from(self.striking_part());
        if off.abs() > 2.0 {
            let step = off.signum() as i64;
            let way = if forward.0 == 0 { (step, 0) } else { (0, step) };
            if self.move_boss(way, AMMOUT_SPEED, false, events) == Moved::Blocked {
                return true;
            }
        } else if ahead > AMMOUT_NEAR {
            self.move_boss(forward, AMMOUT_SPEED, false, events);
        }
        false
    }

    /// The jaws and the mane, by number, and how hurt each is (1: broken).
    fn weighed(&self) -> Option<[(usize, f32); 2]> {
        let boss = self.boss.as_ref()?;
        let limb = |name| {
            let i = boss.named(name).next()?;
            Some((i, if self.structures[i].is_broken() { 1.0 } else { self.structures[i].damage() }))
        };
        Some([limb(JAWS)?, limb(MANE)?])
    }

    /// How the scales of Ammout lean, while they matter: from -1 (her jaws
    /// too hurt) to 1 (her mane); beyond, that limb heals.
    pub fn scales(&self) -> Option<f32> {
        let [(_, jaws), (_, mane)] = self.weighed()?;
        let fights = self.boss.as_ref().is_some_and(|b| b.is_awake());
        (fights && (jaws < 1.0 || mane < 1.0)).then(|| (mane - jaws) / AMMOUT_BALANCE)
    }

    /// The limb of Ammout too hurt next to the other one, both standing:
    /// waves do nothing more to it for now.
    pub(super) fn too_hurt(&self) -> Option<usize> {
        let [jaws, mane] = self.weighed()?;
        let (more, less) = if jaws.1 > mane.1 { (jaws, mane) } else { (mane, jaws) };
        (more.1 < 1.0 && more.1 - less.1 > AMMOUT_BALANCE).then_some(more.0)
    }

    /// Whether one of her limbs is healing now, too hurt next to the other.
    pub fn limb_heals(&self) -> bool {
        self.too_hurt().is_some()
    }

    /// The weighing: the limb too hurt next to the other one heals; broken
    /// alone, it grows back after a while. True if it has no room to.
    fn weigh(&mut self, tick: u64) -> bool {
        let Some(limbs) = self.weighed() else { return false };
        let [(_, jaws), (_, mane)] = limbs;
        let (more, less) = if jaws > mane { (limbs[0], limbs[1]) } else { (limbs[1], limbs[0]) };
        let boss = self.boss.as_mut().expect("a boss");
        if more.1 < 1.0 || less.1 >= 1.0 {
            boss.memory = Memory::AloneSince(None);
            if let Some(i) = self.too_hurt() {
                self.structures[i].mend(AMMOUT_HEALING);
            }
            return false;
        }
        let since = match boss.memory {
            Memory::AloneSince(Some(since)) => since,
            _ => tick,
        };
        boss.memory = Memory::AloneSince(Some(since));
        if tick < since + AMMOUT_GROWS_AFTER {
            return false;
        }
        // It grows back, what trims it too, once nobody is in the way.
        let limb = if more.0 == limbs[0].0 { JAWS } else { MANE };
        let back: Vec<usize> = boss.named(limb).chain(boss.hanging_on(limb)).collect();
        // Where she is now: what is broken does not follow her.
        back.iter().for_each(|&i| self.bring_part(i));
        let player = self.player_cells();
        let clear = |&i: &usize| {
            let s = &self.structures[i];
            let others = self.structures.iter().filter(|o| !o.is_broken() && !o.is_of_a_boss());
            !s.covers_any(player) && !others.into_iter().any(|o| o.overlaps(s))
        };
        if !back.iter().all(clear) {
            return true;
        }
        self.boss.as_mut().expect("a boss").memory = Memory::AloneSince(None);
        for i in back {
            self.structures[i].grow_back(AMMOUT_GROWN_HURT);
            self.fill_cells(i);
        }
        false
    }
}
