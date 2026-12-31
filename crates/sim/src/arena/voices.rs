// SPDX-License-Identifier: GPL-3.0-or-later
//! The two voices of the ship, one a cannon: somebody can take one away for a while; or part them, and the big
//! one is across the room then, the other way round, and does all that the small one does.

use super::{Arena, Unit};

impl Arena {
    /// Takes one of the voices of the ship away, for so many ticks: that cannon is silent.
    pub(crate) fn take_a_voice(&mut self, cannon: usize, lasts: u64) {
        self.silent_until[cannon] = self.tick + lasts;
    }

    pub(crate) fn give_the_voices_back(&mut self) {
        self.silent_until = [0; 2];
        self.parted = None;
    }

    /// Parts the two voices, on both sides of that point; or puts them together again.
    pub(crate) fn part_the_voices(&mut self, about: Option<(f32, f32)>) {
        self.parted = about;
    }

    /// The big voice, if somebody parted it from the small one: where it is, and the way it aims.
    pub fn other_half(&self) -> Option<((f32, f32), (f32, f32))> {
        let (x, y) = self.parted?;
        let ship = &self.player;
        Some(((2.0 * x - ship.x, 2.0 * y - ship.y), (-ship.aim.0, -ship.aim.1)))
    }

    /// The ship that cannon is of: itself, or its other half.
    pub(super) fn whose_cannon(&self, cannon: usize) -> Unit {
        match self.other_half() {
            Some(((x, y), aim)) if cannon == 1 => Unit { x, y, aim, ..self.player },
            _ => self.player,
        }
    }

    /// Whether that cannon has no voice, for now.
    pub fn is_silent(&self, cannon: usize) -> bool {
        self.tick < self.silent_until[cannon]
    }

    /// The cannon the ship used last.
    pub(crate) fn last_voice(&self) -> usize {
        let fired = |k: usize| self.player.cannons()[k].fired_at().unwrap_or(0);
        usize::from(fired(1) > fired(0))
    }
}
