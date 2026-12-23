// SPDX-License-Identifier: GPL-3.0-or-later
//! Bakunawa, the serpent that swallowed the moons: its drawing cut into parts,
//! how it turns round the last moon, and what it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Cut, Piece, cut_from_cells};
use crate::footprint::{Footprint, Side};
use crate::structure::{Rect, Structure};
use crate::tuning::{BAKUNAWA_BLUE, BAKUNAWA_GREEN, BAKUNAWA_RED, BAKUNAWA_THROAT, SHOT_LEVELS, VIOLET};

/// What the serpent is doing, besides turning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// It spits again from tick `spits`.
    Circling { spits: u64 },
    /// About to spit, at tick `at`: its throat shows it.
    Warning { at: u64 },
}

/// How many steps make a whole turn.
pub(crate) const POSES: u32 = 240;

/// Its parts, by name: the six moons in its belly, the last one, which it
/// turns round, its throat.
pub(crate) const MOONS: [&str; 6] =
    ["first moon", "second moon", "third moon", "fourth moon", "fifth moon", "sixth moon"];
pub(crate) const LAST_MOON: &str = "last moon";
pub(crate) const THROAT: &str = "throat";
pub(crate) const HEAD: &str = "head";
/// The last moon once it is whole again: its round back, and its flat face, an
/// exchanger. They are not there at first: broken, as if they had fallen. They
/// are armor, that nothing counts as hurt; a limb or a core that comes later
/// would need to be told apart from one the player broke.
pub(crate) const FULL_MOON: [&str; 2] = ["full moon", "face of the moon"];
/// Half as wide as the full moon, and how thick its face is, in cells: the head
/// passes 31 cells from its middle.
const HALF: usize = 25;
const FACE: usize = 8;

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    // Where each moon is, going round.
    const WHERE: [(char, Rect); 6] = [
        ('r', (24, 0, 55, 34)),
        ('b', (55, 0, 90, 28)),
        ('g', (82, 8, 126, 46)),
        ('r', (86, 40, 126, 76)),
        ('b', (0, 57, 36, 84)),
        ('g', (0, 26, 38, 56)),
    ];
    let mut pieces = vec![
        Piece::new(THROAT, 'v', ALL, Role::Core),
        Piece::new(LAST_MOON, 'm', ALL, Role::Armor),
        // The head stays; the rest of the body falls once its belly is empty.
        Piece::new(HEAD, '#', (50, 82, 106, 109), Role::Armor),
        Piece::new("body", '#', ALL, Role::Plate),
    ];
    pieces.extend(WHERE.into_iter().enumerate().map(|(k, (c, within))| Piece::new(MOONS[k], c, within, Role::Limb)));
    let shape = include_str!("../../../../art/monsters/boss-bakunawa/shape.txt");
    let strength = |letter| match letter {
        'b' => BAKUNAWA_BLUE,
        'g' => BAKUNAWA_GREEN,
        'r' => BAKUNAWA_RED,
        _ => BAKUNAWA_THROAT,
    };
    let later = Some((LAST_MOON, full_moon as _));
    Blueprint { reads: with_moons_that_show, later, ..Blueprint::new(shape, pieces, strength) }
}

/// Its drawing, the moons in its belly showing through its skin: the scales
/// outward of each are of its color, else no wave could reach them.
fn with_moons_that_show(drawn: &[&str]) -> Vec<String> {
    let cells = |letter: char| {
        let row = |(y, r): (usize, &&str)| -> Vec<(f32, f32)> {
            r.char_indices().filter(|c| c.1 == letter).map(|(x, _)| (x as f32 + 0.5, y as f32 + 0.5)).collect()
        };
        drawn.iter().enumerate().flat_map(row).collect::<Vec<_>>()
    };
    let last = cells('m');
    let count = last.len() as f32;
    let (cx, cy) = (last.iter().map(|c| c.0).sum::<f32>() / count, last.iter().map(|c| c.1).sum::<f32>() / count);
    let from_moon = |x: usize, y: usize| (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
    let at = |x: f32, y: f32| {
        let inside = x >= 0.0 && y >= 0.0 && (y as usize) < drawn.len() && (x as usize) < drawn[0].len();
        if inside { drawn[y as usize].as_bytes()[x as usize] as char } else { '.' }
    };
    let shown = |x: usize, y: usize| {
        let here = drawn[y].as_bytes()[x] as char;
        if here != '#' && here != 'o' {
            return here;
        }
        // The first thing inward of it that is not scales.
        let (dx, dy) = from_moon(x, y);
        let far = dx.hypot(dy);
        let inward = (1..14).map(|k| 1.0 - k as f32 / far).map(|part| at(cx + dx * part, cy + dy * part));
        inward.into_iter().find(|c| !matches!(c, '#' | 'o')).filter(|c| matches!(c, 'b' | 'g' | 'r')).unwrap_or(here)
    };
    (0..drawn.len()).map(|y| (0..drawn[0].len()).map(|x| shown(x, y)).collect()).collect()
}

/// The full moon round this point, its face that way.
fn full_moon((cx, cy): (usize, usize), face: Side) -> Vec<Cut> {
    // Drawn face down, then turned.
    let turned = |(x, y): (i64, i64)| match face {
        Side::Bottom => (x, y),
        Side::Top => (-x - 1, -y - 1),
        Side::Right => (y, -x - 1),
        Side::Left => (-y - 1, x),
    };
    let place = |cell: (i64, i64)| {
        let (x, y) = turned(cell);
        ((cx as i64 + x).max(0) as usize, (cy as i64 + y).max(0) as usize)
    };
    let half = HALF as i64;
    // Its middle on the point: as much above as below.
    let flat = (half + FACE as i64) / 2 - FACE as i64;
    let round = (-half..half).flat_map(|x| (0..half).map(move |y| (x, y)));
    let round = round.filter(|&(x, y)| (x as f32 + 0.5).hypot(y as f32 + 0.5) < half as f32);
    let (shape, at) = Footprint::from_cells(round.map(|(x, y)| place((x, flat - 1 - y)))).expect("half a moon");
    let slab = (-half..half).flat_map(|x| (0..FACE as i64).map(move |y| place((x, flat + y))));
    let (slab, corner) = Footprint::from_cells(slab).expect("its face");
    let (w, h) = slab.size();
    let rect = (corner.0, corner.1, corner.0 + w, corner.1 + h);
    let exchanger = Structure::exchanger(rect, SHOT_LEVELS[2], VIOLET, face);
    let hidden = |name, structure: Structure| {
        let mut structure = structure.of_a_boss(None);
        structure.fall();
        Cut { role: Role::Armor, name, hangs_on: None, structure }
    };
    vec![hidden(FULL_MOON[0], Structure::mirror_shaped(at, shape)), hidden(FULL_MOON[1], exchanger)]
}

/// These parts of the serpent once it has turned by so many steps from how they
/// are, round this point: in the same order.
pub(crate) fn turned_by(parts: &[Structure], (cx, cy): (f32, f32), pose: u32) -> Vec<Structure> {
    let (sin, cos) = (pose as f32 * std::f32::consts::TAU / POSES as f32).sin_cos();
    // What is at each cell of how it was, 0 for nothing; dark details apart.
    let bounds = parts.iter().map(Structure::bounds);
    let (x0, y0, x1, y1) =
        bounds.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("parts");
    let (w, h) = (x1 - x0, y1 - y0);
    let mut there = vec![0u8; w * h];
    let mut dark = vec![false; w * h];
    for (k, part) in parts.iter().enumerate() {
        for (x, y) in part.cells() {
            there[(y - y0) * w + x - x0] = k as u8 + 1;
        }
        if let Some((marks, (mx, my))) = part.marks() {
            let (left, top) = (part.position().0 + mx - x0, part.position().1 + my - y0);
            marks.cells().for_each(|(x, y)| dark[(top + y) * w + left + x] = true);
        }
    }
    // Each cell it may be on comes from one of them, turned back.
    let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
    let far = corners.map(|(x, y)| (x as f32 - cx).hypot(y as f32 - cy)).into_iter().fold(0.0, f32::max).ceil();
    let (left, top) = ((cx - far).max(0.0) as usize, (cy - far).max(0.0) as usize);
    let (right, bottom) = ((cx + far) as usize + 1, (cy + far) as usize + 1);
    let mut cells = vec![(Vec::new(), Vec::new()); parts.len()];
    for y in top..bottom {
        for x in left..right {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let (sx, sy) = (cx + dx * cos + dy * sin - x0 as f32, cy - dx * sin + dy * cos - y0 as f32);
            if sx < 0.0 || sy < 0.0 || sx as usize >= w || sy as usize >= h {
                continue;
            }
            let from = sy as usize * w + sx as usize;
            if there[from] > 0 {
                let (all, marks) = &mut cells[there[from] as usize - 1];
                all.push((x, y));
                if dark[from] {
                    marks.push((x, y));
                }
            }
        }
    }
    parts.iter().zip(cells).map(|(part, (all, marks))| cut_from_cells(part, all, marks)).collect()
}
