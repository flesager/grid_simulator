// SPDX-License-Identifier: GPL-3.0-or-later
//! Shapes of structures: any set of cells, not only rectangles.
//!
//! A footprint is a set of cells within its bounding box, in cells relative
//! to the box's top-left corner. A structure places it on the map. What
//! depends on the shape alone (its rows, its outline, the rings of its
//! skin) is worked out once here, not every tick.

/// Which side of a cell an outline edge lies on: the shape is on the other
/// side of the edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// A straight piece of a footprint's outline, from cell corner `from` to
/// cell corner `to` (relative to the footprint), along `side` of the cells
/// it borders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Where it starts: a cell corner, relative to the footprint's box.
    pub from: (usize, usize),
    /// Where it ends, right of or below `from`.
    pub to: (usize, usize),
    /// Which side of its cells it lies on.
    pub side: Side,
}

/// A shape: the cells it covers within its bounding box.
#[derive(Clone, Debug, PartialEq)]
pub struct Footprint {
    width: usize,
    height: usize,
    /// Row by row, whether each cell of the box is covered.
    covered: Vec<bool>,
    /// Runs of covered cells: (row, left, right), right exclusive.
    spans: Vec<(usize, usize, usize)>,
    /// Its outline, as straight runs.
    outline: Vec<Edge>,
}

impl Footprint {
    /// A full rectangle of `width` × `height` cells (both at least 1).
    pub fn rect(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "a {width}x{height} footprint has no cells");
        Self::from_box(width, height, vec![true; width * height])
    }

    /// The shape these cells make, and where its bounding box starts:
    /// `None` if there are no cells. Cells may repeat.
    pub fn from_cells(cells: impl IntoIterator<Item = (usize, usize)>) -> Option<(Self, (usize, usize))> {
        let cells: Vec<_> = cells.into_iter().collect();
        let left = cells.iter().map(|c| c.0).min()?;
        let top = cells.iter().map(|c| c.1).min()?;
        let width = cells.iter().map(|c| c.0).max()? + 1 - left;
        let height = cells.iter().map(|c| c.1).max()? + 1 - top;
        let mut covered = vec![false; width * height];
        for (x, y) in cells {
            covered[(y - top) * width + x - left] = true;
        }
        Some((Self::from_box(width, height, covered), (left, top)))
    }

    /// A shape drawn as text, one string per row: `#` covers a cell, any
    /// other character leaves it empty. Empty rows and columns around it
    /// are dropped. `None` if nothing is covered.
    pub fn from_rows(rows: &[&str]) -> Option<Self> {
        let cells = rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| row.chars().enumerate().filter(|&(_, c)| c == '#').map(move |(x, _)| (x, y)));
        Self::from_cells(cells).map(|(shape, _)| shape)
    }

    fn from_box(width: usize, height: usize, covered: Vec<bool>) -> Self {
        let mut shape = Self { width, height, covered, spans: Vec::new(), outline: Vec::new() };
        shape.spans = shape.find_spans();
        shape.outline = shape.find_outline(|_, _| false);
        shape
    }

    /// The same shape, with no outline where it touches what it is
    /// `joined` to (cells relative to its box): for a large shape cut in
    /// pieces that must look like one.
    pub(crate) fn joined_to(mut self, joined: impl Fn(i64, i64) -> bool) -> Self {
        self.outline = self.find_outline(joined);
        self
    }

    /// The same, as in a mirror: its left is its right.
    pub(crate) fn mirrored(&self) -> Self {
        let last = self.size().0 - 1;
        Self::from_cells(self.cells().map(|(x, y)| (last - x, y))).expect("it has cells").0
    }

    /// Size of its bounding box, in cells.
    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Whether it covers this cell (relative to its box; false outside).
    pub fn covers(&self, x: i64, y: i64) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.width
            && (y as usize) < self.height
            && self.covered[y as usize * self.width + x as usize]
    }

    /// The cells it covers, row by row, relative to its box.
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.spans.iter().flat_map(|&(y, x0, x1)| (x0..x1).map(move |x| (x, y)))
    }

    /// How many cells it covers.
    pub fn area(&self) -> usize {
        self.spans.iter().map(|&(_, x0, x1)| x1 - x0).sum()
    }

    /// Its cells as runs along rows: (row, left, right), right exclusive.
    pub fn spans(&self) -> &[(usize, usize, usize)] {
        &self.spans
    }

    /// Its outline: every cell side between a covered cell and an empty
    /// one (or the box's edge), joined into straight runs.
    pub fn outline(&self) -> &[Edge] {
        &self.outline
    }

    /// The cells around it up to `depth` rings away, relative to its box,
    /// with their ring: 1 touches the shape (sides or corners), 2 touches
    /// ring 1, and so on. Row by row.
    pub(crate) fn rings(&self, depth: usize) -> Vec<(i64, i64, usize)> {
        let d = depth as i64;
        let (w, h) = (self.width as i64 + 2 * d, self.height as i64 + 2 * d);
        // Ring of each cell of the box grown by `depth`: 0 on the shape,
        // then grown one ring at a time (a cell next to ring k − 1).
        let mut ring = vec![usize::MAX; (w * h) as usize];
        for (x, y) in self.cells() {
            ring[((y as i64 + d) * w + x as i64 + d) as usize] = 0;
        }
        for k in 1..=depth {
            let previous = ring.clone();
            for y in 0..h {
                for x in 0..w {
                    let i = (y * w + x) as usize;
                    if ring[i] != usize::MAX {
                        continue;
                    }
                    let near = (-1..=1).any(|oy| {
                        (-1..=1).any(|ox| {
                            let (nx, ny) = (x + ox, y + oy);
                            nx >= 0 && ny >= 0 && nx < w && ny < h && previous[(ny * w + nx) as usize] == k - 1
                        })
                    });
                    if near {
                        ring[i] = k;
                    }
                }
            }
        }
        let cells = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        cells
            .filter_map(|(x, y)| {
                let k = ring[(y * w + x) as usize];
                (k >= 1 && k <= depth).then_some((x - d, y - d, k))
            })
            .collect()
    }

    fn find_spans(&self) -> Vec<(usize, usize, usize)> {
        let mut spans = Vec::new();
        for y in 0..self.height {
            let mut x = 0;
            while x < self.width {
                if self.covered[y * self.width + x] {
                    let start = x;
                    while x < self.width && self.covered[y * self.width + x] {
                        x += 1;
                    }
                    spans.push((y, start, x));
                } else {
                    x += 1;
                }
            }
        }
        spans
    }

    /// Its outline, but for the sides that touch what it is joined to:
    /// cells out of the shape, relative to its box.
    fn find_outline(&self, joined: impl Fn(i64, i64) -> bool) -> Vec<Edge> {
        let (w, h) = (self.width as i64, self.height as i64);
        let mut edges = Vec::new();
        // Along rows: top and bottom sides.
        for (side, dy, line) in [(Side::Top, -1, 0), (Side::Bottom, 1, 1)] {
            for y in 0..h {
                let exposed = |x: i64| self.covers(x, y) && !self.covers(x, y + dy) && !joined(x, y + dy);
                let mut x = 0;
                while x < w {
                    if exposed(x) {
                        let start = x;
                        while x < w && exposed(x) {
                            x += 1;
                        }
                        let row = (y + line) as usize;
                        edges.push(Edge { from: (start as usize, row), to: (x as usize, row), side });
                    } else {
                        x += 1;
                    }
                }
            }
        }
        // Along columns: left and right sides.
        for (side, dx, line) in [(Side::Left, -1, 0), (Side::Right, 1, 1)] {
            for x in 0..w {
                let exposed = |y: i64| self.covers(x, y) && !self.covers(x + dx, y) && !joined(x + dx, y);
                let mut y = 0;
                while y < h {
                    if exposed(y) {
                        let start = y;
                        while y < h && exposed(y) {
                            y += 1;
                        }
                        let column = (x + line) as usize;
                        edges.push(Edge { from: (column, start as usize), to: (column, y as usize), side });
                    } else {
                        y += 1;
                    }
                }
            }
        }
        edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_is_one_span_per_row_and_four_edges() {
        let r = Footprint::rect(3, 2);
        assert_eq!(r.size(), (3, 2));
        assert_eq!(r.area(), 6);
        assert_eq!(r.spans(), &[(0, 0, 3), (1, 0, 3)]);
        assert_eq!(r.outline().len(), 4);
        assert!(r.outline().contains(&Edge { from: (0, 0), to: (3, 0), side: Side::Top }));
        assert!(r.outline().contains(&Edge { from: (3, 0), to: (3, 2), side: Side::Right }));
    }

    #[test]
    fn a_shape_drawn_as_text() {
        let l = Footprint::from_rows(&["", "..#.", "..#.", "..###"]).unwrap();
        assert_eq!(l.size(), (3, 3));
        assert_eq!(l.area(), 5);
        assert!(l.covers(0, 0) && l.covers(2, 2) && !l.covers(1, 0) && !l.covers(-1, 0));
        // An L: 6 straight runs around it.
        assert_eq!(l.outline().len(), 6);
        assert_eq!(Footprint::from_rows(&["...", ""]), None);
    }

    #[test]
    fn cells_give_back_their_place() {
        let (shape, at) = Footprint::from_cells([(10, 5), (11, 5), (11, 6), (10, 5)]).unwrap();
        assert_eq!(at, (10, 5));
        assert_eq!(shape.cells().collect::<Vec<_>>(), vec![(0, 0), (1, 0), (1, 1)]);
        assert_eq!(Footprint::from_cells([]), None);
    }

    #[test]
    fn rings_around_a_rectangle_are_square_rings() {
        let r = Footprint::rect(3, 2);
        let rings = r.rings(2);
        // Two rings around a 3x2 box: a 7x6 box minus the shape.
        assert_eq!(rings.len(), 7 * 6 - 6);
        assert!(rings.contains(&(-1, -1, 1)) && rings.contains(&(-2, 3, 2)) && rings.contains(&(3, 1, 1)));
    }

    #[test]
    fn rings_follow_the_shape_into_its_hollows() {
        // A U: the hollow cell inside is ring 1, touching the shape.
        let u = Footprint::from_rows(&["#.#", "###"]).unwrap();
        let rings = u.rings(1);
        assert!(rings.contains(&(1, 0, 1)));
        assert_eq!(rings.iter().filter(|r| r.2 == 1).count(), 5 * 4 - 5);
    }
}
