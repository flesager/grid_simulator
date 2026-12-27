// SPDX-License-Identifier: GPL-3.0-or-later
//! Panes of glass that go with a boss: said again every tick, they are only there for as long. As a
//! window of the city, one keeps a color back, and stops the ship; but it is of any shape.

use super::Arena;
use super::sand::Dust;
use crate::structure::Rect;
use crate::tuning::PANE_TAKES;

/// One of them, as runs of map cells: a row, from where to where.
#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub dust: Dust,
    pub runs: Vec<(usize, usize, usize)>,
}

impl Pane {
    /// A straight one.
    pub(crate) fn of_box((x0, y0, x1, y1): Rect, dust: Dust) -> Self {
        Self { dust, runs: (y0..y1).map(|y| (y, x0, x1)).collect() }
    }

    fn covers(&self, (x0, y0, x1, y1): Rect) -> bool {
        self.runs.iter().any(|&(y, a, b)| (y0..y1).contains(&y) && a < x1 && x0 < b)
    }
}

impl Arena {
    /// The panes that go with the boss now.
    pub fn panes(&self) -> &[Pane] {
        &self.panes
    }

    /// One more, until the next tick.
    pub(crate) fn hold_a_pane(&mut self, pane: Pane) {
        self.panes.push(pane);
    }

    /// Whether some of these map cells are in one.
    pub(super) fn is_in_a_pane(&self, cells: Rect) -> bool {
        self.panes.iter().any(|p| p.covers(cells))
    }

    /// They take their color out of the waves that go through them.
    pub(super) fn tint_by_the_panes(&mut self) {
        for pane in self.panes.iter().filter(|p| p.dust != Dust::Plain) {
            for &(y, x0, x1) in &pane.runs {
                self.medium.tint((x0, y, x1, y + 1), pane.dust == Dust::Red, PANE_TAKES);
            }
        }
    }
}
