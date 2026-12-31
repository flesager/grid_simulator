// SPDX-License-Identifier: GPL-3.0-or-later
//! The rock, point by point: how deep a point is in it, and what lies there. All that
//! does not depend on the point is worked out once, as a level is loaded.

use super::Theme;
use super::fittings::{Area, Standing};
use crate::colors::Palette;
use sim::rng::Rng;

/// Far from the ground there is nothing to see: this dark, a little lighter than it.
const DEEP: [f32; 3] = [21.0, 22.0, 31.0];
/// Between two stones, and under the edge.
const GAP: [f32; 3] = [10.0, 10.0, 16.0];
/// How wide the line along the edge is, in cells, and the dark one behind it.
const EDGE: f32 = 1.15;
const UNDER: f32 = 1.75;
/// Wider with the color-blind palette.
const EDGE_WIDE: f32 = 1.7;
/// Depths are kept in quarters of a cell, up to 63 cells.
const QUARTERS: f32 = 4.0;
/// Side of the squares things are sorted in to be found, in cells.
const SQUARE: usize = 16;

/// Something laid in the rock.
#[derive(Clone, Copy, Debug)]
enum Thing {
    /// A line from one point to another, half as wide as that.
    Line {
        from: (f32, f32),
        to: (f32, f32),
        half: f32,
    },
    Disc {
        at: (f32, f32),
        radius: f32,
    },
    /// Between two circles.
    Ring {
        at: (f32, f32),
        radius: f32,
        half: f32,
    },
}

impl Thing {
    fn is_on(&self, (x, y): (f32, f32)) -> bool {
        match *self {
            Thing::Line { from, to, half } => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let long = (dx * dx + dy * dy).max(1e-6);
                let along = (((x - from.0) * dx + (y - from.1) * dy) / long).clamp(0.0, 1.0);
                let (px, py) = (from.0 + along * dx - x, from.1 + along * dy - y);
                px * px + py * py < half * half
            }
            Thing::Disc { at, radius } => (x - at.0).powi(2) + (y - at.1).powi(2) < radius * radius,
            Thing::Ring { at, radius, half } => ((x - at.0).hypot(y - at.1) - radius).abs() < half,
        }
    }

    /// The box around it: left, top, right, bottom.
    fn bounds(&self) -> (f32, f32, f32, f32) {
        match *self {
            Thing::Line { from, to, half } => {
                (from.0.min(to.0) - half, from.1.min(to.1) - half, from.0.max(to.0) + half, from.1.max(to.1) + half)
            }
            Thing::Disc { at, radius } => (at.0 - radius, at.1 - radius, at.0 + radius, at.1 + radius),
            Thing::Ring { at, radius, half } => {
                let r = radius + half;
                (at.0 - r, at.1 - r, at.0 + r, at.1 + r)
            }
        }
    }
}

/// A stone: where it is, how deep, how light.
#[derive(Clone, Copy, Debug)]
struct Stone {
    at: (f32, f32),
    depth: f32,
    light: f32,
}

/// A plate of the works: its box, how far behind the first ones, how light, its louvers.
#[derive(Clone, Copy, Debug)]
struct Plate {
    from: (f32, f32),
    size: (f32, f32),
    row: u8,
    light: f32,
    louvers: bool,
}

/// The rock of a level.
pub struct Rock {
    pub(super) width: usize,
    pub(super) height: usize,
    /// How deep each cell is, 0 for the ground.
    depth: Vec<u8>,
    pub(super) theme: Theme,
    edge: ([f32; 3], f32),
    stones: Vec<Vec<Stone>>,
    plates: Vec<Option<Plate>>,
    /// Where the first plate starts, and how many there are across.
    first_plate: (f32, f32),
    plates_across: usize,
    things: Vec<Vec<(Thing, [f32; 3])>>,
    /// What stands in it, first ones behind, and which of them are in each square.
    pub(super) standing: Vec<Standing>,
    pub(super) standing_in: Vec<Vec<usize>>,
}

/// Side of the smallest plate, in cells: a step of the walls.
const PLATE: f32 = 12.0;
const PLATE_CELLS: usize = 12;

impl Rock {
    /// The rock of a map this large, where `is_rock` says so.
    pub fn new(
        (width, height): (usize, usize),
        is_rock: impl Fn(usize, usize) -> bool,
        theme: Theme,
        palette: Palette,
    ) -> Self {
        let squares = width.div_ceil(SQUARE) * height.div_ceil(SQUARE);
        let mut rock = Self {
            width,
            height,
            depth: depths((width, height), is_rock),
            theme,
            edge: (theme.edge(palette), if palette == Palette::ColorBlind { EDGE_WIDE } else { EDGE }),
            stones: Vec::new(),
            plates: Vec::new(),
            first_plate: (0.0, 0.0),
            plates_across: 0,
            things: vec![Vec::new(); squares],
            standing: Vec::new(),
            standing_in: vec![Vec::new(); squares],
        };
        let mut rng = Rng::new(0x0dec0);
        match theme {
            Theme::Tale => {
                rock.lay_stones(&mut rng);
                rock.grow_roots(&mut rng);
            }
            Theme::Works => {
                rock.hang_wheels(&mut rng);
                rock.rivet_plates(&mut rng);
            }
            Theme::Sea => rock.catch_shells(&mut rng),
            Theme::North => {
                rock.lay_stones(&mut rng);
                rock.plant_firs(&mut rng);
            }
            Theme::City | Theme::Storm | Theme::Fair | Theme::Wood | Theme::Garden | Theme::Silence => {}
        }
        rock
    }

    /// The color of a point of the map, in cells: none on the ground.
    pub fn color(&self, x: f32, y: f32) -> Option<[u8; 4]> {
        let depth = self.at(x, y);
        if depth == 0.0 {
            return None;
        }
        let to_ground = if depth < 4.0 { self.to_the_ground(x, y) } else { self.smooth(x, y) };
        let color = if to_ground < self.edge.1 {
            self.edge.0
        } else if to_ground < self.edge.1 + UNDER - EDGE {
            GAP
        } else {
            let behind = match self.theme {
                Theme::Tale => self.stone(x, y, depth),
                Theme::Works => self.plate(x, y),
                Theme::Sea => self.layer(x, y, to_ground),
                Theme::North => self.slab(x, y, depth),
                Theme::City => self.brick(x, y, depth),
                Theme::Storm => self.slate(x, y, depth),
                Theme::Fair => self.canvas(x, y, depth),
                Theme::Wood => self.root(x, y, depth),
                Theme::Garden => self.garden_wall(x, y, depth),
                Theme::Silence => self.strokes(x, y, depth),
            };
            let square = self.square(x, y);
            let laid = self.things[square].iter().rev().find(|(thing, _)| thing.is_on((x, y)));
            let rock = match (laid, behind) {
                // Wheels are far behind the plates, all else is on the rock.
                (Some(_), Some(behind)) if self.theme == Theme::Works => behind,
                (Some(&(_, color)), _) => color,
                (None, Some(behind)) => behind,
                (None, None) => shade(DEEP, 1.0 + 0.45 * (1.0 - depth / 30.0).max(0.0)),
            };
            self.standing_in[square].iter().fold(rock, |under, &k| self.standing[k].over(under, (x, y)))
        };
        let [r, g, b] = color.map(|c| c.clamp(0.0, 255.0) as u8);
        Some([r, g, b, 255])
    }

    /// A square of the map as an image: so many cells a side from that corner, so many
    /// pixels a cell; clear on the ground.
    pub fn image(&self, (left, top): (usize, usize), side: usize, scale: usize) -> Vec<u8> {
        let at = |from: usize, pixel: usize| from as f32 + (pixel as f32 + 0.5) / scale as f32;
        let pixels = (0..side * scale).flat_map(|j| (0..side * scale).map(move |i| (i, j)));
        pixels.flat_map(|(i, j)| self.color(at(left, i), at(top, j)).unwrap_or([0; 4])).collect()
    }

    pub(super) fn at(&self, x: f32, y: f32) -> f32 {
        let cell = |v: f32, end: usize| (v.max(0.0) as usize).min(end - 1);
        self.depth[cell(y, self.height) * self.width + cell(x, self.width)] as f32 / QUARTERS
    }

    /// The same, going smoothly from the middle of a cell to the next.
    fn smooth(&self, x: f32, y: f32) -> f32 {
        let (x, y) = ((x - 0.5).max(0.0), (y - 0.5).max(0.0));
        let (dx, dy) = (x.fract(), y.fract());
        let row = |y: f32| self.at(x, y) * (1.0 - dx) + self.at(x + 1.0, y) * dx;
        row(y) * (1.0 - dy) + row(y + 1.0) * dy
    }

    /// From a point near the edge to the ground, to a hair.
    fn to_the_ground(&self, x: f32, y: f32) -> f32 {
        const NEAR: i64 = 5;
        let (cx, cy) = (x as i64, y as i64);
        let mut least = f32::MAX;
        for j in (cy - NEAR).max(0)..=(cy + NEAR).min(self.height as i64 - 1) {
            for i in (cx - NEAR).max(0)..=(cx + NEAR).min(self.width as i64 - 1) {
                if self.depth[j as usize * self.width + i as usize] == 0 {
                    let off = |v: f32, cell: i64| (cell as f32 - v).max(v - cell as f32 - 1.0).max(0.0);
                    least = least.min(off(x, i).powi(2) + off(y, j).powi(2));
                }
            }
        }
        least.sqrt()
    }

    fn square(&self, x: f32, y: f32) -> usize {
        let cell = |v: f32, end: usize| (v.max(0.0) as usize).min(end - 1) / SQUARE;
        cell(y, self.height) * self.width.div_ceil(SQUARE) + cell(x, self.width)
    }

    fn lay(&mut self, thing: Thing, color: [f32; 3]) {
        for square in self.squares_of(thing.bounds()) {
            self.things[square].push((thing, color));
        }
    }

    /// The squares a box touches.
    pub(super) fn squares_of(&self, (x0, y0, x1, y1): Area) -> impl Iterator<Item = usize> + use<> {
        let across = self.width.div_ceil(SQUARE);
        let from = |v: f32| (v.max(0.0) as usize) / SQUARE;
        let columns = from(x0)..=from(x1).min(across - 1);
        let rows = from(y0)..=from(y1).min(self.height.div_ceil(SQUARE) - 1);
        rows.flat_map(move |j| columns.clone().map(move |i| j * across + i))
    }

    /// The cells of the rock no deeper than that, a few apart, in no order.
    pub(super) fn places(&self, every: usize, depths: std::ops::Range<f32>, rng: &mut Rng) -> Vec<(f32, f32)> {
        let mut places: Vec<(f32, f32)> = (0..self.height)
            .step_by(every)
            .flat_map(|y| (0..self.width).step_by(every).map(move |x| (x as f32 + 0.5, y as f32 + 0.5)))
            .filter(|&(x, y)| depths.contains(&self.at(x, y)))
            .collect();
        for k in (1..places.len()).rev() {
            places.swap(k, rng.below(k + 1));
        }
        places
    }

    /// A first course along the wall, larger and darker stones behind.
    fn lay_stones(&mut self, rng: &mut Rng) {
        let across = self.width.div_ceil(SQUARE);
        self.stones = vec![Vec::new(); across * self.height.div_ceil(SQUARE)];
        let places = self.places(2, 3.0..34.0, rng);
        for (depths, apart) in [(3.0..5.5, 8.4f32), (9.0..15.0, 10.5), (15.0..34.0, 14.0)] {
            for &(x, y) in &places {
                let depth = self.at(x, y);
                if !depths.contains(&depth) {
                    continue;
                }
                let taken = self.stones_near(x, y).any(|s| (s.at.0 - x).hypot(s.at.1 - y) < apart);
                if !taken {
                    let light = 0.88 + 0.22 * rng.unit();
                    let square = self.square(x, y);
                    self.stones[square].push(Stone { at: (x, y), depth, light });
                }
            }
        }
    }

    fn stones_near(&self, x: f32, y: f32) -> impl Iterator<Item = &Stone> + '_ {
        let (across, down) = (self.width.div_ceil(SQUARE) as i64, self.height.div_ceil(SQUARE) as i64);
        let (i, j) = (x as i64 / SQUARE as i64, y as i64 / SQUARE as i64);
        let squares = (j - 1..=j + 1).flat_map(move |j| (i - 1..=i + 1).map(move |i| (i, j)));
        let on_map = squares.filter(move |&(i, j)| i >= 0 && j >= 0 && i < across && j < down);
        on_map.flat_map(move |(i, j)| &self.stones[(j * across + i) as usize])
    }

    /// The stone nearest to a point, but in the gap between it and the next.
    fn stone(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        let far = |s: &Stone| (s.at.0 - x).hypot(s.at.1 - y);
        let (mut first, mut second, mut third) = ((f32::MAX, None), (f32::MAX, None), f32::MAX);
        for s in self.stones_near(x, y) {
            let d = far(s);
            if d < first.0 {
                (third, second, first) = (second.0, first, (d, Some(s)));
            } else if d < second.0 {
                (third, second) = (second.0, (d, Some(s)));
            } else {
                third = third.min(d);
            }
        }
        let (near, next) = (first.1?, second.1);
        // Stones no wider than that: beyond, the dark.
        if first.0 > 12.0 || depth > 36.0 {
            return None;
        }
        // To the side they share; a third one near rounds the corner.
        let apart = next.map_or(20.0, |n| (n.at.0 - near.at.0).hypot(n.at.1 - near.at.1)).max(1.0);
        let side = (second.0 * second.0 - first.0 * first.0) / (2.0 * apart) - 1.4 / (1.0 + (third - first.0).max(0.0));
        let gap = if near.depth < 8.0 { 0.35 } else { 0.6 };
        let deep = ((near.depth - 3.0) / 24.0).clamp(0.0, 1.0).powf(0.55);
        let face = shade(mix(self.theme.face(), DEEP, deep), near.light);
        if side < gap {
            return Some(shade(DEEP, if near.depth < 8.0 { 0.72 } else { 0.85 }));
        }
        // Lighter up and to the left, a little inside its side.
        let up = (near.at.0 - x) + 1.2 * (near.at.1 - y) > 0.45 * first.0;
        let lit = near.depth < 15.0 && up && (gap + 0.7..gap + 1.4).contains(&side);
        Some(if lit { shade(face, 1.22) } else { face })
    }

    /// The brick a point is of, in courses, each half a brick off the last; sand in the joints near
    /// the ground, and some of glass, that still shine a little.
    fn brick(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const HIGH: f32 = 7.0;
        const LONG: f32 = 15.0;
        const JOINT: f32 = 0.45;
        if depth > 34.0 {
            return None;
        }
        let row = (y / HIGH).floor();
        let along = x / LONG + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let column = along.floor();
        let (u, v) = ((along - column) * LONG, y - row * HIGH);
        let toss = |k: u32| {
            let seed = (column as i64 as u32).wrapping_mul(0x9E37_79B1) ^ (row as i64 as u32).wrapping_mul(0x85EB_CA77);
            let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
        };
        let deep = ((depth - 3.0) / 26.0).clamp(0.0, 1.0).powf(0.6);
        let side = u.min(LONG - u).min(v).min(HIGH - v);
        if side < JOINT {
            const SAND: [f32; 3] = [104.0, 92.0, 76.0];
            return Some(mix(SAND, shade(DEEP, 0.8), (0.35 + deep).min(1.0)));
        }
        let is_glass = toss(1) < 0.07 && depth < 22.0;
        let face = if is_glass { [64.0, 96.0, 104.0] } else { self.theme.face() };
        let face = shade(mix(face, DEEP, deep), 0.84 + 0.3 * toss(2));
        // Lit from above; glass has a glint across it.
        let lit = (v < JOINT + 0.8 && depth < 16.0) || (is_glass && (u - v - 3.0).abs() < 0.8);
        Some(if lit { shade(face, 1.22) } else { face })
    }

    /// The leaf of slate a point is of: they lean one way, each broken here and there, wet where they
    /// are near the ground; and thin veins, crooked, of what lightning melted once.
    fn slate(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const LEAF: f32 = 4.6;
        const LONG: f32 = 26.0;
        const JOINT: f32 = 0.4;
        const VEIN: [f32; 3] = [128.0, 142.0, 156.0];
        if depth > 34.0 {
            return None;
        }
        // Across the leaves, and along them.
        let (across, along) = (0.42 * x + 0.91 * y, 0.91 * x - 0.42 * y);
        let across = across + 0.7 * (0.11 * along).sin();
        let leaf = (across / LEAF).floor();
        let toss = |a: f32, k: u32| {
            let seed = (a as i64 as u32).wrapping_mul(0x9E37_79B1) ^ (leaf as i64 as u32).wrapping_mul(0x85EB_CA77);
            let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
        };
        let on = along / LONG + 7.0 * toss(0.0, 1);
        let piece = on.floor();
        let (v, u) = (across - leaf * LEAF, (on - piece) * LONG);
        let deep = ((depth - 3.0) / 26.0).clamp(0.0, 1.0).powf(0.6);
        if v < JOINT || u < JOINT {
            return Some(shade(DEEP, 0.75));
        }
        let vein = 26.0 * (0.5 + 0.5 * (0.045 * along).sin()) + 3.0 * ((along / 3.0).fract() - 0.5).abs();
        if (across.rem_euclid(58.0) - vein).abs() < 0.42 && depth < 24.0 {
            return Some(mix(VEIN, DEEP, 0.8 * deep));
        }
        let face = shade(mix(self.theme.face(), DEEP, deep), 0.8 + 0.34 * toss(piece, 2));
        // Water runs down the edge of some.
        let lit = v < JOINT + 0.9 && depth < 15.0 && toss(piece, 3) < 0.7;
        Some(if lit { shade(face, 1.3) } else { face })
    }

    /// Nothing: black and smooth, with a thin stroke that lies in it here and there, along the ground.
    fn strokes(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const APART: f32 = 8.0;
        if depth > 30.0 {
            return None;
        }
        let row = (depth / APART).floor();
        // Broken by lot, the same ones always.
        let along = ((x + y) / 26.0 + 0.37 * row).floor();
        let seed = (along as i64 as u32).wrapping_mul(0x9E37_79B1) ^ (row as i64 as u32).wrapping_mul(0x85EB_CA77);
        let lies = (seed ^ (seed >> 13)).wrapping_mul(0x27D4_EB2F) >> 24 > 90;
        let is_stroke = lies && (depth - (row + 0.5) * APART).abs() < 0.5;
        Some(if is_stroke {
            shade(self.theme.edge(Palette::Classic), 0.42 - 0.01 * depth)
        } else {
            shade(self.theme.face(), 0.5)
        })
    }

    /// The old wall of a garden: a coping of pale stone along the ground, then small bricks, that lie flat
    /// whichever way the wall goes.
    fn garden_wall(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const HIGH: f32 = 4.0;
        const LONG: f32 = 9.0;
        const JOINT: f32 = 0.35;
        const COPING: f32 = 4.4;
        const STONE: [f32; 3] = [118.0, 106.0, 93.0];
        if depth > 36.0 {
            return None;
        }
        let deep = ((depth - 5.0) / 28.0).clamp(0.0, 1.0).powf(0.6);
        if depth < COPING {
            // A joint now and then, across it whichever way it goes.
            let along = (x + y) / 17.0;
            return Some(if (along - along.floor()) * 17.0 < 0.6 { shade(STONE, 0.55) } else { STONE });
        }
        if depth < COPING + 0.9 {
            return Some(shade(DEEP, 0.7));
        }
        let row = (y / HIGH).floor();
        let along = x / LONG + if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
        let column = along.floor();
        let (u, v) = ((along - column) * LONG, y - row * HIGH);
        let toss = {
            let seed = (column as i64 as u32).wrapping_mul(0x9E37_79B1) ^ (row as i64 as u32).wrapping_mul(0x85EB_CA77);
            let h = (seed ^ 0x51ED_270B).wrapping_mul(0x27D4_EB2F);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
        };
        if u < JOINT || v < JOINT {
            return Some(shade(DEEP, 0.75));
        }
        Some(shade(mix(self.theme.face(), DEEP, deep), 0.78 + 0.34 * toss))
    }

    /// The root a point is of: they lie one over the other along the ground, wavy, each with the grain of
    /// its bark, and a knot here and there.
    fn root(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const WIDE: f32 = 11.0;
        const JOINT: f32 = 0.5;
        if depth > 36.0 {
            return None;
        }
        let across = y + 3.4 * (0.031 * x).sin() + 1.7 * (0.083 * x + 1.3).sin();
        let root = (across / WIDE).floor();
        let toss = |a: f32, k: u32| {
            let seed = (a as i64 as u32).wrapping_mul(0x9E37_79B1) ^ (root as i64 as u32).wrapping_mul(0x85EB_CA77);
            let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
        };
        let v = across - root * WIDE;
        let deep = ((depth - 3.0) / 28.0).clamp(0.0, 1.0).powf(0.6);
        if v < JOINT {
            return Some(shade(DEEP, 0.75));
        }
        // A knot in some of them, its grain round it.
        let place = (x / 70.0).floor();
        let knot = (70.0 * (place + 0.2 + 0.6 * toss(place, 1)), WIDE / 2.0);
        let far = (0.6 * (x - knot.0)).hypot(v - knot.1);
        let is_knot = toss(place, 2) < 0.3 && far < 4.4;
        let grain = if is_knot { far * 1.1 } else { v / 2.4 + 0.25 * (0.05 * x + 5.0 * toss(0.0, 3)).sin() };
        // Round as a root is: lit from above, dark below.
        let round = 1.18 - 0.5 * (v / WIDE).powi(2) + 0.12 * toss(0.0, 4);
        let line = if grain.fract() < 0.2 { 0.74 } else { 1.0 };
        Some(shade(mix(self.theme.face(), DEEP, deep), round * line))
    }

    /// The canvas of a tent: stripes that hang, two by two, in soft folds; it is stretched to a hem
    /// with eyelets, along the ground, and tent follows tent, each a little farther.
    fn canvas(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const STRIPE: f32 = 8.0;
        const TENT: f32 = 12.0 * STRIPE;
        const HEM: f32 = 5.6;
        if depth > 34.0 {
            return None;
        }
        let deep = ((depth - 3.0) / 28.0).clamp(0.0, 1.0).powf(0.6);
        if depth < HEM {
            // An eyelet here and there.
            let far = ((x + y).rem_euclid(14.0) - 7.0).abs();
            return Some(shade(self.theme.face(), if far < 0.8 && depth > 3.4 && depth < 4.8 { 0.4 } else { 1.12 }));
        }
        if depth < HEM + 0.6 {
            return Some(shade(DEEP, 0.8));
        }
        // They spread from the top of each tent down.
        let tent = (y / 90.0).floor();
        let down = y / 90.0 - tent;
        let across = x + 0.5 * TENT * (tent.rem_euclid(2.0));
        let middle = (across / TENT).floor() * TENT + TENT / 2.0;
        let spread = (across - middle) / (0.62 + 0.38 * down);
        let stripe = (spread / STRIPE).floor();
        let u = spread - stripe * STRIPE;
        if u < 0.35 {
            return Some(shade(DEEP, 0.8));
        }
        let face = if stripe.rem_euclid(2.0) < 1.0 { self.theme.face() } else { shade(self.theme.face(), 0.62) };
        let fold = 1.0 + 0.10 * (0.39 * spread + 0.6 * (0.08 * y).sin()).sin();
        Some(shade(mix(face, DEEP, deep), fold))
    }

    /// The slab of ice a point is of: they fit each other, a crack between two, some lighter than
    /// others, and snow on those along the wall.
    fn slab(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        // Longer than wide, as ice breaks.
        let far = |s: &Stone| (0.72 * (s.at.0 - x) + 0.3 * (s.at.1 - y)).abs() + (0.9 * (s.at.1 - y)).abs();
        let (mut first, mut second) = ((f32::MAX, None), f32::MAX);
        for s in self.stones_near(x, y) {
            let d = far(s);
            if d < first.0 {
                (second, first) = (first.0, (d, Some(s)));
            } else {
                second = second.min(d);
            }
        }
        let near = first.1?;
        if first.0 > 15.0 || depth > 36.0 {
            return None;
        }
        let deep = ((near.depth - 3.0) / 26.0).clamp(0.0, 1.0).powf(0.6);
        let face = shade(mix(self.theme.face(), DEEP, deep), 2.4 * near.light - 1.35);
        let side = second - first.0;
        Some(match side {
            s if s < 0.55 => shade(DEEP, 0.95),
            // Its upper edge catches the light.
            s if s < 1.5 && near.at.1 > y => shade(face, 1.2),
            _ => face,
        })
    }

    /// Firs far behind the wall, one here, three there, under the snow.
    fn plant_firs(&mut self, rng: &mut Rng) {
        let mut planted: Vec<(f32, f32)> = Vec::new();
        for (x, y) in self.places(3, 16.0..34.0, rng) {
            let is_near = |p: &(f32, f32)| (p.0 - x).abs() < 14.0 && (p.1 - y).abs() < 26.0;
            if rng.unit() > 0.3 || planted.iter().any(is_near) {
                continue;
            }
            planted.push((x, y));
            let tall = 0.8 + 0.5 * rng.unit();
            let far = 1.0 - 0.4 * ((self.at(x, y) - 16.0) / 18.0);
            let (needles, snow) = ([30.0, 46.0, 56.0].map(|c| c * far), [104.0, 120.0, 138.0].map(|c| c * far));
            self.lay(Thing::Line { from: (x, y), to: (x, y - 4.0 * tall), half: 0.8 }, shade(GAP, 1.2));
            // Skirts, the lowest the widest, snow on the brim of each.
            for k in 0..4 {
                let (foot, wide) = (y - (2.5 + 4.2 * k as f32) * tall, (6.4 - 1.35 * k as f32) * tall);
                for step in 0..7 {
                    let up = step as f32 / 7.0;
                    let half = wide * (1.0 - up);
                    let at = foot - 6.0 * up * tall;
                    self.lay(Thing::Line { from: (x - half, at), to: (x + half, at), half: 0.62 * tall }, needles);
                }
                for side in [-1.0, 1.0] {
                    let from = (x + side * 0.92 * wide, foot - 0.5 * tall);
                    let to = (x + side * 0.42 * wide, foot - 3.4 * tall);
                    self.lay(Thing::Line { from, to, half: 0.55 }, snow);
                }
            }
        }
    }

    fn grow_roots(&mut self, rng: &mut Rng) {
        let mut grown: Vec<(f32, f32)> = Vec::new();
        for (x, y) in self.places(3, 0.5..1.6, rng) {
            if rng.unit() > 0.2 || grown.iter().any(|g| (g.0 - x).hypot(g.1 - y) < 46.0) {
                continue;
            }
            grown.push((x, y));
            // Into the rock: where it is deeper.
            let ways = (0..8).map(|k| k as f32 * std::f32::consts::FRAC_PI_4);
            let deeper = |a: &f32| self.at(x + 6.0 * a.cos(), y + 6.0 * a.sin());
            let mut way = ways.max_by(|a, b| deeper(a).total_cmp(&deeper(b))).expect("eight ways");
            let mut points = vec![(x, y)];
            for _ in 0..12 {
                way += 0.7 * (rng.unit() - 0.5);
                let &(px, py) = points.last().expect("its start");
                points.push((px + 2.2 * way.cos(), py + 2.2 * way.sin()));
            }
            for (half, color) in [(1.3, GAP), (0.75, [66.0, 62.0, 64.0])] {
                for pair in points.windows(2) {
                    self.lay(Thing::Line { from: pair[0], to: pair[1], half }, color);
                }
            }
        }
    }

    /// Great wheels, still, far in the dark.
    fn hang_wheels(&mut self, rng: &mut Rng) {
        let color = shade(DEEP, 1.42);
        let mut hung: Vec<(f32, f32)> = Vec::new();
        for at in self.places(6, 30.0..64.0, rng) {
            if hung.iter().any(|h| (h.0 - at.0).hypot(h.1 - at.1) < 74.0) {
                continue;
            }
            hung.push(at);
            let radius = 15.0 + 8.0 * rng.unit();
            let on = |far: f32, angle: f32| (at.0 + far * angle.cos(), at.1 + far * angle.sin());
            let teeth = (radius * 1.1) as usize;
            let step = std::f32::consts::TAU / teeth as f32;
            for (r, half) in [(radius, 0.6), (radius * 0.72, 0.5), (radius * 0.2, 0.6)] {
                self.lay(Thing::Ring { at, radius: r, half }, color);
            }
            for k in 0..teeth {
                let angle = k as f32 * step;
                let (from, to) = (on(radius, angle), on(radius + 2.4, angle));
                self.lay(Thing::Line { from, to, half: 1.0 }, color);
            }
            for k in 0..5 {
                let angle = 0.16 + k as f32 * std::f32::consts::TAU / 5.0;
                let (from, to) = (on(radius * 0.2, angle), on(radius * 0.72, angle));
                self.lay(Thing::Line { from, to, half: 0.8 }, color);
            }
        }
    }

    /// Plates along the steps of the walls, some of them two or three together.
    fn rivet_plates(&mut self, rng: &mut Rng) {
        // The walls' own steps: where most of their edges fall.
        let edge_at = |x: usize, y: usize| (self.depth[y * self.width + x] == 0) as usize;
        let mut votes = [[0usize; PLATE_CELLS]; 2];
        for y in (1..self.height).step_by(3) {
            for x in 1..self.width {
                votes[0][x % PLATE_CELLS] += (edge_at(x, y) != edge_at(x - 1, y)) as usize;
            }
        }
        for x in (1..self.width).step_by(3) {
            for y in 1..self.height {
                votes[1][y % PLATE_CELLS] += (edge_at(x, y) != edge_at(x, y - 1)) as usize;
            }
        }
        let [ox, oy] = votes.map(|v| (0..PLATE_CELLS).max_by_key(|&k| v[k]).expect("twelve") as f32 - PLATE);
        self.first_plate = (ox, oy);
        let (across, down) = (self.width / PLATE_CELLS + 2, self.height / PLATE_CELLS + 2);
        self.plates_across = across;
        // How far behind the wall each square is: 0 to 2, 3 for none.
        let row = |i: usize, j: usize| {
            let at = |a: f32, b: f32| {
                let (x, y) = (ox + i as f32 * PLATE + a, oy + j as f32 * PLATE + b);
                let on_map = x >= 0.0 && y >= 0.0 && x < self.width as f32 && y < self.height as f32;
                on_map.then(|| self.at(x, y))
            };
            let points = || [1.0, 6.0, 11.0].into_iter().flat_map(|a| [1.0, 6.0, 11.0].map(|b| (a, b)));
            let solid = points().any(|(a, b)| at(a, b).is_some_and(|d| d > 0.0));
            let near = points().filter_map(|(a, b)| at(a, b)).fold(f32::MAX, f32::min);
            match near {
                _ if !solid => 3,
                n if n < 3.0 => 0,
                n if n < 14.0 => 1,
                n if n < 26.0 => 2,
                _ => 3u8,
            }
        };
        let rows: Vec<u8> = (0..down).flat_map(|j| (0..across).map(move |i| (i, j))).map(|(i, j)| row(i, j)).collect();
        self.plates = vec![None; across * down];
        for j in 0..down {
            for i in 0..across {
                let r = rows[j * across + i];
                if r > 2 || self.plates[j * across + i].is_some() {
                    continue;
                }
                let want = [1, 2, 2, 3][rng.below(4)];
                let (dx, dy) = if rng.unit() < 0.5 { (1, 0) } else { (0, 1) };
                let free = |k: usize| {
                    let (a, b) = (i + k * dx, j + k * dy);
                    a < across && b < down && rows[b * across + a] == r && self.plates[b * across + a].is_none()
                };
                let long = (1..want).take_while(|&k| free(k)).count() + 1;
                let size = (PLATE * (1 + (long - 1) * dx) as f32, PLATE * (1 + (long - 1) * dy) as f32);
                let plate = Plate {
                    from: (ox + i as f32 * PLATE, oy + j as f32 * PLATE),
                    size,
                    row: r,
                    light: 0.93 + 0.13 * rng.unit(),
                    louvers: r == 1 && long > 1 && rng.unit() < 0.3,
                };
                for k in 0..long {
                    self.plates[(j + k * dy) * across + i + k * dx] = Some(plate);
                }
            }
        }
    }

    fn plate(&self, x: f32, y: f32) -> Option<[f32; 3]> {
        let (i, j) = ((x - self.first_plate.0) / PLATE, (y - self.first_plate.1) / PLATE);
        let plate = (*self.plates.get(j as usize * self.plates_across + i as usize)?)?;
        let (px, py, (w, h)) = (x - plate.from.0, y - plate.from.1, plate.size);
        let face = shade(mix(self.theme.face(), DEEP, [0.0, 0.52, 0.8][plate.row as usize]), plate.light);
        let inside = px.min(py).min(w - px).min(h - py);
        if inside < 0.5 {
            return Some(shade(DEEP, 0.8));
        }
        if (1.1..1.7).contains(&inside) {
            let light_side = px.min(py) < (w - px).min(h - py);
            return Some(shade(face, if light_side { 1.2 } else { 0.72 }));
        }
        if plate.row < 2 {
            let rivet = (px.min(w - px) - 3.0, py.min(h - py) - 3.0);
            let far = rivet.0.hypot(rivet.1);
            if far < 0.9 {
                let shines = (px.min(w - px) - 2.75).hypot(py.min(h - py) - 2.75) < 0.45;
                return Some(shade(face, if shines { 1.35 } else { 0.6 }));
            }
        }
        if plate.louvers {
            let (along, over) = if w > h { (px - w / 2.0, py - 3.4) } else { (py - h / 2.0, px - 3.4) };
            if along.abs() < 6.0 && (0.0..5.4).contains(&over) && over % 2.2 < 1.0 {
                return Some(shade(face, 0.5));
            }
        }
        Some(face)
    }

    /// Layers that follow the wall, a dark one and a light one in turn.
    fn layer(&self, x: f32, y: f32, depth: f32) -> Option<[f32; 3]> {
        const LAYERS: [(f32, f32); 11] = [
            (2.3, 0.16),
            (4.7, 0.06),
            (7.5, 0.24),
            (10.5, 0.36),
            (13.5, 0.52),
            (17.0, 0.62),
            (20.5, 0.76),
            (24.5, 0.82),
            (29.0, 0.9),
            (34.0, 0.94),
            (39.0, 0.99),
        ];
        // Never quite straight.
        let wave = 0.55 * (0.21 * x + 0.13 * y).sin() + 0.45 * (0.11 * x - 0.27 * y).sin();
        let depth = depth + wave;
        let k = LAYERS.iter().position(|l| depth < l.0)?;
        let (end, dark) = LAYERS[k];
        // The line between two, broken here and there.
        let broken = (0.23 * x + 0.17 * y + 2.0 * k as f32).sin() + (0.09 * x - 0.31 * y).sin() > 0.55;
        if end - depth < 0.5 && !broken && k > 1 {
            return Some(shade(DEEP, 0.9));
        }
        Some(shade(mix(self.theme.face(), DEEP, dark), if k % 2 == 0 { 0.84 } else { 1.0 }))
    }

    /// Shells and pebbles, caught in it.
    fn catch_shells(&mut self, rng: &mut Rng) {
        let mut caught: Vec<(f32, f32)> = Vec::new();
        for (x, y) in self.places(3, 5.0..26.0, rng) {
            if rng.unit() > 0.25 || caught.iter().rev().take(4000).any(|c| (c.0 - x).hypot(c.1 - y) < 24.0) {
                continue;
            }
            caught.push((x, y));
            let light = shade(mix(self.theme.face(), DEEP, (self.at(x, y) / 30.0).min(0.75)), 1.22);
            let turn = std::f32::consts::TAU * rng.unit();
            let (sin, cos) = turn.sin_cos();
            let on = |a: f32, b: f32| (x + a * cos - b * sin, y + a * sin + b * cos);
            match rng.below(3) {
                // A scallop: ribs that meet.
                0 => {
                    for k in -3..=3 {
                        let angle = k as f32 * 0.29;
                        let to = on(6.0 * angle.sin(), 2.6 - (6.6 - 0.12 * (k * k) as f32) * angle.cos());
                        self.lay(Thing::Line { from: on(0.0, 2.6), to, half: 0.85 }, light);
                    }
                    for k in [-2.5f32, -1.5, -0.5, 0.5, 1.5, 2.5] {
                        let angle = k * 0.29;
                        let point = |far: f32| on(far * angle.sin(), 2.6 - far * angle.cos());
                        self.lay(Thing::Line { from: point(2.4), to: point(6.6), half: 0.2 }, DEEP);
                    }
                    self.lay(Thing::Line { from: on(-1.4, 3.0), to: on(1.4, 3.0), half: 0.7 }, light);
                }
                // An ammonite: a disc, and its spiral in the dark.
                1 => {
                    self.lay(Thing::Disc { at: (x, y), radius: 4.0 }, light);
                    let point = |k: usize| {
                        let (far, angle) = (3.4 - 0.2 * k as f32, 0.7 * k as f32);
                        on(far * angle.cos(), far * angle.sin())
                    };
                    for k in 0..15 {
                        self.lay(Thing::Line { from: point(k), to: point(k + 1), half: 0.35 }, DEEP);
                    }
                }
                _ => {
                    self.lay(Thing::Line { from: on(-1.0, 0.0), to: on(1.0, 0.0), half: 1.7 }, light);
                    self.lay(Thing::Disc { at: on(4.6, 1.4), radius: 1.2 }, light);
                }
            }
        }
    }
}

fn shade(color: [f32; 3], by: f32) -> [f32; 3] {
    color.map(|c| c * by)
}

fn mix(a: [f32; 3], b: [f32; 3], share: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * share)
}

/// How deep each cell is in the rock, in quarters of a cell: twice through the map, from
/// one corner then from the other.
fn depths((width, height): (usize, usize), is_rock: impl Fn(usize, usize) -> bool) -> Vec<u8> {
    let most = u8::MAX as f32 / QUARTERS;
    let mut far: Vec<f32> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| if is_rock(x, y) { most } else { 0.0 })
        .collect();
    let mut pass = |x: usize, y: usize, step: i64| {
        let here = far[y * width + x];
        if here == 0.0 {
            return;
        }
        let around = [
            (-step, 0, 1.0),
            (0, -step, 1.0),
            (-step, -step, std::f32::consts::SQRT_2),
            (step, -step, std::f32::consts::SQRT_2),
        ];
        let least = around.into_iter().fold(here, |least, (dx, dy, more)| {
            let (i, j) = (x as i64 + dx, y as i64 + dy);
            let on_map = i >= 0 && j >= 0 && i < width as i64 && j < height as i64;
            if on_map { least.min(far[j as usize * width + i as usize] + more) } else { least }
        });
        far[y * width + x] = least;
    };
    for y in 0..height {
        (0..width).for_each(|x| pass(x, y, 1));
    }
    for y in (0..height).rev() {
        (0..width).rev().for_each(|x| pass(x, y, -1));
    }
    far.into_iter().map(|d| (d * QUARTERS) as u8).collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A room of 60 by 40 in the middle of the rock.
    pub(crate) fn room(theme: Theme) -> Rock {
        Rock::new((160, 120), |x, y| !((50..110).contains(&x) && (40..80).contains(&y)), theme, Palette::Classic)
    }

    #[test]
    fn the_rock_is_drawn_where_it_is_and_nowhere_else() {
        for theme in Theme::ALL {
            let rock = room(theme);
            for y in 0..240 {
                for x in 0..320 {
                    let (x, y) = (x as f32 / 2.0 + 0.1, y as f32 / 2.0 + 0.1);
                    let ground = (50.0..110.0).contains(&x) && (40.0..80.0).contains(&y);
                    assert_eq!(rock.color(x, y).is_none(), ground, "{theme:?} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn its_edge_is_the_lightest_thing_of_it() {
        for theme in Theme::ALL {
            let rock = room(theme);
            let light = |x: f32, y: f32| rock.color(x, y).map_or(0, |c| c[..3].iter().map(|&v| v as u32).sum::<u32>());
            let edge = light(49.5, 60.5);
            for y in 0..120 {
                for x in 0..46 {
                    assert!(light(x as f32 + 0.5, y as f32 + 0.5) < edge, "{theme:?} at {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn a_square_shows_the_rock_that_is_there() {
        let rock = room(Theme::Tale);
        let image = rock.image((40, 24), 32, 2);
        for (k, pixel) in image.chunks(4).enumerate() {
            let (x, y) = (40.0 + ((k % 64) as f32 + 0.5) / 2.0, 24.0 + ((k / 64) as f32 + 0.5) / 2.0);
            assert_eq!(pixel, rock.color(x, y).unwrap_or([0; 4]), "at {x}, {y}");
        }
    }

    #[test]
    fn its_edge_is_as_light_and_wide_as_the_palette_asks() {
        let at = |palette, x: f32| {
            let rock = Rock::new((60, 40), |x, _| x < 30, Theme::Works, palette);
            rock.color(x, 20.5).map(|c| [c[0], c[1], c[2]].map(f32::from))
        };
        for palette in [Palette::Classic, Palette::ColorBlind] {
            assert_eq!(at(palette, 29.5), Some(Theme::Works.edge(palette)));
        }
        assert_eq!(at(Palette::ColorBlind, 28.5), Some(Theme::Works.edge(Palette::ColorBlind)));
        assert_ne!(at(Palette::Classic, 28.5), Some(Theme::Works.edge(Palette::Classic)));
    }
}
