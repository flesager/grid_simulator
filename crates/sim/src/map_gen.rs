// SPDX-License-Identifier: GPL-3.0-or-later
//! Random maps (user's decision): hard scenery only, no enemies (they come
//! in waves, see `waves`). Rocks of random shapes, walls, and mirrors:
//! thin plates at any angle that bounce shots elsewhere. The same seed
//! gives the same map.

use crate::footprint::Footprint;
use crate::map::{Map, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::rng::Rng;
use crate::structure::{Rect, Structure};

/// Cells per block of a rock: rocks are drawn on a coarse grid, like text
/// maps.
const BLOCK: usize = 12;
/// Clear ground kept around the start, in cells.
const START_CLEARING: usize = 135;
/// Clear ground kept between two structures, in cells: room to fly
/// between them.
const GAP: usize = 27;

/// Structures per screen of map, of each sort.
const ROCKS_PER_SCREEN: f32 = 4.0;
const WALLS_PER_SCREEN: f32 = 0.8;
const MIRRORS_PER_SCREEN: f32 = 1.0;

impl Map {
    /// The game's random map from `seed`: `RANDOM_MAP_SCREENS` screens.
    pub fn random(seed: u64) -> Map {
        Self::generate(seed, crate::tuning::RANDOM_MAP_SCREENS)
    }

    /// A random map of `screens` screens (across, down), from `seed`; the
    /// player starts in the middle.
    pub fn generate(seed: u64, screens: (usize, usize)) -> Map {
        let most = crate::map::MAX_SCREENS;
        assert!((1..=most).contains(&screens.0) && (1..=most).contains(&screens.1), "{screens:?} screens: 1 to {most}");
        let (width, height) = (screens.0 * SCREEN_WIDTH, screens.1 * SCREEN_HEIGHT);
        let start = (width as f32 / 2.0, height as f32 / 2.0);
        let mut rng = Rng::new(seed);
        let count = |per_screen: f32| (per_screen * (screens.0 * screens.1) as f32).round() as usize;
        let mut placed: Vec<Structure> = Vec::new();
        let place = |s: Structure, placed: &mut Vec<Structure>| {
            if fits(&s, &placed[..], (width, height), start) {
                placed.push(s);
            }
        };
        // Mirrors and walls first: rocks fill the room left.
        for _ in 0..count(MIRRORS_PER_SCREEN) {
            let shape = mirror(&mut rng);
            let at = random_at(&mut rng, shape.size(), (width, height));
            place(Structure::mirror_shaped(at, shape), &mut placed);
        }
        for _ in 0..count(WALLS_PER_SCREEN) {
            let (long, thick) = (rng.range(90, 240), rng.range(9, 15));
            let size = if rng.chance(0.5) { (long, thick) } else { (thick, long) };
            let at = random_at(&mut rng, size, (width, height));
            place(Structure::scenery((at.0, at.1, at.0 + size.0, at.1 + size.1)), &mut placed);
        }
        for _ in 0..count(ROCKS_PER_SCREEN) {
            let shape = rock(&mut rng);
            let at = random_at(&mut rng, shape.size(), (width, height));
            place(Structure::scenery_shaped(at, shape), &mut placed);
        }
        Map { width, height, start, structures: placed, ..Map::default() }
    }
}

/// A random place for a box of `size` on a `map`-sized map: its top-left
/// corner, a few cells off the edges.
fn random_at(rng: &mut Rng, size: (usize, usize), map: (usize, usize)) -> (usize, usize) {
    let margin = 6;
    let x = rng.range(margin, (map.0 - size.0 - margin).max(margin + 1));
    let y = rng.range(margin, (map.1 - size.1 - margin).max(margin + 1));
    (x, y)
}

/// Whether `s` can go on the map: on it, clear of the start, and `GAP`
/// away from every structure already placed (by their boxes).
fn fits(s: &Structure, placed: &[Structure], map: (usize, usize), start: (f32, f32)) -> bool {
    let (x0, y0, x1, y1) = s.bounds();
    if x1 + 2 > map.0 || y1 + 2 > map.1 {
        return false;
    }
    let grown = |(a0, b0, a1, b1): Rect, by: usize| (a0.saturating_sub(by), b0.saturating_sub(by), a1 + by, b1 + by);
    let clearing = START_CLEARING as f32;
    let near_start = (x0 as f32) < start.0 + clearing
        && start.0 - clearing < x1 as f32
        && (y0 as f32) < start.1 + clearing
        && start.1 - clearing < y1 as f32;
    let (a0, b0, a1, b1) = grown(s.bounds(), GAP);
    !near_start
        && !placed.iter().any(|o| {
            let (c0, d0, c1, d1) = o.bounds();
            a0 < c1 && c0 < a1 && b0 < d1 && d0 < b1
        })
}

/// A rock: a random blob of 3 to 12 blocks, each `BLOCK` cells, grown one
/// block at a time from a first one.
fn rock(rng: &mut Rng) -> Footprint {
    let blocks = rng.range(3, 13);
    let mut chars = vec![(4usize, 4usize)];
    while chars.len() < blocks {
        let (x, y) = chars[rng.below(chars.len())];
        let next = match rng.below(4) {
            0 => (x + 1, y),
            1 => (x.saturating_sub(1), y),
            2 => (x, y + 1),
            _ => (x, y.saturating_sub(1)),
        };
        if !chars.contains(&next) {
            chars.push(next);
        }
    }
    let cells = chars
        .into_iter()
        .flat_map(|(x, y)| (0..BLOCK).flat_map(move |dy| (0..BLOCK).map(move |dx| (x * BLOCK + dx, y * BLOCK + dy))));
    Footprint::from_cells(cells).expect("a rock has blocks").0
}

/// A mirror: a straight plate 3 to 5 cells thick and 45 to 120 long, at a
/// random angle.
pub(crate) fn mirror(rng: &mut Rng) -> Footprint {
    let length = rng.range(45, 121) as f32;
    let half_thickness = if rng.chance(0.5) { 1.5 } else { 2.25 };
    let angle = rng.unit() * std::f32::consts::PI;
    let (dx, dy) = (angle.cos(), angle.sin());
    // Cells whose centers lie within the plate: along the line, and no
    // farther from it than half its thickness.
    let reach = (length / 2.0 + 2.0) as i64;
    let cells = (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x, y))).filter(|&(x, y)| {
        let (px, py) = (x as f32, y as f32);
        let along = px * dx + py * dy;
        let across = -px * dy + py * dx;
        along.abs() <= length / 2.0 && across.abs() <= half_thickness
    });
    let cells = cells.map(|(x, y)| ((x + reach) as usize, (y + reach) as usize));
    Footprint::from_cells(cells).expect("a mirror has cells").0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_random_map_is_valid_and_the_same_for_the_same_seed() {
        for seed in 0..20 {
            let map = Map::generate(seed, (4, 4));
            assert_eq!(map.check(), Ok(()), "seed {seed}");
            assert_eq!((map.width, map.height), (4 * SCREEN_WIDTH, 4 * SCREEN_HEIGHT));
            assert!(map.structures.len() > 20, "seed {seed}: only {} structures", map.structures.len());
            assert!(map.structures.iter().any(Structure::is_mirror), "seed {seed}: no mirror");
            assert!(map.structures.iter().all(|s| !s.is_breakable()), "only hard scenery");
        }
        assert_eq!(Map::generate(3, (4, 4)), Map::generate(3, (4, 4)));
        assert_ne!(Map::generate(3, (4, 4)), Map::generate(4, (4, 4)));
    }

    #[test]
    fn a_mirror_is_a_thin_straight_plate() {
        let mut rng = Rng::new(1);
        for _ in 0..20 {
            let m = mirror(&mut rng);
            let (w, h) = m.size();
            // Long one way or across a diagonal, never a blob.
            assert!(w.max(h) >= 20, "{w}x{h}");
            assert!(m.area() <= 6 * w.max(h), "{} cells in {w}x{h}", m.area());
        }
    }
}
