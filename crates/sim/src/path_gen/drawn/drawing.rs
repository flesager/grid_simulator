// SPDX-License-Identifier: GPL-3.0-or-later
//! A room as it is drawn, in text.
//!
//! In a drawing one comes in from the left and leaves by the right. A character is a
//! block of 6 cells:
//!
//! - `%` the rock, `.` open ground, `#` plain wall, `m` a mirror, `~` a ditch (waves go
//!   over it, ships do not), `n` the mouth of a burrow, in the rock, `u` one
//!   that every second pack comes out of;
//! - `w` a well of violet; `t` a trigger, `a` a gauge, `V` the mast of a small vane, `d` a
//!   door, `G` a door that any wave opens, `P` where the player starts or comes back, `h` a
//!   hull point to take, `b` a bomb, `s` a small moth that sits in the way, `r` the iris
//!   of an eye, `f` a furnace, `+` the rails of a small train, a closed loop, `y` a vat,
//!   `j` the leaves of jaws, `l` a vine and `o` its root, `Q` a bird on its perch;
//! - in the room before the boss, `N` the nest where one is whole again and, in the
//!   rock, `M` the medal of who waits behind.
//!
//! Then a line for what needs one, places being those of top left blocks:
//!
//! - `trigger COL ROW COLOR LOCK`, `door COL ROW LOCK`: as in `map_text`. Lock 1 is that
//!   of the way out, 9 that of a detour, 2 to 7 those of doors that hide a trigger, 8 that of
//!   what opens nothing (a moth's lamps);
//! - `gauge COL ROW COLOR LOCK`: a trigger that leaks;
//! - `vane COL ROW WAY COLOR LOCK`: the way its arrow points at first (`left`, `right`,
//!   `up`, `down`), and the trigger on its tail;
//! - `eye COL ROW WAY LOCK`: the way it looks, and the lock it keeps shut;
//! - `furnace COL ROW WAY COLORS LOCK`: the way it spits, its balls in turn (`brb`);
//! - `train COL ROW WAY COLORS LOCK`: where its engine starts and the way it goes, its
//!   wagons from the tail;
//! - `vat COL ROW BLUE RED LOCK`: its marks, in tenths; `0 0` if it only spills;
//! - `jaws COL ROW COL ROW LOCK`: their two leaves, and the lock that holds them open;
//! - `vine COL ROW COL ROW COLOR LOCK`: what grows, then its root, and what burns it;
//! - `perch COL ROW WAY COLOR LOCK`: as a vane;
//! - `den LOCK`: enemies live there, and keep that lock shut;
//! - `fire COL ROW at COL ROW COLOR`: how to set each trigger off, in the same order, vanes last,
//!   for the tests to try; `v` is let go after it was taken from the well; `fire spill` for
//!   one that only what a vat spills reaches.

use super::made::LOCKS;
use super::{BLOCK, Box, Point, add};
use crate::arena::{SWEEPS, UNIT_RADIUS};
use crate::footprint::Side;
use crate::structure::Columns;
use crate::tuning::{SHOT_LEVELS, VIOLET};

/// All that a block can be: see above.
const LETTERS: &str = "%.#m~nuwtaVdGPhbsrf+yjloQNM";

/// How to set a trigger off: from where, toward where (blocks), with which color.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fire {
    pub(super) from: Point,
    pub(super) at: Point,
    pub(super) color: f32,
}

/// A room, as its text says.
#[derive(Clone, Debug, Default)]
pub(super) struct Drawing {
    pub(super) grid: Vec<Vec<char>>,
    /// Where, their color, their lock, and whether they leak.
    pub(super) triggers: Vec<(Point, f32, usize, bool)>,
    /// Where, the way they point, their color, their lock.
    pub(super) vanes: Vec<(Point, Side, f32, usize)>,
    pub(super) doors: Vec<(Point, usize)>,
    pub(super) den: Option<usize>,
    /// Where the irises are, the side they look to, their lock.
    pub(super) eyes: Vec<(Point, Side, usize)>,
    /// Where, the way it spits or goes, its colors, its lock.
    pub(super) furnaces: Vec<(Point, Side, Vec<f32>, usize)>,
    pub(super) trains: Vec<(Point, Side, Vec<f32>, usize)>,
    /// Where, its marks if it has some, its lock.
    pub(super) vats: Vec<(Point, Option<Columns>, usize)>,
    /// The two leaves, the lock.
    pub(super) jaws: Vec<(Point, Point, usize)>,
    /// The vine, its root, the color of the root, its lock.
    pub(super) vines: Vec<(Point, Point, f32, usize)>,
    pub(super) perches: Vec<(Point, Side, f32, usize)>,
    /// How to set off each trigger: none if a hand cannot.
    pub(super) fires: Vec<Option<Fire>>,
}

impl Drawing {
    /// Reads a drawing. They are part of the game: what is wrong with one is a bug.
    pub(super) fn read(text: &str) -> Self {
        let mut d = Self::default();
        for line in text.lines().filter(|l| !l.starts_with(';') && !l.is_empty()) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |k: usize| words[k].parse::<i64>().unwrap_or_else(|_| panic!("a number in: {line}"));
            let color_of = |letter: char| match letter {
                'b' => SHOT_LEVELS[0],
                'g' => SHOT_LEVELS[1],
                'r' => SHOT_LEVELS[2],
                'v' => VIOLET,
                _ => panic!("a color in: {line}"),
            };
            let color = |k: usize| color_of(words[k].chars().next().expect("a word"));
            let colors = |k: usize| words[k].chars().map(color_of).collect();
            let side = |k: usize| match words[k] {
                "left" => Side::Left,
                "right" => Side::Right,
                "up" => Side::Top,
                "down" => Side::Bottom,
                _ => panic!("a side in: {line}"),
            };
            match words[0] {
                kind @ ("trigger" | "gauge") => {
                    d.triggers.push(((number(1), number(2)), color(3), number(4) as usize, kind == "gauge"))
                }
                "vane" => {
                    d.vanes.push(((number(1), number(2)), side(3), color(4), number(5) as usize));
                }
                "eye" => d.eyes.push(((number(1), number(2)), side(3), number(4) as usize)),
                "furnace" => d.furnaces.push(((number(1), number(2)), side(3), colors(4), number(5) as usize)),
                "train" => d.trains.push(((number(1), number(2)), side(3), colors(4), number(5) as usize)),
                "vat" => {
                    let marks = [number(3) as f32 / 10.0, number(4) as f32 / 10.0];
                    let marks = Some(marks).filter(|m| *m != [0.0; 2]);
                    d.vats.push(((number(1), number(2)), marks, number(5) as usize));
                }
                "jaws" => {
                    d.jaws.push(((number(1), number(2)), (number(3), number(4)), number(5) as usize));
                }
                "vine" => {
                    d.vines.push(((number(1), number(2)), (number(3), number(4)), color(5), number(6) as usize));
                }
                "perch" => d.perches.push(((number(1), number(2)), side(3), color(4), number(5) as usize)),
                "door" => d.doors.push(((number(1), number(2)), number(3) as usize)),
                "den" => d.den = Some(number(1) as usize),
                "fire" if words[1] == "spill" => d.fires.push(None),
                "fire" => {
                    let (from, at) = ((number(1), number(2)), (number(4), number(5)));
                    d.fires.push(Some(Fire { from, at, color: color(6) }));
                }
                _ => {
                    assert!(line.chars().all(|c| LETTERS.contains(c)), "a letter unknown in: {line}");
                    d.grid.push(line.chars().collect());
                }
            }
        }
        assert!(d.grid.iter().all(|row| row.len() == d.grid[0].len()), "uneven rows: {}", d.grid[0].len());
        d.check(text);
        d
    }

    /// What a slip in a drawing would leave unseen: a line about nothing, a door that
    /// fills half of the way out...
    fn check(&self, text: &str) {
        let places = |letter| match letter {
            't' | 'a' => self.triggers.iter().filter(|t| t.3 == (letter == 'a')).map(|t| t.0).collect(),
            'r' => self.eyes.iter().map(|t| t.0).collect(),
            'f' => self.furnaces.iter().map(|t| t.0).collect(),
            'y' => self.vats.iter().map(|t| t.0).collect(),
            'j' => self.jaws.iter().flat_map(|j| [j.0, j.1]).collect(),
            'l' => self.vines.iter().map(|v| v.0).collect(),
            'o' => self.vines.iter().map(|v| v.1).collect(),
            'Q' => self.perches.iter().map(|v| v.0).collect(),
            'V' => self.vanes.iter().map(|t| t.0).collect(),
            'd' => self.doors.iter().map(|t| t.0).collect(),
            _ => self.find('G').into_iter().collect::<Vec<_>>(),
        };
        for letter in ['t', 'a', 'V', 'r', 'f', 'y', 'j', 'l', 'o', 'Q', 'd', 'G'] {
            let (groups, places) = (self.groups(letter), places(letter));
            assert_eq!(groups.len(), places.len(), "a line for each `{letter}` in:\n{text}");
            for at in places {
                assert_eq!(self.at(at), letter, "no `{letter}` at {at:?} in:\n{text}");
                let (x0, y0, x1, y1) = self.box_from(at);
                let whole = groups.iter().find(|g| g.contains(&at)).is_some_and(|g| {
                    let inside = |p: &Point| (x0..x1).contains(&p.0) && (y0..y1).contains(&p.1);
                    g.len() as i64 == (x1 - x0) * (y1 - y0) && g.iter().all(inside)
                });
                assert!(whole, "`{letter}` at {at:?} is not a rectangle from its top left block in:\n{text}");
            }
        }
        let opens = self.den.is_none() || self.find('n').is_some();
        assert!(opens, "those who live there have no burrow in:\n{text}");
        let (x, _) = self.size();
        let (top, _) = self.way(x - 1).expect("a way out");
        let shut = self.at((x - 1, top)) == 'd';
        assert!(!shut || self.doors.contains(&((x - 1, top), 1)), "the way out has lock 1 in:\n{text}");
        assert_eq!(self.fires.len(), self.triggers.len() + self.vanes.len(), "a shot for each trigger in:\n{text}");
        assert!(self.trains.iter().all(|t| self.rails(t.0, t.1).is_some()), "rails that do not close in:\n{text}");
        let triggers = self.triggers.iter().map(|t| t.2);
        let turning = self.vanes.iter().chain(&self.perches).map(|v| v.3);
        let machines = self.furnaces.iter().chain(&self.trains).map(|f| f.3).chain(self.vats.iter().map(|v| v.2));
        let hazards = self.jaws.iter().map(|j| j.2).chain(self.vines.iter().map(|v| v.3));
        let doors = self.doors.iter().map(|d| d.1).chain(self.den).chain(self.eyes.iter().map(|e| e.2));
        let mut locks = triggers.chain(turning).chain(machines).chain(hazards).chain(doors);
        assert!(locks.all(|l| (1..LOCKS).contains(&l)), "locks from 1 to 9 in:\n{text}");
        // A vane sweeps the ground round its mast: one never comes back there.
        let (x, y) = self.stand();
        let far = |p: Point| (((p.0 - x) * BLOCK as i64) as f32).hypot(((p.1 - y) * BLOCK as i64) as f32);
        let mut masts = self.vanes.iter().chain(&self.perches).map(|v| v.0);
        assert!(masts.all(|m| far(m) > SWEEPS + 2.0 * UNIT_RADIUS), "one comes back under a vane in:\n{text}");
    }

    pub(super) fn size(&self) -> Point {
        (self.grid[0].len() as i64, self.grid.len() as i64)
    }

    pub(super) fn at(&self, (x, y): Point) -> char {
        let inside = x >= 0 && y >= 0 && x < self.size().0 && y < self.size().1;
        if inside { self.grid[y as usize][x as usize] } else { '%' }
    }

    pub(super) fn blocks(&self) -> impl Iterator<Item = (Point, char)> + '_ {
        let (w, h) = self.size();
        (0..h).flat_map(move |y| (0..w).map(move |x| ((x, y), self.at((x, y)))))
    }

    /// The first block with this letter.
    pub(super) fn find(&self, letter: char) -> Option<Point> {
        self.blocks().find(|&(_, c)| c == letter).map(|(at, _)| at)
    }

    /// The rails of a train that starts there, that way: the blocks where they turn, in
    /// order. None if they do not come back to it.
    pub(super) fn rails(&self, start: Point, way: Side) -> Option<Vec<Point>> {
        let mut way = match way {
            Side::Left => (-1, 0),
            Side::Right => (1, 0),
            Side::Top => (0, -1),
            Side::Bottom => (0, 1),
        };
        let (mut at, mut turns) = (start, Vec::new());
        for _ in 0..self.blocks().count() {
            let on = |w: Point| self.at(add(at, w)) == '+';
            let turned = [way, (way.1, way.0), (-way.1, -way.0)].into_iter().find(|&w| on(w))?;
            if turned != way {
                turns.push(at);
                way = turned;
            }
            at = add(at, way);
            if at == start {
                return Some(turns);
            }
        }
        None
    }

    /// The box around the open blocks one gets to from there, but for those of a wall: what
    /// is behind jaws.
    pub(super) fn pocket(&self, from: Point, wall: Box) -> Box {
        let is_wall = |p: Point| p.0 >= wall.0 && p.0 < wall.2 && p.1 >= wall.1 && p.1 < wall.3;
        let (mut all, mut next) = (vec![from], 0);
        while next < all.len() {
            for way in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = add(all[next], way);
                if !matches!(self.at(p), '%' | '#' | 'm') && !is_wall(p) && !all.contains(&p) {
                    all.push(p);
                }
            }
            next += 1;
        }
        super::made::box_around(&all)
    }

    /// The box of blocks of one letter that starts there.
    pub(super) fn box_from(&self, (x, y): Point) -> Box {
        let same = |p: Point| self.at(p) == self.at((x, y));
        let right = (x..).find(|&i| !same((i, y))).expect("it ends");
        (x, y, right, (y..).find(|&j| !same((x, j))).expect("it ends"))
    }

    /// The groups of touching blocks with this letter.
    pub(super) fn groups(&self, letter: char) -> Vec<Vec<Point>> {
        let mut left: Vec<Point> = self.blocks().filter(|b| b.1 == letter).map(|b| b.0).collect();
        let mut groups = Vec::new();
        while let Some(first) = left.pop() {
            let mut group = vec![first];
            let mut next = 0;
            while next < group.len() {
                let near = |p: &Point| (p.0 - group[next].0).abs() + (p.1 - group[next].1).abs() == 1;
                let (more, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(near);
                group.extend(more);
                left = rest;
                next += 1;
            }
            groups.push(group);
        }
        groups
    }

    /// The rows of the way through this column: the first one, and past the last one.
    pub(super) fn way(&self, column: i64) -> Option<(i64, i64)> {
        let open = |y: &i64| matches!(self.at((column, *y)), '.' | 'd' | 'G');
        let first = (0..self.size().1).find(open)?;
        Some((first, (first..).find(|y| !open(y))?))
    }

    /// The block one starts or comes back at.
    pub(super) fn stand(&self) -> Point {
        let entry = self.way_in().map(|(_, y)| (4, y));
        self.find('P').or(entry).expect("a place to stand")
    }

    /// The middle of the way in, and of the way out, on their sides.
    pub(super) fn way_in(&self) -> Option<Point> {
        self.way(0).map(|(a, b)| (0, (a + b) / 2))
    }

    pub(super) fn way_out(&self) -> Point {
        let (a, b) = self.way(self.size().0 - 1).expect("a room has a way out");
        (self.size().0, (a + b) / 2)
    }
}
