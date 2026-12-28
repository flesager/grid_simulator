// SPDX-License-Identifier: GPL-3.0-or-later
//! What the artist drew in cells and nothing meets: a drawing of `art/monsters`, laid where one wants,
//! turned the way one wants.

use crate::shapes::{Part, Point, Shape};

/// A drawing: runs of cells of one letter, from its point, its front downward.
pub(super) struct Sprite {
    runs: Vec<(char, f32, f32, f32)>,
}

impl Sprite {
    /// From the text of a file: `Point: (x, y).` in its heading, then its rows.
    pub(super) fn read(text: &str) -> Self {
        let point = text.lines().find_map(|l| l.strip_prefix("; Point: (")?.strip_suffix(").")?.split_once(", "));
        let (x0, y0) = point.expect("the point of a drawing");
        let (x0, y0): (f32, f32) = (x0.parse().expect("a number"), y0.parse().expect("a number"));
        let mut runs = Vec::new();
        for (y, row) in text.lines().filter(|l| !l.starts_with(';')).enumerate() {
            let cells: Vec<char> = row.chars().collect();
            let mut x = 0;
            while x < cells.len() {
                let end = cells[x..].iter().position(|&c| c != cells[x]).map_or(cells.len(), |n| x + n);
                if cells[x] != '.' {
                    runs.push((cells[x], x as f32 - x0, end as f32 - x0, y as f32 - y0));
                }
                x = end;
            }
        }
        Self { runs }
    }

    /// Its point there, its front that way, in radians; a color for each letter, or none.
    pub(super) fn lay(&self, at: Point, front: f32, color: impl Fn(char) -> Option<[u8; 4]>, parts: &mut Vec<Part>) {
        let (sin, cos) = (front - std::f32::consts::FRAC_PI_2).sin_cos();
        let on = |x: f32, y: f32| (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos);
        // A little over the next row: no line of light between two.
        const OVER: f32 = 0.06;
        for &(letter, x0, x1, y) in &self.runs {
            if let Some(color) = color(letter) {
                let corners = vec![on(x0, y), on(x1, y), on(x1, y + 1.0 + OVER), on(x0, y + 1.0 + OVER)];
                parts.push(Part { shape: Shape::Fan(corners), color });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_is_laid_by_its_point_and_turned() {
        let sprite = Sprite::read("; A thing\n; Point: (1, 0).\n.##\no..\n");
        let mut parts = Vec::new();
        sprite.lay((10.0, 20.0), std::f32::consts::FRAC_PI_2, |c| (c == '#').then_some([1; 4]), &mut parts);
        let [Part { shape: Shape::Fan(corners), .. }] = &parts[..] else { panic!("{}", parts.len()) };
        assert_eq!((corners[0], corners[1]), ((10.0, 20.0), (12.0, 20.0)));
    }
}
