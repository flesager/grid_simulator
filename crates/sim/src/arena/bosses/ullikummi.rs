// SPDX-License-Identifier: GPL-3.0-or-later
//! Ullikummi: nothing hurts him but his new stones, while they burn; then they
//! harden, and part of the harm is mended. Columns rise round him, red at first,
//! then white for good: the room fills up. They stop his shards, not his fists,
//! that strike the ground where the player is. His arms gone, the blade of the myth
//! falls in two pieces, that turn red into violet, for the seam at his feet.

use super::{WAY_BEHIND, with_room_behind};
use crate::arena::Arena;
use crate::arena::projectiles::Projectile;
use crate::boss::ullikummi::{Act, BLADES, COLUMN, COLUMN_SIZE, Column, Growth, STONES, column};
use crate::boss::{Memory, Role};
use crate::structure::{Rect, Structure, outward, rects_overlap};
use crate::tuning::{
    PLANTED_LEANS, SHARD_RADIUS, SHARD_SPEED, SHOT_LEVELS, ULLIKUMMI_BURNS, ULLIKUMMI_COLUMN_BURNS, ULLIKUMMI_COOLS,
    ULLIKUMMI_FAN, ULLIKUMMI_FISTS, ULLIKUMMI_GROWS, ULLIKUMMI_MENDS, ULLIKUMMI_RESTS, ULLIKUMMI_RISES,
    ULLIKUMMI_WAITS, ULLIKUMMI_WARNING,
};

/// Free cells left all round a column as it rises: the ship is 8 wide, so there
/// is always a way.
const WAY_AROUND: usize = 12;
/// Free cells kept before a piece of the blade, to fire at it from.
const WAY_BEFORE: usize = 40;

impl Arena {
    /// He acts for one tick; what he does next.
    pub(super) fn run_ullikummi(&mut self, act: Act, tick: u64) -> Act {
        self.shake_off(self.is_by_its_parts(PLANTED_LEANS));
        let boss = self.boss.as_ref().expect("a boss");
        let Memory::Growth(mut growth) = boss.memory else { return act };
        self.burn_or_cool(&mut growth, tick);
        self.grow_columns(&mut growth, tick);
        if self.limbs_left() == 0 {
            for (falls, name) in growth.blades.iter_mut().zip(BLADES) {
                *falls = self.drop_from_above(name, *falls, tick);
            }
        }
        let act = match act {
            // No column shelters from this one, nor going round him: one in two is
            // where they are going.
            Act::Standing { strikes, ground: true } if tick >= strikes => {
                let ahead = growth.volleys.is_multiple_of(2);
                let here = (self.player.x, self.player.y);
                self.call_strike(if ahead { self.player_soon(ULLIKUMMI_FISTS) } else { here }, ULLIKUMMI_FISTS);
                Act::Standing { strikes: tick + ULLIKUMMI_RESTS / 2, ground: false }
            }
            Act::Standing { strikes, .. } if tick >= strikes => Act::Warning { at: tick + ULLIKUMMI_WARNING },
            Act::Warning { at } if tick >= at => {
                self.throw_shards(SHOT_LEVELS[growth.volleys % 2]);
                growth.volleys += 1;
                Act::Standing { strikes: tick + ULLIKUMMI_RESTS / 2, ground: true }
            }
            act => act,
        };
        self.boss.as_mut().expect("a boss").memory = Memory::Growth(growth);
        act
    }

    /// Whether waves can hurt this part of him now: the lowest pair of new stones
    /// he has left, while they burn; his feet once he has none.
    pub(super) fn is_burning(&self, i: usize) -> bool {
        let Some(boss) = self.boss.as_ref() else { return false };
        if boss.parts(Role::Core).any(|c| c == i) {
            return self.limbs_left() == 0;
        }
        let burns = matches!(boss.memory, Memory::Growth(Growth { burns: true, .. }));
        let pair = STONES.iter().find(|pair| pair.iter().any(|name| self.stands(name)));
        burns && pair.is_some_and(|pair| pair.iter().any(|name| boss.named(name).any(|n| n == i)))
    }

    /// His stones burn, then harden: too late, part of the harm is gone.
    fn burn_or_cool(&mut self, growth: &mut Growth, tick: u64) {
        if tick < growth.changes {
            return;
        }
        growth.burns = !growth.burns;
        growth.changes = tick + if growth.burns { ULLIKUMMI_BURNS } else { ULLIKUMMI_COOLS };
        if !growth.burns {
            let stones: Vec<usize> = self.boss.as_ref().expect("a boss").parts(Role::Limb).collect();
            stones.into_iter().for_each(|i| self.structures[i].mend(ULLIKUMMI_MENDS));
        }
    }

    /// Columns rise one after the other, burn, then harden.
    fn grow_columns(&mut self, growth: &mut Growth, tick: u64) {
        let numbers: Vec<usize> = self.boss.as_ref().expect("a boss").named(COLUMN).collect();
        for (state, &i) in growth.columns.iter_mut().zip(&numbers) {
            match *state {
                Column::Rising(at) if tick >= at => {
                    // Not on someone: shown again, elsewhere.
                    if self.has_room(&self.structures[i]) {
                        self.structures[i].grow_back(0.0);
                        self.fill_cells(i);
                        *state = Column::Burning(tick + ULLIKUMMI_COLUMN_BURNS);
                    } else {
                        *state = Column::Under;
                    }
                }
                Column::Burning(_) if self.structures[i].is_broken() => *state = Column::Under,
                Column::Burning(until) if tick >= until => {
                    let (x, y) = self.structures[i].position();
                    let hard = column((x + COLUMN_SIZE.0 / 2, y + COLUMN_SIZE.1 / 2), false);
                    self.structures[i] = hard;
                    *state = Column::Hard;
                }
                _ => {}
            }
        }
        if tick < growth.grows {
            return;
        }
        growth.grows = tick + ULLIKUMMI_GROWS;
        let Some(k) = growth.columns.iter().position(|c| *c == Column::Under) else { return };
        let Some((x, y)) = self.place_for_a_column(tick) else { return };
        // An obstacle as any other, for a bomb or for the music.
        let mut rising = column((x, y), true);
        rising.fall();
        self.structures[numbers[k]] = rising;
        self.call_strike((x as f32, y as f32), ULLIKUMMI_RISES);
        growth.columns[k] = Column::Rising(tick + ULLIKUMMI_RISES + 1);
    }

    /// Where a column can rise: near the player, a way left all round it, and
    /// never before the blade.
    fn place_for_a_column(&self, tick: u64) -> Option<(usize, usize)> {
        let boss = self.boss.as_ref().expect("a boss");
        let blades: Vec<Rect> =
            boss.named(BLADES[0]).chain(boss.named(BLADES[1])).map(|i| self.room_round(i)).collect();
        let (cx, cy) = super::middle(self.boss_box());
        let toward = (cy - self.player.y).atan2(cx - self.player.x);
        // First between him and the player, on one side then the other.
        let side = if (tick / ULLIKUMMI_GROWS).is_multiple_of(2) { 1.0 } else { -1.0 };
        let turns = (0..12).map(|k| (k as f32 / 2.0).ceil() * if k % 2 == 0 { side } else { -side });
        let places = turns.flat_map(|k| [36.0f32, 48.0, 62.0].map(|far| (toward + 0.5 * k, far)));
        let on_map = |v: f32| (v > 32.0).then_some(v as usize);
        places
            .filter_map(|(angle, far)| {
                Some((on_map(self.player.x + far * angle.cos())?, on_map(self.player.y + far * angle.sin())?))
            })
            .find(|&(x, y)| {
                let (w, h) = (COLUMN_SIZE.0 / 2 + 1, COLUMN_SIZE.1 / 2 + 1);
                let around = (x - w - WAY_AROUND, y - h - WAY_AROUND, x + w + WAY_AROUND, y + h + WAY_AROUND);
                self.is_in_the_lair(x as f32, y as f32)
                    && self.has_room(&Structure::scenery(around))
                    && !blades.iter().any(|&b| rects_overlap(b, (x - w, y - h, x + w, y + h)))
            })
    }

    /// The box of a piece of the blade, the way behind it and before it.
    fn room_round(&self, blade: usize) -> Rect {
        let blade = &self.structures[blade];
        let (x0, y0, x1, y1) = with_room_behind(blade, WAY_BEHIND + COLUMN_SIZE.1);
        let (dx, dy) = outward(blade.exchange().expect("an exchanger").face);
        let more = |v: f32| if v > 0.0 { WAY_BEFORE } else { 0 };
        (x0.saturating_sub(more(-dx)), y0.saturating_sub(more(-dy)), x1 + more(dx), y1 + more(dy))
    }

    /// Shards of basalt of this color fly at the player.
    fn throw_shards(&mut self, color: f32) {
        let (cx, cy) = super::middle(self.boss_box());
        let toward = (self.player.y - cy).atan2(self.player.x - cx);
        // Twice as many once his arms are gone: he has nothing else left.
        let count = if self.limbs_left() == 0 { 5 } else { 3 };
        for k in 0..count {
            let angle = toward + (k as f32 - (count - 1) as f32 / 2.0) * ULLIKUMMI_FAN.to_radians();
            let Some(at) = self.way_out((cx, cy), angle, SHARD_RADIUS) else { continue };
            let velocity = (SHARD_SPEED * angle.cos(), SHARD_SPEED * angle.sin());
            self.projectiles
                .push(Projectile::new(at, velocity, color).of_radius(SHARD_RADIUS).waiting(ULLIKUMMI_WAITS));
        }
    }
}
