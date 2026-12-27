// SPDX-License-Identifier: GPL-3.0-or-later
//! Ground that waves change, block by block: which block is where, and how cold and how hot what
//! passes over one is. Water and ice, sand and glass stand on it.

use super::Arena;
use crate::path_gen::BLOCK;
use crate::structure::Rect;

/// Which of some blocks is where, in the box around them all: where it starts, how many across.
#[derive(Clone, Debug)]
pub(super) struct Plot {
    from: (usize, usize),
    across: usize,
    here: Vec<Option<usize>>,
}

/// The map cells of a block, counted in blocks.
pub(super) fn cells_of((x, y): (usize, usize)) -> Rect {
    let (x, y) = (x * BLOCK, y * BLOCK);
    (x, y, x + BLOCK, y + BLOCK)
}

impl Plot {
    pub(super) fn new(blocks: impl Iterator<Item = (usize, usize)> + Clone) -> Self {
        let from = (blocks.clone().map(|b| b.0).min().unwrap_or(0), blocks.clone().map(|b| b.1).min().unwrap_or(0));
        let to =
            (blocks.clone().map(|b| b.0 + 1).max().unwrap_or(0), blocks.clone().map(|b| b.1 + 1).max().unwrap_or(0));
        let across = to.0 - from.0;
        let mut here = vec![None; across * (to.1 - from.1)];
        for (k, (x, y)) in blocks.enumerate() {
            here[(y - from.1) * across + x - from.0] = Some(k);
        }
        Self { from, across, here }
    }

    /// The numbers of the blocks that some of these map cells are in.
    pub(super) fn under(&self, (x0, y0, x1, y1): Rect) -> impl Iterator<Item = usize> {
        let rows = y0 / BLOCK..=(y1 - 1) / BLOCK;
        let all = rows.flat_map(move |y| (x0 / BLOCK..=(x1 - 1) / BLOCK).map(move |x| (x, y)));
        all.filter_map(|(x, y)| {
            let (x, y) = (x.checked_sub(self.from.0)?, y.checked_sub(self.from.1)?);
            if x < self.across { *self.here.get(y * self.across + x)? } else { None }
        })
    }
}

/// What changes nothing, as a strength: far under all that would ever do.
const STIRS: f32 = 1e-5;

/// How blue, and how red, a wave of this length is, from 0 to 1: green is neither.
fn cold_and_hot(wavelength: f32) -> (f32, f32) {
    (((28.0 - wavelength) / 8.0).clamp(0.0, 1.0), ((wavelength - 48.0) / 10.0).clamp(0.0, 1.0))
}

impl Arena {
    /// The cold and the heat of what passes over a block with these bounds: the square of its
    /// height, for as much of it as is blue, or red.
    pub(super) fn cold_and_heat_over(&self, (x0, y0, ..): Rect) -> (f32, f32) {
        let points = [(1, 1), (4, 1), (1, 4), (4, 4)].map(|(dx, dy)| (x0 + dx, y0 + dy));
        let strength = points.iter().map(|p| self.medium.value(p.0, p.1).powi(2)).sum::<f32>() / 4.0;
        if strength <= STIRS {
            return (0.0, 0.0);
        }
        let own = self.medium.own_wavelength(x0 + BLOCK / 2, y0 + BLOCK / 2);
        let (cold, hot) = own.map_or((0.0, 0.0), cold_and_hot);
        (cold * strength, hot * strength)
    }
}
