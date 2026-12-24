// SPDX-License-Identifier: GPL-3.0-or-later
//! The flat shapes that what moves is drawn with, painted alike by the window and by the
//! `snapshot` tool.

/// A point, in map cells.
pub type Point = (f32, f32);

/// A part of the map that is shown: left, top, right, bottom, in cells.
pub type View = (f32, f32, f32, f32);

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

/// A straight line, half as wide as that, a little longer than from one point to the
/// other for the next one to join it.
pub fn stroke(from: Point, to: Point, half: f32, color: [u8; 4]) -> Part {
    let long = (to.0 - from.0).hypot(to.1 - from.1);
    along(from, to, (-0.4 * half, long + 0.4 * half, -half, half), color)
}

/// An arc of a circle, from one angle to another, half as wide as that.
pub fn arc(at: Point, radius: f32, (from, to): (f32, f32), half: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    // The larger the circle, the longer a piece can be and still look round.
    let long = (0.8 * radius).sqrt().max(2.5);
    let steps = ((to - from).abs() * radius / long).ceil().max(2.0) as usize;
    let point = |k: usize| {
        let angle = from + (to - from) * k as f32 / steps as f32;
        (at.0 + radius * angle.cos(), at.1 + radius * angle.sin())
    };
    // End to end: what is faint would show twice where they meet.
    parts.extend((0..steps).map(|k| line(point(k), point(k + 1), 2.0 * half, color)));
}

/// Whether something around there may show in the view.
pub fn is_near(view: View, (x, y): Point) -> bool {
    const MORE: f32 = 60.0;
    x > view.0 - MORE && x < view.2 + MORE && y > view.1 - MORE && y < view.3 + MORE
}
