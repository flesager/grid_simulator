// SPDX-License-Identifier: GPL-3.0-or-later
//! Porters: they come out of their heaps, carry each a part back to the boss, and mend it. A road
//! of ice that is cut holds them on the bank; a wave of their color undoes them.

use crate::arena::{Arena, Events};
use crate::boss::kit::Play;
use crate::structure::{Rect, Structure};
use crate::tuning::SHOT_LEVELS;
use crate::waves::{self, EnemyKind};

/// One of them: its number among the structures, the heap it is of, where it is, to a hair, and what
/// it mends.
#[derive(Clone, Debug)]
pub(crate) struct Porter {
    i: usize,
    heap: usize,
    at: (f32, f32),
    mends: &'static str,
}

/// How near its middle one has to be to give what it carries, beyond where it stands, in cells.
const GIVES: f32 = 4.0;

impl Arena {
    /// The heaps of the room of the boss, in map cells.
    pub fn heaps(&self) -> &[(f32, f32)] {
        &self.heaps
    }

    pub(crate) fn pile_a_heap(&mut self, at: (f32, f32)) {
        self.heaps.push(at);
    }

    /// How many come from that heap now.
    pub(crate) fn porters_of(&self, heap: usize) -> usize {
        self.porters.iter().filter(|p| p.heap == heap).count()
    }

    /// Where each of them is, and its color.
    #[cfg(test)]
    pub(crate) fn porters_at(&self) -> impl Iterator<Item = ((f32, f32), f32)> {
        self.porters.iter().filter_map(|p| Some((p.at, self.structures[p.i].color()?)))
    }

    /// One comes out of a heap with that part, if there is room for it: beside it, on the side of
    /// the boss.
    pub(crate) fn send_a_porter(&mut self, heap: usize, mends: &'static str) -> bool {
        // Not the color one fires at him: one has to choose, him or them.
        let color = SHOT_LEVELS[heap % 2];
        let ((hx, hy), (bx, by)) = (self.heaps[heap], self.points(0).0);
        let far = (bx - hx).hypot(by - hy).max(1.0);
        let at = (hx + 28.0 * (bx - hx) / far, hy + 28.0 * (by - hy) / far);
        let (w, h) = waves::shape(EnemyKind::Child).size();
        let corner = ((at.0 - w as f32 / 2.0) as usize, (at.1 - h as f32 / 2.0) as usize);
        let child = waves::enemy(EnemyKind::Child, corner, color, 1, 0);
        if !self.has_room(&child) {
            return false;
        }
        self.add_structure(child);
        self.porters.push(Porter { i: self.structures.len() - 1, heap, at, mends });
        true
    }

    /// They go on, that fast, to the middle of the boss: who gets there mends what it came for.
    /// Open water stops them; who has the ice go from under it goes down.
    pub(crate) fn run_the_porters(&mut self, play: &mut Play, speed: f32, events: &mut Events) {
        let mut left = Vec::new();
        for mut p in std::mem::take(&mut self.porters) {
            if self.structures[p.i].is_broken() {
                continue;
            }
            let (x, y) = (p.at.0 as usize, p.at.1 as usize);
            if self.is_over_water((x, y, x + 1, y + 1)) {
                events.drowned.push(p.at);
                self.undo_a_porter(p.i);
                events.broken.push(p.i);
                continue;
            }
            let (bx, by) = self.points(0).0;
            let far = (bx - p.at.0).hypot(by - p.at.1).max(1.0);
            let (ux, uy) = ((bx - p.at.0) / far, (by - p.at.1) / far);
            let next = (p.at.0 + speed * ux, p.at.1 + speed * uy);
            // A little ahead of its feet.
            let ahead = (p.at.0 + 12.0 * ux, p.at.1 + 12.0 * uy);
            if self.ice_at(ahead) != Some(false) {
                if self.carry_a_porter(p.i, next) {
                    p.at = next;
                } else if self.is_by_the_boss(p.i) {
                    self.undo_a_porter(p.i);
                    self.regrow(play, p.mends);
                    self.mend_a_part(p.mends);
                    continue;
                }
            }
            left.push(p);
        }
        self.porters = left;
    }

    /// All of them are gone, at once.
    pub(crate) fn dismiss_the_porters(&mut self) {
        for p in std::mem::take(&mut self.porters) {
            if !self.structures[p.i].is_broken() {
                self.undo_a_porter(p.i);
            }
        }
    }

    fn undo_a_porter(&mut self, i: usize) {
        self.give_cells_back(i);
        self.structures[i].fall();
    }

    /// Moves it there: false if something is in the way.
    fn carry_a_porter(&mut self, i: usize, (x, y): (f32, f32)) -> bool {
        let (w, h) = self.structures[i].shape().size();
        let to = ((x - w as f32 / 2.0).max(0.0) as usize, (y - h as f32 / 2.0).max(0.0) as usize);
        if to == self.structures[i].position() {
            return true;
        }
        let blocks = |(j, o): (usize, &Structure)| j != i && !o.is_broken() && self.structures[i].overlaps_at(to, o);
        if self.structures.iter().enumerate().any(blocks) || self.structures[i].covers_any_at(to, self.player_cells()) {
            return false;
        }
        self.clear_cells(i);
        self.structures[i].move_to(to);
        self.fill_cells(i);
        true
    }

    fn is_by_the_boss(&self, i: usize) -> bool {
        let (x0, y0, x1, y1) = self.structures[i].bounds();
        let by = GIVES as usize;
        let around: Rect = (x0.saturating_sub(by), y0.saturating_sub(by), x1 + by, y1 + by);
        self.standing_numbers().into_iter().any(|j| self.structures[j].covers_any(around))
    }

    /// Its part of this name is as new.
    fn mend_a_part(&mut self, name: &'static str) {
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        parts.into_iter().for_each(|i| self.structures[i].mend(1.0));
    }
}
