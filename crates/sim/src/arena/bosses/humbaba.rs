// SPDX-License-Identifier: GPL-3.0-or-later
//! Humbaba: his radiances light up a pair at a time, the rest reflects. He
//! roars rings of bodies of the color that is lit, and claws the ground where
//! the player is. His last radiances fall as trunks that turn red into violet:
//! the red ones for the violet one, that one for his mouth, open only while he
//! roars.

use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::humbaba::{Act, CROWN, HEAD, JAW, PAIRS, TRUNKS};
use crate::boss::{Memory, Role};
use crate::tuning::{
    HUMBABA_CLAWS, HUMBABA_OPENS, HUMBABA_RESTS, HUMBABA_RING, HUMBABA_WAITS, HUMBABA_WARNING, PLANTED_LEANS,
    ROAR_RADIUS, ROAR_SPEED, SHOT_LEVELS,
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

    /// The trunk of each of his last radiances falls a moment after it broke.
    fn drop_trunks(&mut self, tick: u64) {
        let Memory::Trunks(mut falls) = self.boss.as_ref().expect("a boss").memory else { return };
        for (falls, (trunk, radiance)) in falls.iter_mut().zip(TRUNKS) {
            if !self.stands(radiance) {
                *falls = self.drop_from_above(trunk, *falls, tick);
            }
        }
        self.boss.as_mut().expect("a boss").memory = Memory::Trunks(falls);
    }
}
