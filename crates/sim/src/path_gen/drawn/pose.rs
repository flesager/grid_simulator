// SPDX-License-Identifier: GPL-3.0-or-later
//! A drawing in one of its eight positions on the map.

use super::{BLOCK, Box, Point, add};
use crate::footprint::Side;

/// A drawing put on the map: which way one goes through it, whether it is seen in a
/// mirror, and its corner, in blocks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    size: Point,
    heading: Point,
    flipped: bool,
    pub(super) corner: Point,
}

impl Pose {
    pub(super) fn new(size: Point, heading: Point, flipped: bool) -> Self {
        Self { size, heading, flipped, corner: (0, 0) }
    }

    /// Where a corner of blocks of the drawing goes.
    pub(super) fn point(&self, (x, y): Point) -> Point {
        let (w, h) = self.size;
        let y = if self.flipped { h - y } else { y };
        let turned = match self.heading {
            (1, 0) => (x, y),
            (0, 1) => (h - y, x),
            (-1, 0) => (w - x, h - y),
            _ => (y, w - x),
        };
        add(self.corner, turned)
    }

    pub(super) fn rect(&self, (x0, y0, x1, y1): Box) -> Box {
        let (a, b) = (self.point((x0, y0)), self.point((x1, y1)));
        (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }

    pub(super) fn block(&self, (x, y): Point) -> Point {
        let r = self.rect((x, y, x + 1, y + 1));
        (r.0, r.1)
    }

    pub(super) fn all(&self) -> Box {
        self.rect((0, 0, self.size.0, self.size.1))
    }

    /// The same, moved so that this point of the drawing goes there.
    pub(super) fn with(self, point: Point, there: Point) -> Self {
        let at = self.point(point);
        Self { corner: add(self.corner, (there.0 - at.0, there.1 - at.1)), ..self }
    }

    /// The middle of a block, in map cells.
    pub(super) fn middle(&self, at: Point) -> (f32, f32) {
        let (x, y) = self.block(at);
        (((x as f32) + 0.5) * BLOCK as f32, ((y as f32) + 0.5) * BLOCK as f32)
    }

    /// The side of the map that a side of the drawing goes to.
    pub(super) fn side(&self, side: Side) -> Side {
        let way = match side {
            Side::Left => (-1, 0),
            Side::Right => (1, 0),
            Side::Top => (0, -1),
            Side::Bottom => (0, 1),
        };
        let (from, to) = (self.point((0, 0)), self.point(way));
        match (to.0 - from.0, to.1 - from.1) {
            (-1, _) => Side::Left,
            (1, _) => Side::Right,
            (_, -1) => Side::Top,
            _ => Side::Bottom,
        }
    }
}
