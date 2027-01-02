// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a field is open, row by row: nothing moves in the middle of the rock, and half of what a room has
//! around it is rock. It changes nothing but speed.

/// Fewest walls in a row worth going round: shorter ones are computed for nothing.
const WORTH_IT: usize = 32;

/// For each row, the runs of cells (from, to, exclusive) out of which there are only walls. What becomes a wall
/// may stay in them.
#[derive(Clone, Default)]
pub(crate) struct Open {
    rows: Vec<Vec<(usize, usize)>>,
    /// The rows to look at again.
    stale: Vec<usize>,
}

impl Open {
    /// All of a field `width` cells wide and `height` high, to be looked at once it has its walls.
    pub(crate) fn new(width: usize, height: usize) -> Self {
        Self { rows: vec![vec![(0, width)]; height], stale: (0..height).collect() }
    }

    /// All of it, whatever its walls.
    #[cfg(test)]
    pub(crate) fn all(width: usize, height: usize) -> Self {
        Self { stale: Vec::new(), ..Self::new(width, height) }
    }

    /// All of it again, every row to be looked at once its walls are back.
    pub(crate) fn forget(&mut self, width: usize) {
        self.rows.iter_mut().for_each(|row| {
            row.clear();
            row.push((0, width));
        });
        self.stale = (0..self.rows.len()).collect();
    }

    /// The cells `x0..x1` of row `y` are no longer walls.
    pub(crate) fn opened(&mut self, y: usize, (x0, x1): (usize, usize)) {
        let row = &mut self.rows[y];
        if x0 == x1 || row.iter().any(|&(from, to)| from <= x0 && x1 <= to) {
            return;
        }
        // One run over those it touches, in their order.
        let joins = |&(from, to): &(usize, usize)| from <= x1 && x0 <= to;
        let one = row.iter().copied().filter(joins).fold((x0, x1), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        row.retain(|run| !joins(run));
        row.push(one);
        row.sort_unstable();
    }

    /// Looks at the rows that need it: `is_shut` tells, for a cell of one, whether nothing ever moves there.
    pub(crate) fn refresh(&mut self, width: usize, is_shut: impl Fn(usize, usize) -> bool) {
        for y in std::mem::take(&mut self.stale) {
            let row = &mut self.rows[y];
            row.clear();
            for x in (0..width).filter(|&x| !is_shut(x, y)) {
                match row.last_mut() {
                    Some((_, to)) if x < *to + WORTH_IT => *to = x + 1,
                    _ => row.push((x, x + 1)),
                }
            }
        }
    }

    /// Whether rows are to be looked at again.
    pub(crate) fn is_stale(&self) -> bool {
        !self.stale.is_empty()
    }

    /// The runs of row `y`, among these cells.
    pub(crate) fn runs(&self, y: usize, (left, right): (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
        let within = move |&(from, to): &(usize, usize)| (from.max(left), to.min(right));
        self.rows[y].iter().map(within).filter(|(from, to)| from < to)
    }
}
