// SPDX-License-Identifier: GPL-3.0-or-later
//! The flat shapes that what moves is drawn with, painted alike by the window and by the
//! `snapshot` tool.

/// A point, in map cells.
type Point = (f32, f32);

/// A flat shape, in map cells.
pub enum Shape {
    /// Its center and radius.
    Disc(Point, f32),
    /// Its corners, in turn; all of it can be seen from the first one.
    Fan(Vec<Point>),
}

/// A shape and its color, its opacity included, in the order they are painted.
pub struct Part {
    pub shape: Shape,
    pub color: [u8; 4],
}

/// A straight box along the way from one point to another: from `a0` to `a1` along it,
/// from `b0` to `b1` across it.
pub fn along(from: Point, to: Point, (a0, a1, b0, b1): (f32, f32, f32, f32), color: [u8; 4]) -> Part {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1e-3);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let place = |(a, b): Point| (from.0 + a * ux - b * uy, from.1 + a * uy + b * ux);
    Part { shape: Shape::Fan([(a0, b0), (a1, b0), (a1, b1), (a0, b1)].map(place).into()), color }
}

/// A straight line from one point to another, that wide.
pub fn line(from: Point, to: Point, wide: f32, color: [u8; 4]) -> Part {
    let long = (to.0 - from.0).hypot(to.1 - from.1);
    along(from, to, (0.0, long, -wide / 2.0, wide / 2.0), color)
}
