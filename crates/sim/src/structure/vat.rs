// SPDX-License-Identifier: GPL-3.0-or-later
//! Vats: one drinks blue and red, each in its own column, and keeps them. What it does
//! once they are at their marks, or too full, is the arena's (`arena/vats.rs`).

use super::{Absorbed, Kind, Rect, Structure, placed, sensitivity};
use crate::tuning::{DAMAGE_PER_ENERGY, SHOT_LEVELS, VAT_CHARGE, VAT_SPILLS};

/// What a vat holds, as shares of what makes it spill: blue, red.
pub type Columns = [f32; 2];

/// How much of a wave a vat drinks as blue, and as red. Where both cross, the wavelength
/// is between theirs, the nearer to that of the stronger: so green is some of each.
pub(super) fn drinks(wavelength: f32) -> [f32; 2] {
    let [blue, _, red] = SHOT_LEVELS;
    let share = ((wavelength - blue) / (red - blue)).clamp(0.0, 1.0);
    // Violet, beyond red, is neither.
    let taken = if wavelength > red { sensitivity(red, wavelength) } else { 1.0 };
    [taken * (1.0 - share), taken * share]
}

impl Structure {
    /// A rectangular vat, empty.
    pub fn vat(rect: Rect) -> Self {
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Vat)
    }

    /// What its columns hold, if it is a vat.
    pub fn columns(&self) -> Option<Columns> {
        (self.kind == Kind::Vat).then_some(self.columns)
    }

    /// What of its skin's absorption at a wavelength counts, and for a vat, in which column.
    pub(crate) fn split(&self, energy: f32, wavelength: f32) -> Absorbed {
        if self.is_moss() {
            // It swallows all of it, and only what is red burns it.
            return Absorbed { energy: energy * sensitivity(SHOT_LEVELS[2], wavelength), ..Absorbed::default() };
        }
        if self.kind != Kind::Vat {
            return Absorbed { energy, ..Absorbed::default() };
        }
        let [blue, red] = drinks(wavelength);
        let all = (blue + red).max(1e-9);
        Absorbed { energy: energy * blue / all, red: energy * red / all, ..Absorbed::default() }
    }

    /// Takes in what a tick brought: true if it is more than an echo.
    pub(super) fn drink(&mut self, Absorbed { energy, red, .. }: Absorbed) {
        const ECHO: f32 = 0.0002;
        self.busy = self.busy.saturating_sub(1);
        let poured = [0, 1].map(|k| [energy, red][k] * DAMAGE_PER_ENERGY / VAT_CHARGE[k]);
        self.columns = [0, 1].map(|k| self.columns[k] + poured[k]);
        self.quiet = if poured.iter().any(|&p| p > ECHO) { 0 } else { self.quiet + 1 };
    }

    /// For how many ticks nothing was poured in it.
    pub(crate) fn quiet_for(&self) -> u32 {
        self.quiet
    }

    /// Empties it; it does not drink what it spills.
    pub(crate) fn empty(&mut self) {
        self.columns = [0.0; 2];
        self.busy = VAT_SPILLS;
    }

    /// Pours that much in it at once.
    #[cfg(test)]
    pub(crate) fn pour(&mut self, columns: Columns) {
        self.columns = columns;
    }

    /// Its marks are met, for good.
    pub(crate) fn is_right(&mut self, tick: u64) {
        self.on = Some(tick);
    }
}
