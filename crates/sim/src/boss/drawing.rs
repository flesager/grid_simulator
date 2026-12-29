// SPDX-License-Identifier: GPL-3.0-or-later
//! How a drawing of `art/monsters` is cut into the parts of a boss, and where
//! its cells go once the boss faces another way.

use std::collections::{BTreeMap, VecDeque};

use super::{BossKind, Role};
use crate::footprint::{Footprint, Side};
use crate::structure::{Rect, Structure};
use crate::tuning::{SHOT_LEVELS, VIOLET, YELLOW};

/// Makes parts round this point, facing this way.
pub(super) type Later = fn((usize, usize), Side) -> Vec<Cut>;

/// What a boss is drawn from.
pub(super) struct Blueprint {
    /// Its shape as text, front downward (see art/monsters/README.md).
    pub(super) shape: &'static str,
    /// What its cells are for: the first piece that fits. Other white cells
    /// (`#`) are armor.
    pub(super) pieces: Vec<Piece>,
    /// A plate that is not drawn, this many cells thick: all around where the
    /// core is open or next to a limb, which may break first.
    pub(super) plate_around: Option<usize>,
    /// How strong its parts are, next to breakable blocks of their size, by
    /// letter.
    pub(super) strength: fn(char) -> f32,
    /// How the rows of its shape are read: as they are, or with holes filled,
    /// or colors spread.
    pub(super) reads: fn(&[&str]) -> Vec<String>,
    /// Parts that only come later in the fight, broken until then: made round
    /// the middle of the part of this name, facing this way.
    pub(super) later: Option<(&'static str, Later)>,
    /// Those of its parts that are drawn but not there at first, by name.
    pub(super) away: &'static [&'static str],
    /// Bodies that only come later too, broken until then: as others are drawn.
    pub(super) spares: Vec<Spare>,
    /// The point each body turns round, in the drawing, front downward; the middle of
    /// each if there are none.
    pub(super) pivots: Vec<(f32, f32)>,
    /// Whether its parts come in the order of its pieces, for one that has another drawing: else
    /// from the left to the right.
    pub(super) in_order: bool,
}

impl Blueprint {
    /// With no plate but those drawn, and its shape read as it is.
    pub(super) fn new(shape: &'static str, pieces: Vec<Piece>, strength: fn(char) -> f32) -> Self {
        Self {
            shape,
            pieces,
            plate_around: None,
            strength,
            reads: as_drawn,
            later: None,
            away: &[],
            spares: Vec::new(),
            pivots: Vec::new(),
            in_order: false,
        }
    }
}

/// A body like another one, that comes later: its number, and the names its parts have
/// instead.
pub(super) struct Spare {
    pub(super) like: usize,
    pub(super) body: usize,
    pub(super) names: [(&'static str, &'static str); 2],
}

/// Some of the cells of a drawing.
pub(super) struct Piece {
    /// What it is of the boss: pieces of one name and one role, that hang on the
    /// same limb, make one part.
    name: &'static str,
    /// Those with this letter...
    letter: char,
    /// ...in this part of the drawing (left, top, right, bottom, exclusive).
    within: Rect,
    role: Role,
    /// One part per group of touching cells instead: two claws.
    apart: bool,
    /// The limb it falls with.
    hangs_on: Option<&'static str>,
    /// The body it moves with (see `Body`).
    body: usize,
}

impl Piece {
    pub(super) const fn new(name: &'static str, letter: char, within: Rect, role: Role) -> Self {
        Self { name, letter, within, role, apart: false, hangs_on: None, body: 0 }
    }

    pub(super) const fn apart(self) -> Self {
        Self { apart: true, ..self }
    }

    /// A part of another body than the first.
    pub(super) const fn of_body(self, body: usize) -> Self {
        Self { body, ..self }
    }

    pub(super) const fn hanging_on(self, limb: &'static str) -> Self {
        Self { hangs_on: Some(limb), ..self }
    }
}

/// White cells of no piece in particular, and a plate that is not drawn.
const ARMOR: Piece = Piece::new("armor", '#', ALL, Role::Armor).apart();
const ADDED_PLATE: Piece = Piece::new("plate", PLATE, ALL, Role::Plate);

/// A part cut out of a drawing.
pub(crate) struct Cut {
    pub(crate) role: Role,
    pub(crate) name: &'static str,
    pub(crate) hangs_on: Option<&'static str>,
    /// Whether it stands apart from the boss.
    pub(crate) beside: bool,
    /// The body it moves with.
    pub(crate) body: usize,
    pub(crate) structure: Structure,
}

impl Cut {
    /// The same, standing apart from the boss: not in its box.
    pub(super) fn beside(self) -> Self {
        Self { beside: true, ..self }
    }
}

/// All of a drawing.
pub(super) const ALL: Rect = (0, 0, usize::MAX, usize::MAX);

impl BossKind {
    /// Its size facing this way (width, height), in cells.
    pub fn size(self, facing: Side) -> (usize, usize) {
        let rows = self.rows();
        let (w, h) = (rows[0].len(), rows.len());
        if matches!(facing, Side::Top | Side::Bottom) { (w, h) } else { (h, w) }
    }

    /// Its shape for a medal, front downward, or as one sees it: runs of cells (row, left, right) and
    /// whether waves can hurt what is there, once open.
    pub fn silhouette(self) -> Vec<(usize, usize, usize, bool)> {
        let medal = match self {
            BossKind::Kit(recipe) => recipe.medal,
            _ => None,
        };
        let alone = medal.map(|drawn| rows(drawn).iter().map(|r| r.chars().collect()).collect());
        let rows: Vec<Vec<char>> = alone.unwrap_or_else(|| self.rows().iter().map(|r| r.chars().collect()).collect());
        let (seen, size) = (self.drawn_facing(Side::Bottom), (rows[0].len(), rows.len()));
        let (w, h) = if matches!(seen, Side::Top | Side::Bottom) { size } else { (size.1, size.0) };
        let there = |x: usize, y: usize| {
            let (x, y) = drawn((x, y), size, seen);
            rows[y][x]
        };
        let rows: Vec<Vec<char>> = (0..h).map(|y| (0..w).map(|x| there(x, y)).collect()).collect();
        let is_weak = |c: char| color_of(c).is_some();
        let mut runs: Vec<(usize, usize, usize, bool)> = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, &c) in row.iter().enumerate().filter(|&(_, &c)| c != '.' && c != PLATE) {
                match runs.last_mut() {
                    Some(run) if (run.0, run.2, run.3) == (y, x, is_weak(c)) => run.2 += 1,
                    _ => runs.push((y, x, x + 1, is_weak(c))),
                }
            }
        }
        runs
    }

    /// The rows of its drawing, its plate added (`PLATE`) if it is not drawn;
    /// a margin around for it then.
    pub(super) fn rows(self) -> Vec<String> {
        let blueprint = self.blueprint();
        let drawn = (blueprint.reads)(&rows(blueprint.shape));
        let Some(thick) = blueprint.plate_around else { return drawn };
        let width = drawn[0].len();
        let is = |c: char, role: Role| blueprint.pieces.iter().any(|p| p.letter == c && p.role == role);
        let near_core = |x: usize, y: usize| {
            let near = |v: usize| v.saturating_sub(thick)..=v + thick;
            let cell = |x: usize, y: usize| drawn.get(y).and_then(|r| r.as_bytes().get(x)).map(|&c| c as char);
            near(y).any(|y| near(x).any(|x| cell(x, y).is_some_and(|c| is(c, Role::Core))))
        };
        // Below the drawing too: the plate may go past it.
        (0..drawn.len() + thick)
            .map(|y| {
                let cell = |x: usize| drawn.get(y).map_or('.', |r| r.as_bytes()[x] as char);
                let open = |c: char| c == '.' || is(c, Role::Limb);
                (0..width).map(|x| if open(cell(x)) && near_core(x, y) { PLATE } else { cell(x) }).collect()
            })
            .collect()
    }

    /// The points its bodies turn round, from where its box starts, facing that way: none
    /// if each turns round its middle.
    pub(crate) fn pivots(self, facing: Side) -> Vec<(f32, f32)> {
        let (w, h) = self.size(Side::Bottom);
        let (w, h) = (w as f32, h as f32);
        let turned = |(x, y): (f32, f32)| match facing {
            Side::Bottom => (x, y),
            Side::Top => (w - x, h - y),
            Side::Right => (y, w - x),
            Side::Left => (h - y, x),
        };
        self.blueprint().pivots.into_iter().map(turned).collect()
    }

    /// Its parts, its box starting at `at`, facing that way: in the same
    /// order whatever the way. Those that only come later in the fight are
    /// broken, and last.
    pub(crate) fn parts(self, at: (usize, usize), facing: Side) -> Vec<Cut> {
        let mut parts = self.drawn_parts(at, facing);
        let away = self.blueprint().away;
        parts.iter_mut().filter(|p| away.contains(&p.name)).for_each(|p| p.structure.goes_away());
        if let Some((around, later)) = self.blueprint().later {
            let (x, y) = parts.iter().find(|p| p.name == around).expect("it is drawn").structure.center();
            parts.extend(later((x as usize, y as usize), facing));
        }
        for spare in self.blueprint().spares {
            let renamed = |name: &'static str| spare.names.iter().find(|n| n.0 == name).map_or(name, |n| n.1);
            let copies = parts.iter().filter(|p| p.body == spare.like).map(|p| {
                let mut structure = p.structure.clone();
                structure.fall();
                let (name, hangs_on) = (renamed(p.name), p.hangs_on.map(renamed));
                Cut { role: p.role, name, hangs_on, beside: p.beside, body: spare.body, structure }
            });
            let copies: Vec<Cut> = copies.collect();
            parts.extend(copies);
        }
        parts
    }

    fn drawn_parts(self, at: (usize, usize), facing: Side) -> Vec<Cut> {
        let blueprint = self.blueprint();
        let rows = self.rows();
        let (w, h) = (rows[0].len(), rows.len());
        // What a cell belongs to.
        let piece = |c: char, (x, y): (usize, usize)| {
            let fits = |p: &&Piece| {
                let (left, top, right, bottom) = p.within;
                p.letter == c && (left..right).contains(&x) && (top..bottom).contains(&y)
            };
            match c {
                PLATE => &ADDED_PLATE,
                _ => blueprint.pieces.iter().find(fits).unwrap_or(&ARMOR),
            }
        };
        // Each cell's piece; a dark detail (`o`) belongs to the part around
        // it: it is only drawn.
        let mut pieces: BTreeMap<(usize, usize), &Piece> = BTreeMap::new();
        let mut details = Vec::new();
        let mut near = VecDeque::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                match c {
                    '.' => {}
                    'o' => details.push((x, y)),
                    c => {
                        pieces.insert((x, y), piece(c, (x, y)));
                        near.push_back((x, y));
                    }
                }
            }
        }
        let around = |(x, y): (usize, usize)| {
            [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]
                .into_iter()
                .filter(move |&(x, y)| x < w && y < h)
        };
        let is_detail = |c: &(usize, usize)| rows[c.1].as_bytes()[c.0] == b'o';
        while let Some(cell) = near.pop_front() {
            for next in around(cell).filter(is_detail) {
                if !pieces.contains_key(&next) {
                    pieces.insert(next, pieces[&cell]);
                    near.push_back(next);
                }
            }
        }
        let mut parts = Vec::new();
        while let Some((&first, &piece)) = pieces.iter().next() {
            let mut cells = Vec::new();
            let of = |p: &Piece| (p.role, p.name, p.hangs_on, p.body);
            let same = |p: &&Piece| of(p) == of(piece);
            let mut todo = if piece.apart {
                vec![first]
            } else {
                pieces.iter().filter(|(_, p)| same(p)).map(|(&cell, _)| cell).collect()
            };
            while let Some(cell) = todo.pop() {
                if pieces.get(&cell).is_some_and(same) {
                    pieces.remove(&cell);
                    cells.push(cell);
                    todo.extend(around(cell));
                }
            }
            let place = |&c: &(usize, usize)| {
                let (x, y) = turned(c, (w, h), facing);
                (x + at.0, y + at.1)
            };
            let (shape, corner) = Footprint::from_cells(cells.iter().map(place)).expect("a part has cells");
            let marks = Footprint::from_cells(details.iter().filter(|d| cells.contains(d)).map(place));
            // Its color: armor drawn on it does not count.
            let letter = || {
                let of_it = |p: &&Piece| p.name == piece.name && color_of(p.letter).is_some();
                blueprint.pieces.iter().find(of_it).expect("what breaks has a color").letter
            };
            let structure = match piece.role {
                Role::Limb | Role::Core => breakable(corner, shape, letter(), (blueprint.strength)(letter())),
                Role::Armor | Role::Plate if piece.letter == MIRROR => Structure::mirror_shaped(corner, shape),
                Role::Armor | Role::Plate => Structure::scenery_shaped(corner, shape),
            };
            let Piece { role, name, hangs_on, body, .. } = *piece;
            parts.push(Cut { role, name, hangs_on, beside: false, body, structure: structure.of_a_boss(marks) });
        }
        if blueprint.in_order {
            parts.sort_by_key(|part| blueprint.pieces.iter().position(|p| p.name == part.name));
        }
        parts
    }
}

/// The same part of a boss on other cells, some of them dark: its strength is
/// kept.
pub(super) fn cut_from_cells(part: &Structure, cells: Vec<(usize, usize)>, dark: Vec<(usize, usize)>) -> Structure {
    let (shape, at) = Footprint::from_cells(cells).expect("a part has cells");
    part.with_shape(at, shape).of_a_boss(Footprint::from_cells(dark))
}

/// How many steps make a whole turn of a body.
pub(crate) const POSES: u32 = 240;
/// From this one on, the same steps again, mirrored left and right first.
pub(crate) const MIRRORED: u32 = POSES;

/// Several drawings put on one, for a boss of several bodies: each is laid by its point.
pub(super) struct Canvas(Vec<Vec<u8>>);

impl Canvas {
    pub(super) fn new((wide, high): (usize, usize)) -> Self {
        Self(vec![vec![b'.'; wide]; high])
    }

    /// Lays a drawing so that its point is there, turned as `turned` says, from that point.
    pub(super) fn lay_turned<R: AsRef<str>>(
        &mut self,
        rows: &[R],
        point: (usize, usize),
        to: (usize, usize),
        turned: fn((i32, i32)) -> (i32, i32),
    ) {
        for (j, line) in rows.iter().enumerate() {
            for (i, c) in line.as_ref().bytes().enumerate().filter(|(_, c)| *c != b'.') {
                let (dx, dy) = turned((i as i32 - point.0 as i32, j as i32 - point.1 as i32));
                self.0[(to.1 as i32 + dy) as usize][(to.0 as i32 + dx) as usize] = c;
            }
        }
    }

    /// The same, as it is drawn.
    pub(super) fn lay<R: AsRef<str>>(&mut self, rows: &[R], point: (usize, usize), to: (usize, usize)) {
        self.lay_turned(rows, point, to, |way| way);
    }

    /// Fills a box with a letter: from there, so wide, so high.
    pub(super) fn fill(&mut self, (x, y): (usize, usize), (wide, high): (usize, usize), letter: u8) {
        self.0[y..y + high].iter_mut().for_each(|row| row[x..x + wide].fill(letter));
    }

    pub(super) fn rows(self) -> Vec<String> {
        self.0.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
    }
}

/// The rows of a drawing, with a speck of each of these letters it does not show.
pub(super) fn with_specks(rows: &[&str], letters: &str) -> Vec<String> {
    let mut all: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    letters.chars().for_each(|letter| speck(&mut all, letter));
    all
}

/// The same, for parts of one letter each in its own box: a speck in it, if it shows nothing there.
pub(super) fn with_specks_in(rows: &[&str], parts: &[(char, Rect)]) -> Vec<String> {
    const WIDE: usize = 3;
    let mut all: Vec<Vec<u8>> = rows.iter().map(|r| r.as_bytes().to_vec()).collect();
    for &(letter, (x0, y0, x1, y1)) in parts {
        let letter = letter as u8;
        let (x1, y1) = (x1.min(all[0].len()), y1.min(all.len()));
        if (y0..y1).any(|y| all[y][x0..x1].contains(&letter)) {
            continue;
        }
        let solid = |&(x, y): &(usize, usize)| {
            all[y..y + WIDE].iter().all(|row| row[x..x + WIDE].iter().all(|c| matches!(c, b'#' | b'o')))
        };
        let mut places = (y0..y1 - WIDE).flat_map(|y| (x0..x1 - WIDE).map(move |x| (x, y)));
        let (x, y) = places.find(solid).expect("something solid in its box");
        all[y..y + WIDE].iter_mut().for_each(|row| row[x..x + WIDE].fill(letter));
    }
    all.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
}

/// A speck of that letter somewhere solid, if there is none: large enough to be there however it turns.
pub(super) fn speck(rows: &mut [String], letter: char) {
    const WIDE: usize = 3;
    if rows.iter().any(|r| r.contains(letter)) {
        return;
    }
    let brass = |r: &String, x: usize| r.as_bytes()[x..x + WIDE].iter().all(|&c| c == b'#' || c == b'o');
    let places = (0..rows.len() - WIDE).flat_map(|y| (0..rows[0].len() - WIDE).map(move |x| (x, y)));
    let (x, y) = places.into_iter().find(|&(x, y)| rows[y..y + WIDE].iter().all(|r| brass(r, x))).expect("brass");
    rows[y..y + WIDE].iter_mut().for_each(|r| r.replace_range(x..x + WIDE, &letter.to_string().repeat(WIDE)));
}

/// The step of the turn of what is drawn downward that has its front that way, in radians.
pub(crate) fn pose_of(angle: f32) -> u32 {
    let turned = (angle - std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
    (turned * POSES as f32 / std::f32::consts::TAU).round() as u32 % POSES
}

/// How much to turn from one angle to another, by the shorter side, in radians.
pub(crate) fn turn(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

/// This step of a turn, so many further, clockwise: mirrored still, if it was.
pub(crate) fn turned_further(pose: u32, by: i64) -> u32 {
    let mirrored = if pose >= MIRRORED { MIRRORED } else { 0 };
    (pose as i64 + by).rem_euclid(POSES as i64) as u32 + mirrored
}

/// These parts of a boss once it has turned by so many steps from how they are, round
/// this point: in the same order.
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
            let (back_x, back_y) = (dx * cos + dy * sin, dy * cos - dx * sin);
            let back_x = if pose >= MIRRORED { -back_x } else { back_x };
            let (sx, sy) = (cx + back_x - x0 as f32, cy + back_y - y0 as f32);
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

/// This box of a drawing whose front is downward, from a point of it, once the
/// boss faces that way and that point is there.
pub(super) fn faced((left, top, right, bottom): (i64, i64, i64, i64), at: (usize, usize), facing: Side) -> Rect {
    let turned = |(x, y): (i64, i64)| match facing {
        Side::Bottom => (x, y),
        Side::Top => (-x, -y),
        Side::Right => (y, -x),
        Side::Left => (-y, x),
    };
    let ((ax, ay), (bx, by)) = (turned((left, top)), turned((right, bottom)));
    let on_map = |v: i64, from: usize| (from as i64 + v).max(0) as usize;
    (on_map(ax.min(bx), at.0), on_map(ay.min(by), at.1), on_map(ax.max(bx), at.0), on_map(ay.max(by), at.1))
}

/// Where a side of the drawing is once the boss faces that way.
pub(super) fn turned_side(side: Side, facing: Side) -> Side {
    // As many quarters of a turn as from the front of the drawing to its own.
    let mut turned = (side, Side::Bottom);
    while turned.1 != facing {
        turned = (next(turned.0), next(turned.1));
    }
    turned.0
}

/// Armor of a boss that only comes later in the fight: broken until then.
pub(super) fn coming_later(name: &'static str, structure: Structure) -> Cut {
    let mut structure = structure.of_a_boss(None);
    structure.fall();
    Cut { role: Role::Armor, name, hangs_on: None, beside: false, body: 0, structure }
}

/// Where a cell of a drawing of this size (width, height) goes once the boss
/// faces that way: turned, never mirrored, its left claw stays its left one.
pub(crate) fn turned((x, y): (usize, usize), (w, h): (usize, usize), facing: Side) -> (usize, usize) {
    match facing {
        Side::Bottom => (x, y),
        Side::Top => (w - 1 - x, h - 1 - y),
        Side::Right => (y, w - 1 - x),
        Side::Left => (h - 1 - y, x),
    }
}

/// The side after this one, going round.
pub(crate) fn next(side: Side) -> Side {
    match side {
        Side::Top => Side::Right,
        Side::Right => Side::Bottom,
        Side::Bottom => Side::Left,
        Side::Left => Side::Top,
    }
}

/// `turned`, back: the cell of the drawing that is there on the map, from the
/// corner of the boss's box.
pub(crate) fn drawn((x, y): (usize, usize), (w, h): (usize, usize), facing: Side) -> (usize, usize) {
    match facing {
        Side::Bottom => (x, y),
        Side::Top => (w - 1 - x, h - 1 - y),
        Side::Right => (w - 1 - y, x),
        Side::Left => (y, h - 1 - x),
    }
}

/// The wavelength a color's letter stands for, in the drawings: a capital, that a recipe writes
/// over some of it, is another part of the same color.
pub(crate) fn color_of(letter: char) -> Option<f32> {
    match letter.to_ascii_lowercase() {
        'b' => Some(SHOT_LEVELS[0]),
        'g' => Some(SHOT_LEVELS[1]),
        'r' => Some(SHOT_LEVELS[2]),
        'v' => Some(VIOLET),
        'y' => Some(YELLOW),
        _ => None,
    }
}

/// A breakable part of the color this letter stands for, so many times as
/// strong as a block of its size.
fn breakable(at: (usize, usize), shape: Footprint, letter: char, strength: f32) -> Structure {
    let color = color_of(letter).expect("a color's letter");
    let part = Structure::breakable_shaped(at, shape, color);
    let strength = part.strength().expect("it is breakable") * strength;
    part.with_strength(strength)
}

/// A cell of a mirror: armor that shows it reflects.
const MIRROR: char = 'm';

/// A cell of a plate that is not drawn.
const PLATE: char = '=';

/// The rows of a drawing: its lines but for the comments (`;`).
pub(super) fn rows(shape: &str) -> Vec<&str> {
    shape.lines().filter(|l| !l.is_empty() && !l.starts_with(';')).collect()
}

/// A drawing with two cells by two of each of these letters that it does not have, at that place: a
/// part that does not show has cells all the same.
pub(super) fn with_hints(shape: &[&str], hints: &[(u8, (usize, usize))]) -> Vec<String> {
    let mut all = Canvas::new((shape[0].len(), shape.len()));
    all.lay(shape, (0, 0), (0, 0));
    for &(letter, at) in hints.iter().filter(|h| !shape.iter().any(|row| row.as_bytes().contains(&h.0))) {
        all.fill(at, (2, 2), letter);
    }
    all.rows()
}

/// The rows of a drawing, as they are.
fn as_drawn(drawn: &[&str]) -> Vec<String> {
    drawn.iter().map(|&row| row.to_owned()).collect()
}

/// A drawing whose holes, the empty cells nothing outside of it reaches, are
/// dark details (`o`).
pub(super) fn filled(drawn: &[&str]) -> Vec<String> {
    let (w, h) = (drawn[0].len(), drawn.len());
    let empty = |x: usize, y: usize| drawn[y].as_bytes()[x] == b'.';
    let mut outside = vec![false; w * h];
    let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
    let mut todo: Vec<(usize, usize)> = edge.collect();
    while let Some((x, y)) = todo.pop() {
        if x < w && y < h && empty(x, y) && !std::mem::replace(&mut outside[y * w + x], true) {
            todo.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
        }
    }
    let cell =
        |x: usize, y: usize| if empty(x, y) && !outside[y * w + x] { 'o' } else { drawn[y].as_bytes()[x] as char };
    (0..h).map(|y| (0..w).map(|x| cell(x, y)).collect()).collect()
}
