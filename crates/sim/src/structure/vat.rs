// SPDX-License-Identifier: GPL-3.0-or-later
//! Vats: one drinks blue and red, each in its own column, and keeps them. What it does
//! once they are at their marks, or too full, is the arena's (`arena/vats.rs`).

use super::{Absorbed, Kind, Rect, Structure, absorbed, exposure, placed, sensitivity};
use crate::footprint::Side;
use crate::tuning::{DAMAGE_PER_ENERGY, SHOT_LEVELS, VAT_CHARGE, VIOLET, YELLOW, YELLOW_IS_PURE};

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

    /// A conch: it drinks as a vat does, but by its mouth, where its own echo comes back.
    pub fn conch(rect: Rect, mouth: Side) -> Self {
        let mut conch = Self::vat(rect);
        let (w, h) = ((rect.2 - rect.0) as i64, (rect.3 - rect.1) as i64);
        let before_it = |&&(x, y, _): &&(i64, i64, f32)| match mouth {
            Side::Left => x < 0,
            Side::Right => x >= w,
            Side::Top => y < 0,
            Side::Bottom => y >= h,
        };
        conch.skin = conch.skin.iter().filter(|c| !before_it(c)).copied().collect();
        conch
    }

    /// What its columns hold, if it is a vat.
    pub fn columns(&self) -> Option<Columns> {
        (self.kind == Kind::Vat).then_some(self.columns)
    }

    /// What a cell of its skin takes from a wave (how fast it moves there, its own wavelength,
    /// and how much the skin slows it), taken for one of this wavelength: what counts, and for a
    /// vat, in which column.
    pub(crate) fn split(&self, (velocity, own, damping): (f32, f32, f32), wavelength: f32) -> Absorbed {
        let energy = absorbed(velocity, own, damping);
        if let Some(t) = self.as_trigger().filter(|t| t.pure) {
            let [blue, green, red] = SHOT_LEVELS;
            let rest = [blue, green, red, VIOLET, YELLOW].into_iter().filter(|&c| c != t.color);
            let rest: f32 = rest.map(|c| exposure(velocity, wavelength, c)).sum();
            let others = YELLOW_IS_PURE * rest - exposure(velocity, wavelength, t.color);
            return Absorbed { energy, others, ..Absorbed::default() };
        }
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

    /// Whether it only minds pure waves of its color, as they are out of any light.
    pub(crate) fn is_pure(&self) -> bool {
        self.as_trigger().is_some_and(|t| t.pure)
    }

    /// Whether it is a trigger that only a conch sets off.
    pub(crate) fn wants_yellow(&self) -> bool {
        self.as_trigger().is_some_and(|t| t.color == YELLOW)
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

    /// Empties it; for so many ticks it drinks nothing, what it spilled the first.
    pub(crate) fn empty_for(&mut self, ticks: u32) {
        self.columns = [0.0; 2];
        self.busy = ticks;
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
