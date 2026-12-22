// SPDX-License-Identifier: GPL-3.0-or-later
//! Maps drawn as text, one character per block of cells.
//!
//! ```text
//! ; A comment.
//! scale 8
//! ..........
//! ..P...##..
//! ......#...
//! ...bbb....
//! patrol 3 3 4 0
//! ```
//!
//! - `.` is open ground, `#` scenery, `m` a mirror (scenery shown as
//!   such), `%` the adventure's rock (scenery that swallows most waves),
//!   `b`, `g` and `r` breakable structures of the three levels' colors
//!   (blue, green, red), `v` one that only an exchanger's violet breaks,
//!   `e` an exchanger, `P` where the player starts. Touching characters of the same kind (side by
//!   side, not only by a corner) make one structure, of any shape.
//! - `scale N` (before the grid; 12 if left out, at most 64): each
//!   character is N by N cells.
//! - `patrol COL ROW DX DY [SPEED]`: the breakable structure that covers
//!   character (COL, ROW), counted from 0, patrols DX, DY characters away
//!   and back, at SPEED cells per tick if given (at most 1). Scenery never
//!   moves.
//! - `exchanger COL ROW SIDE IN OUT`: the exchanger that covers character
//!   (COL, ROW), a rectangle of `e`, takes in color IN on its side SIDE
//!   (`up`, `down`, `left` or `right`) and sends it back, as a mirror would,
//!   in color OUT (`b`, `g`, `r` or `v`). Every exchanger needs its line.
//! - Lines starting with `;` are comments. The grid is one block of lines:
//!   no blank line inside it. Its rows may differ in length: short ones
//!   are open ground at their end.
//!
//! Errors give the line they are on, counted from 1, and columns counted
//! from 0, as in `patrol` lines.

use std::fmt;

use crate::footprint::{Footprint, Side};
use crate::map::{Map, MapError, check_size};
use crate::structure::{MAX_PATROL_SPEED, Motion, Structure};
use crate::tuning::{ABSORPTION_BAND, SHOT_LEVELS, VIOLET};

/// Cells per character when the map does not say.
const DEFAULT_SCALE: usize = 12;
/// Most cells per character.
const MAX_SCALE: usize = 64;

/// What is wrong with a map's text.
#[derive(Clone, Debug, PartialEq)]
pub enum MapTextError {
    /// A line that cannot be read: its number (from 1) and why.
    Line(usize, String),
    /// No `P`, or more than one.
    Start(usize),
    /// An exchanger (its first character's column and row) without its
    /// `exchanger` line.
    ExchangerWithoutLine(usize, usize),
    /// The text reads, but the map cannot be played.
    Invalid(MapError),
}

impl fmt::Display for MapTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapTextError::Line(n, why) => write!(f, "line {n}: {why}"),
            MapTextError::Start(0) => write!(f, "no start: put one P on the map"),
            MapTextError::Start(n) => write!(f, "{n} starts: put only one P on the map"),
            MapTextError::ExchangerWithoutLine(x, y) => {
                write!(f, "the exchanger at column {x}, row {y} needs a line: exchanger {x} {y} SIDE IN OUT")
            }
            MapTextError::Invalid(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for MapTextError {}

/// What a character of the grid stands for.
#[derive(Clone, Copy, PartialEq)]
enum Block {
    Open,
    Scenery,
    Mirror,
    /// The adventure's rock.
    Bedrock,
    Exchanger,
    /// A breakable structure of one of the colors (see `color`).
    Breakable(char),
}

/// The wavelength a color's letter stands for.
fn color(c: char) -> Option<f32> {
    match c {
        'b' => Some(SHOT_LEVELS[0]),
        'g' => Some(SHOT_LEVELS[1]),
        'r' => Some(SHOT_LEVELS[2]),
        'v' => Some(VIOLET),
        _ => None,
    }
}

fn block(c: char) -> Option<Block> {
    match c {
        '.' | 'P' => Some(Block::Open),
        '#' => Some(Block::Scenery),
        'm' => Some(Block::Mirror),
        '%' => Some(Block::Bedrock),
        'e' => Some(Block::Exchanger),
        _ => color(c).map(|_| Block::Breakable(c)),
    }
}

/// Each structure of a grid: its kind and its characters.
type Groups = Vec<(Block, Vec<(usize, usize)>)>;

/// A patrol line: character, offset in characters, optional speed, and
/// the line it is on.
struct Patrol {
    at: (usize, usize),
    offset: (i32, i32),
    speed: Option<f32>,
    line: usize,
}

/// An exchanger line: character, direction, colors, and the line it is on.
struct ExchangerLine {
    at: (usize, usize),
    face: Side,
    input: f32,
    output: f32,
    line: usize,
}

impl Map {
    /// Reads a map drawn as text (see the module's doc) and checks it.
    pub fn from_text(text: &str) -> Result<Map, MapTextError> {
        let mut scale = DEFAULT_SCALE;
        let mut rows: Vec<Vec<Block>> = Vec::new();
        let mut grid_ended = false;
        // Each `P`: column, row and line.
        let mut starts = Vec::new();
        let mut patrols = Vec::new();
        let mut exchangers: Vec<ExchangerLine> = Vec::new();
        for (k, line) in text.lines().enumerate() {
            let n = k + 1;
            let bad = |why: String| MapTextError::Line(n, why);
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.first().copied() {
                None => grid_ended = !rows.is_empty(),
                Some(w) if w.starts_with(';') => {}
                Some("scale") => {
                    if !rows.is_empty() {
                        return Err(bad("scale must come before the grid".into()));
                    }
                    scale = match words[1..] {
                        [s] => s
                            .parse()
                            .ok()
                            .filter(|s| (1..=MAX_SCALE).contains(s))
                            .ok_or(bad(format!("bad scale {s:?}: 1 to {MAX_SCALE}")))?,
                        _ => return Err(bad("expected: scale N".into())),
                    };
                }
                Some("patrol") => patrols.push(read_patrol(&words[1..], n).ok_or(bad(format!(
                    "expected: patrol COL ROW DX DY [SPEED], whole numbers (SPEED above 0, at most {MAX_PATROL_SPEED})"
                )))?),
                Some("exchanger") => exchangers.push(
                    read_exchanger(&words[1..], n).ok_or(bad(
                        "expected: exchanger COL ROW SIDE IN OUT (SIDE: up, down, left or right; IN, OUT: b, g, r or v)"
                            .into(),
                    ))?,
                ),
                Some(_) => {
                    if grid_ended {
                        return Err(bad("a blank line cuts the grid: draw open ground with dots".into()));
                    }
                    let y = rows.len();
                    let mut row = Vec::new();
                    for (x, c) in line.chars().enumerate() {
                        let b = block(c).ok_or(bad(format!("unknown character {c:?} at column {x}")))?;
                        if c == 'P' {
                            starts.push((x, y, n));
                        }
                        row.push(b);
                    }
                    rows.push(row);
                }
            }
        }
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        let size = (width * scale, rows.len() * scale);
        // Before building anything that large.
        check_size(size.0, size.1).map_err(MapTextError::Invalid)?;
        for row in &mut rows {
            row.resize(width, Block::Open);
        }
        let [(sx, sy, start_line)] = starts[..] else { return Err(MapTextError::Start(starts.len())) };
        let start = ((sx * scale) as f32 + scale as f32 / 2.0, (sy * scale) as f32 + scale as f32 / 2.0);

        // Structures, in the order their first character comes, row by row.
        let (groups, owner) = components(&rows);
        let mut structures: Vec<Structure> = groups
            .iter()
            .map(|(kind, chars)| {
                let cells = chars.iter().flat_map(|&(x, y)| {
                    (0..scale).flat_map(move |dy| (0..scale).map(move |dx| (x * scale + dx, y * scale + dy)))
                });
                let (shape, at) = Footprint::from_cells(cells).expect("a structure has at least one character");
                match *kind {
                    Block::Breakable(c) => Structure::breakable_shaped(at, shape, color(c).expect("a color's letter")),
                    Block::Mirror => Structure::mirror_shaped(at, shape),
                    Block::Bedrock => Structure::bedrock_shaped(at, shape),
                    _ => Structure::scenery_shaped(at, shape),
                }
            })
            .collect();
        for e in exchangers {
            let bad = |why: &str| MapTextError::Line(e.line, why.to_owned());
            let (x, y) = e.at;
            let here = owner.get(y).and_then(|row| row.get(x)).copied().flatten();
            let Some(i) = here.filter(|&i| groups[i].0 == Block::Exchanger) else {
                return Err(bad(&format!("no exchanger (e) at column {x}, row {y}")));
            };
            if structures[i].exchange().is_some() {
                return Err(bad("this exchanger already has a line"));
            }
            let (x0, y0, x1, y1) = structures[i].bounds();
            if structures[i].shape().area() != (x1 - x0) * (y1 - y0) {
                return Err(bad("an exchanger must be a rectangle"));
            }
            if (e.input - e.output).abs() <= ABSORPTION_BAND {
                return Err(bad("an exchanger must send out another color than it takes in"));
            }
            structures[i] = Structure::exchanger((x0, y0, x1, y1), e.input, e.output, e.face);
        }
        if let Some(i) =
            (0..groups.len()).find(|&i| groups[i].0 == Block::Exchanger && structures[i].exchange().is_none())
        {
            let (x, y) = groups[i].1[0];
            return Err(MapTextError::ExchangerWithoutLine(x, y));
        }
        for p in patrols {
            let bad = |why: &str| MapTextError::Line(p.line, why.to_owned());
            let (x, y) = p.at;
            let Some(i) = owner.get(y).and_then(|row| row.get(x)).copied().flatten() else {
                return Err(bad(&format!("no structure at column {x}, row {y}")));
            };
            let s = &structures[i];
            if !s.is_breakable() {
                return Err(bad("only breakable structures (b, g, r, v) patrol"));
            }
            if s.motion() != Motion::Fixed {
                return Err(bad("this structure already has a patrol line"));
            }
            if p.offset == (0, 0) {
                return Err(bad("a patrol must go somewhere: DX or DY must not be 0"));
            }
            let far = |by: i32| by.checked_mul(scale as i32).ok_or(bad("this patrol leaves the map"));
            let offset = (far(p.offset.0)?, far(p.offset.1)?);
            let (x0, y0, x1, y1) = s.bounds();
            let (dx, dy) = (offset.0 as i64, offset.1 as i64);
            let on_map = x0 as i64 + dx >= 0 && y0 as i64 + dy >= 0;
            if !(on_map && x1 as i64 + dx <= size.0 as i64 && y1 as i64 + dy <= size.1 as i64) {
                return Err(bad("this patrol leaves the map"));
            }
            let s = s.clone().patrolling(offset);
            structures[i] = match p.speed {
                Some(speed) => s.with_speed(speed),
                None => s,
            };
        }
        let map = Map { width: size.0, height: size.1, start, structures };
        map.check().map_err(|e| match e {
            MapError::BadStart(_) => MapTextError::Line(
                start_line,
                format!("the player cannot start at column {sx}: too close to the edge or to a structure"),
            ),
            e => MapTextError::Invalid(e),
        })?;
        Ok(map)
    }
}

fn read_exchanger(words: &[&str], line: usize) -> Option<ExchangerLine> {
    let [x, y, face, input, output] = words else { return None };
    let face = match *face {
        "up" => Side::Top,
        "down" => Side::Bottom,
        "left" => Side::Left,
        "right" => Side::Right,
        _ => return None,
    };
    let letter = |w: &str| {
        let mut chars = w.chars();
        chars.next().filter(|_| chars.next().is_none()).and_then(color)
    };
    let at = (x.parse().ok()?, y.parse().ok()?);
    Some(ExchangerLine { at, face, input: letter(input)?, output: letter(output)?, line })
}

fn read_patrol(words: &[&str], line: usize) -> Option<Patrol> {
    let number = |k: usize| words.get(k)?.parse::<i64>().ok();
    if !(4..=5).contains(&words.len()) {
        return None;
    }
    let at = (usize::try_from(number(0)?).ok()?, usize::try_from(number(1)?).ok()?);
    let offset = (i32::try_from(number(2)?).ok()?, i32::try_from(number(3)?).ok()?);
    let speed = match words.get(4) {
        Some(s) => Some(s.parse::<f32>().ok().filter(|v| *v > 0.0 && *v <= MAX_PATROL_SPEED)?),
        None => None,
    };
    Some(Patrol { at, offset, speed, line })
}

/// Structures in a grid: each group of touching characters of the same
/// kind (by their sides), in the order of its first character, row by
/// row; and which group each character belongs to.
fn components(rows: &[Vec<Block>]) -> (Groups, Vec<Vec<Option<usize>>>) {
    let (w, h) = (rows.first().map_or(0, Vec::len), rows.len());
    let mut owner = vec![vec![None; w]; h];
    let mut groups = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let kind = rows[y][x];
            if kind == Block::Open || owner[y][x].is_some() {
                continue;
            }
            let id = groups.len();
            let mut chars = Vec::new();
            let mut todo = vec![(x, y)];
            owner[y][x] = Some(id);
            while let Some((cx, cy)) = todo.pop() {
                chars.push((cx, cy));
                let near = [(cx.wrapping_sub(1), cy), (cx + 1, cy), (cx, cy.wrapping_sub(1)), (cx, cy + 1)];
                for (nx, ny) in near {
                    if nx < w && ny < h && rows[ny][nx] == kind && owner[ny][nx].is_none() {
                        owner[ny][nx] = Some(id);
                        todo.push((nx, ny));
                    }
                }
            }
            groups.push((kind, chars));
        }
    }
    (groups, owner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::{Kind, Motion};

    const SMALL: &str = "\
; A small map.
scale 4
..........
.P....##..
......#...
.bb.......
..b....rr.
patrol 7 4 -3 0 0.5
";

    #[test]
    fn a_map_reads_from_text() {
        let map = Map::from_text(SMALL).unwrap();
        assert_eq!((map.width, map.height), (40, 20));
        assert_eq!(map.start, (6.0, 6.0));
        assert_eq!(map.structures.len(), 3);
        // The scenery: an L of three characters, 12 by 8 cells.
        let rock = &map.structures[0];
        assert_eq!(rock.kind(), Kind::Scenery);
        assert_eq!(rock.bounds(), (24, 4, 32, 12));
        assert_eq!(rock.shape().area(), 3 * 16);
        // The blue one, also three characters, and the red patrol.
        assert_eq!(map.structures[1].color(), Some(SHOT_LEVELS[0]));
        assert_eq!(map.structures[1].bounds(), (4, 12, 12, 20));
        assert_eq!(map.structures[2].motion(), Motion::Patrol { offset: (-12, 0), speed: 0.5 });
    }

    #[test]
    fn characters_touching_by_a_corner_are_two_structures() {
        let map = Map::from_text("P...\n.#..\n..#.\n").unwrap();
        assert_eq!(map.structures.len(), 2);
        // Mirrors too, apart from rocks they touch.
        let map = Map::from_text("P...\n.#m.\n").unwrap();
        assert_eq!(map.structures.iter().filter(|s| s.is_mirror()).count(), 1);
        assert_eq!(map.structures.len(), 2);
    }

    #[test]
    fn mistakes_say_where_they_are() {
        let err = |text: &str| Map::from_text(text).unwrap_err().to_string();
        assert_eq!(err("P..\n.x.\n"), "line 2: unknown character 'x' at column 1");
        assert_eq!(err("...\n"), "no start: put one P on the map");
        assert_eq!(err("P..P\n"), "2 starts: put only one P on the map");
        assert_eq!(err("P..\nscale 4\n"), "line 2: scale must come before the grid");
        assert_eq!(err("P...\npatrol 2 0 1 0\n"), "line 2: no structure at column 2, row 0");
        assert!(err("P..\npatrol 1 x 0 0\n").starts_with("line 2: expected: patrol"));
        assert_eq!(err("P.r.\n..r.\npatrol 2 0 5 0\n"), "line 3: this patrol leaves the map");
        assert_eq!(err("P.r.\n..r.\npatrol 2 0 2147483647 0\n"), "line 3: this patrol leaves the map");
        assert_eq!(err("P.#.\n..#.\npatrol 2 0 1 0\n"), "line 3: only breakable structures (b, g, r, v) patrol");
        assert_eq!(err("P.r.\n....\npatrol 2 0 0 0\n"), "line 3: a patrol must go somewhere: DX or DY must not be 0");
        let twice = "P.r..\n.....\npatrol 2 0 1 0\npatrol 2 0 0 1\n";
        assert_eq!(err(twice), "line 4: this structure already has a patrol line");
        assert_eq!(err("P...\n....\n\n.#..\n"), "line 4: a blank line cuts the grid: draw open ground with dots");
        assert_eq!(err("P.. .\n"), "line 1: unknown character ' ' at column 3");
        assert!(err("scale 100\nP\n").starts_with("line 1: bad scale"));
        let huge = format!("scale 64\nP{}{}\n", ".".repeat(199), format!("\n{}", ".".repeat(200)).repeat(199));
        assert!(err(&huge).contains("too large"));
        let thin = format!("P{}\n", ".".repeat(64_000));
        assert!(err(&thin).contains("too large"), "a thin map is no exception");
        let at_edge = "scale 2\n....\nP...\n....\n....\n";
        assert_eq!(
            err(at_edge),
            "line 3: the player cannot start at column 0: too close to the edge or to a structure"
        );
    }

    const EXCHANGER: &str = "scale 6\n........\nP....ee.\n.....ee.\n....v...\n";

    #[test]
    fn exchangers_read_from_text() {
        let map = Map::from_text(&format!("{EXCHANGER}exchanger 6 2 left r v\n")).unwrap();
        let e = map.structures[0].exchange().expect("an exchanger");
        assert_eq!((e.input, e.output, e.face), (SHOT_LEVELS[2], VIOLET, Side::Left));
        assert_eq!(map.structures[0].bounds(), (30, 6, 42, 18));
        assert_eq!(map.structures[1].color(), Some(VIOLET));
        let trial = Map::from_text(include_str!("../../../maps/exchanger.map")).expect("the trial map reads");
        assert!(trial.structures[0].is_bedrock());
    }

    #[test]
    fn wrong_exchangers_are_explained() {
        let error = |lines: &str| Map::from_text(&format!("{EXCHANGER}{lines}")).unwrap_err().to_string();
        for (lines, why) in [
            ("", "exchanger 5 1 SIDE IN OUT"),
            ("exchanger 0 0 left r v", "line 6: no exchanger"),
            ("exchanger 4 3 left r v", "line 6: no exchanger"),
            ("exchanger 5 1 left r r", "another color"),
            ("exchanger 5 1 right r v", "no open ground"),
            ("exchanger 5 1 down r v", "no open ground"),
            ("exchanger 5 1 west r v", "expected: exchanger"),
            ("exchanger 5 1 left red v", "expected: exchanger"),
            ("exchanger 5 1 left r v\nexchanger 6 2 left r v", "line 7: this exchanger already"),
        ] {
            assert!(error(lines).contains(why), "{lines:?}: {}", error(lines));
        }
        let bent = "scale 6\n........\nP....ee.\n.....e..\nexchanger 5 1 left r v";
        assert!(Map::from_text(bent).unwrap_err().to_string().contains("rectangle"));
    }
}
