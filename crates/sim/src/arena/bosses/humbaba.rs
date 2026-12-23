// SPDX-License-Identifier: GPL-3.0-or-later
//! Humbaba: his radiances light up a pair at a time, the rest reflects. He
//! roars rings of bodies of the color that is lit, and claws the ground where
//! the player is. His last radiances fall as trunks that turn red into violet:
//! the red ones for the violet one, that one for his mouth, open only while he
//! roars.

use super::{WAY_BEHIND, with_room_behind};
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::humbaba::{Act, CROWN, HEAD, JAW, PAIRS, TRUNKS};
use crate::boss::{Memory, Role};
use crate::structure::rects_overlap;
use crate::tuning::{
    HUMBABA_CLAWS, HUMBABA_FALLS, HUMBABA_OPENS, HUMBABA_RESTS, HUMBABA_RING, HUMBABA_WAITS, HUMBABA_WARNING,
    PLANTED_LEANS, ROAR_RADIUS, ROAR_SPEED, SHOT_LEVELS, STRIKE_RADIUS,
};

impl Arena {
    /// He acts for one tick; what he does next.
    pub(super) fn run_humbaba(&mut self, act: Act, tick: u64, events: &mut Events) -> Act {
        self.shake_off(self.is_by_its_parts(PLANTED_LEANS));
        self.drop_trunks(tick);
        if !matches!(act, Act::Roaring { .. }) {
            self.shut_jaw(events);
        }
        match act {
            Act::Watching { roars, .. } if tick >= roars => Act::Warning { at: tick + HUMBABA_WARNING },
            Act::Watching { roars, claws: Some(at) } if tick >= at => {
                self.call_strike((self.player.x, self.player.y), HUMBABA_CLAWS);
                Act::Watching { roars, claws: None }
            }
            Act::Warning { at } if tick >= at => {
                self.open_jaw();
                self.roar();
                Act::Roaring { until: tick + HUMBABA_OPENS }
            }
            Act::Roaring { until } if tick >= until => {
                Act::Watching { roars: tick + HUMBABA_RESTS, claws: Some(tick + HUMBABA_RESTS / 3) }
            }
            act => act,
        }
    }

    /// The radiances lit now, by name: the first of them that stand.
    fn lit(&self) -> &'static [&'static str] {
        let pair = PAIRS.iter().find(|pair| pair.iter().any(|name| self.stands(name)));
        pair.map_or(&[CROWN], |pair| pair)
    }

    /// Whether waves can hurt this part of him now.
    pub(super) fn is_lit(&self, i: usize) -> bool {
        let Some(boss) = self.boss.as_ref() else { return false };
        if boss.parts(Role::Core).any(|c| c == i) {
            return !self.stands(JAW) && self.limbs_left() == 0;
        }
        self.lit().iter().any(|name| boss.named(name).any(|n| n == i))
    }

    /// His head, by number.
    fn himself(&self) -> usize {
        self.boss.as_ref().expect("a boss").named(HEAD).next().expect("a head")
    }

    /// Opens his mouth: his jaw is out of the way of waves.
    fn open_jaw(&mut self) {
        let jaws: Vec<usize> = self.boss.as_ref().expect("a boss").named(JAW).collect();
        for i in jaws {
            self.structures[i].fall();
            self.clear_cells(i);
        }
    }

    /// Shuts his mouth, if it is not. Whoever is in the way is bitten, thrown
    /// out, and it waits for them to be.
    fn shut_jaw(&mut self, events: &mut Events) {
        let boss = self.boss.as_ref().expect("a boss");
        let jaws: Vec<usize> = boss.named(JAW).filter(|&i| self.structures[i].is_broken()).collect();
        let player = self.player_cells();
        if jaws.iter().any(|&i| self.structures[i].covers_any(player)) {
            let (x, y) = self.forward();
            self.hit_player((x as f32, y as f32), events);
            return;
        }
        for i in jaws {
            self.structures[i].grow_back(0.0);
            self.fill_cells(i);
        }
    }

    /// A ring of bodies all around him, of the color that is lit; one of them
    /// straight at the player.
    fn roar(&mut self) {
        let lit = self.lit();
        let color = PAIRS.iter().position(|pair| pair.as_slice() == lit);
        let (cx, cy) = self.structures[self.himself()].center();
        let toward = (self.player.y - cy).atan2(self.player.x - cx);
        for k in 0..HUMBABA_RING {
            let angle = toward + k as f32 * std::f32::consts::TAU / HUMBABA_RING as f32;
            let Some(at) = self.way_out((cx, cy), angle, ROAR_RADIUS) else { continue };
            // No cannon makes violet: blue and green in turn, then.
            let color = SHOT_LEVELS[color.unwrap_or(k % 2)];
            let velocity = (ROAR_SPEED * angle.cos(), ROAR_SPEED * angle.sin());
            self.projectiles.push(Projectile::new(at, velocity, color).of_radius(ROAR_RADIUS).waiting(HUMBABA_WAITS));
        }
    }

    /// Whether the player is where this trunk falls, or between it and the wall
    /// behind.
    fn is_shut_in_by(&self, trunk: usize) -> bool {
        rects_overlap(with_room_behind(&self.structures[trunk], WAY_BEHIND), self.player_cells())
    }

    /// The trunk of each of his last radiances falls a moment after it broke, where the
    /// ground showed it. Someone under it, or just behind, where it would shut
    /// them in, is hit, and it waits for them to leave.
    fn drop_trunks(&mut self, tick: u64) {
        for (k, (trunk, radiance)) in TRUNKS.into_iter().enumerate() {
            let boss = self.boss.as_ref().expect("a boss");
            let Memory::Trunks(mut falls) = boss.memory else { return };
            let trunk = boss.named(trunk).next().expect("a trunk");
            if self.stands(radiance) || !self.structures[trunk].is_broken() {
                continue;
            }
            let shown = falls[k].is_some_and(|at| tick < at);
            if shown {
                continue;
            }
            let taken = self.is_shut_in_by(trunk);
            if falls[k].is_some() && !taken {
                self.structures[trunk].grow_back(0.0);
                self.fill_cells(trunk);
                continue;
            }
            // Where it is about to fall.
            let (x0, y0, x1, y1) = self.structures[trunk].bounds();
            let (x, y) = self.structures[trunk].center();
            let along = ((x1 - x0) as f32 / 2.0 - STRIKE_RADIUS, (y1 - y0) as f32 / 2.0 - STRIKE_RADIUS);
            let along = (along.0.max(0.0), along.1.max(0.0));
            for way in [-1.0, 0.0, 1.0] {
                self.call_strike((x + way * along.0, y + way * along.1), HUMBABA_FALLS);
            }
            falls[k] = Some(tick + HUMBABA_FALLS + 1);
            self.boss.as_mut().expect("a boss").memory = Memory::Trunks(falls);
        }
    }
}
