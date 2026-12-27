// SPDX-License-Identifier: GPL-3.0-or-later
//! The sand in the room of a boss: what a boss asks of it, and does to it.

use crate::arena::Arena;
use crate::arena::sand::{Sand, SandState};
use crate::boss::kit::{Bed, Recipe};
use crate::boss::{Act, BossKind, Mood};
use crate::path_gen::BLOCK;
use crate::structure::{Rect, Structure, middle};

/// A point of the map, in cells.
type Spot = (f32, f32);

impl Arena {
    /// Heaps sand in the room of a boss, once all that stands there does.
    pub(crate) fn heap_the_sands(&mut self, room: Rect, sands: &[Bed]) {
        let (cx, cy) = middle(room);
        let from = |v: usize, middle: f32| (v as f32 + 0.5) - middle / BLOCK as f32;
        let all = (room.1 / BLOCK..room.3 / BLOCK).flat_map(|y| (room.0 / BLOCK..room.2 / BLOCK).map(move |x| (x, y)));
        let blocks = all.filter_map(|(x, y)| {
            // From the middle, the way in downward.
            let at = super::colossi::back_in((from(x, cx), from(y, cy)), self.frame());
            let bed = sands.iter().find(|bed| bed.area.holds(at).is_some())?;
            Some(((x, y), bed.dust, bed.state))
        });
        let blocks: Vec<_> = blocks.collect();
        if !blocks.is_empty() {
            self.pour_sand(&Sand { room, blocks });
        }
    }

    /// Turns the sand of its room that has the middle of its blocks there into that: how many
    /// changed. Never where that would shut someone in it.
    pub(crate) fn turn_the_sand(&mut self, into: SandState, there: impl Fn(Spot) -> bool) -> usize {
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return 0 };
        self.turn_sand(room, into, there)
    }

    /// A block of sand falls, two across, where that is so and nobody is: never if so large a share
    /// of what lies there is heaps already. `last` is the number of the one before; that of this one.
    pub(crate) fn rain_a_block(&mut self, there: impl Fn(Spot) -> bool, most: f32, last: i32) -> i32 {
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return last };
        let all: Vec<(Spot, SandState)> =
            self.sand_in(room).map(|s| (middle(s.bounds), s.state)).filter(|s| there(s.0)).collect();
        let heaps = all.iter().filter(|s| s.1 == SandState::Heap).count();
        if all.is_empty() || heaps as f32 >= most * all.len() as f32 {
            return last;
        }
        // Here and there, in no order one could learn.
        let next = (last as usize * 97 + 41 + self.somewhere() as usize % 7) % all.len();
        let ((x, y), _) = all[next];
        let near = |p: Spot| (0.0..12.0).contains(&(p.0 - x + 1.0)) && (0.0..12.0).contains(&(p.1 - y + 1.0));
        self.turn_the_sand(SandState::Heap, |p| there(p) && near(p));
        next as i32
    }

    /// The sand of its room as it was at first.
    pub(super) fn let_the_sand_be(&mut self) {
        if let Some(room) = self.lair.as_ref().map(|l| l.room) {
            self.sand_as_at_first(room);
        }
    }

    /// The recipe of the boss, if it is one of the kit that is fighting.
    pub(super) fn recipe_in_play(&self) -> Option<&'static Recipe> {
        let boss = self.boss.as_ref()?;
        match (boss.kind, boss.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(_))) => Some(recipe),
            _ => None,
        }
    }

    /// Whether this is a part of a boss that nobody sees now: under the sand, or in the cloud.
    pub fn is_unseen(&self, s: &Structure) -> bool {
        s.is_of_a_boss() && s.is_aloft() && self.recipe_in_play().is_some_and(|r| r.digs || r.climbs || r.stays_aloft)
    }

    /// Where the boss digs its way now, if it does, and the way it goes, in radians.
    pub fn digs_at(&self) -> Option<(Spot, f32)> {
        let digs = self.recipe_in_play()?.digs && self.is_body_aloft(0);
        digs.then(|| self.points(0))
    }
}
