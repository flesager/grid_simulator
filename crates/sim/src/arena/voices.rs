// SPDX-License-Identifier: GPL-3.0-or-later
//! The two voices of the ship, one a cannon: somebody can take one away for a while.

use super::Arena;

impl Arena {
    /// Takes one of the voices of the ship away, for so many ticks: that cannon is silent.
    pub(crate) fn take_a_voice(&mut self, cannon: usize, lasts: u64) {
        self.silent_until[cannon] = self.tick + lasts;
    }

    pub(crate) fn give_the_voices_back(&mut self) {
        self.silent_until = [0; 2];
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
