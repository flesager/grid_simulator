// SPDX-License-Identifier: GPL-3.0-or-later
//! A room as it is drawn, in text.
//!
//! In a drawing one comes in from the left and leaves by the right. A character is a
//! block of 6 cells:
//!
//! - `%` the rock, `.` open ground, `#` plain wall, `m` a mirror, `~` a ditch (waves go
//!   over it, ships do not), `k` moss, that red burns, `n` the mouth of a burrow, in the
//!   rock, `u` one that every second pack comes out of;
//! - `w` a well of violet; `t` a trigger, `a` a gauge, `B` a thick one, `V` the mast of a small vane, `d` a
//!   door, `G` a door that any wave opens, `P` where the player starts or comes back, `h` a
//!   hull point to take, `b` a bomb, `s` a small moth that sits in the way, `z` one that
//!   sleeps there, `r` the iris of an eye, `f` a furnace, `+` the rails of a small train, a
//!   closed loop, `y` a vat, `j` the leaves of jaws, `l` a vine and `o` its root;
//! - `Q` a bird on its perch, `L` a shy lion, `T` a hut that turns its back, `e` a plate
//!   that changes colors, `x` a pad that waits for the stone of a crane, `H` the head of a
//!   hammer, `S` a stone that burns and hardens, `E` a listening post, `F` what a flock
//!   turns round;
//! - `v` water that runs, `O` a lock in rings;
//! - `p` a lamp, `I` an iron; `W` water that blue freezes, `K` ice, that red melts;
//! - `D` a heap of sand, that red melts to glass; `R` one of red dust and `U` one of blue dust, whose
//!   glass is a pane; `X` an old window of red glass, `Y` one of blue glass, that nothing changes;
//!   `Z` a heap that is not there, that waves and ships go through;
//! - `-` hollow ground, dry, that blue wets, `=` wet, that red dries; `:` a wire; `^` a rod, that calls the
//!   lightning, two blocks across; `_` an earth, that drinks it; `C` a horn it sounds; `J` a jar it
//!   fills with violet;
//! - `q` a step, that holds its door open while somebody stands on it, `g` half a mask, that only
//!   remembers for a moment;
//! - `|` a trunk or a hedge, `,` a log over a brook, `/` a mirror, that are only there when called; `@` a
//!   hollow tree, `!` the hook of a lantern one takes, `?` a tree that knocks;
//! - the leaves of the garden, that stop nobody: `1` `2` `3` `4` a loose tree, blue, green, yellow, red, `5` `6`
//!   `7` `8` a clipped one, a hedge; `&` an orange tree in its tub, that one takes along; `$` a cricket;
//! - `0` a hush, a patch of the Silence: it swallows a voice that is alone, then lets the other one by;
//! - `i` a lantern on the water, `c` a conch that plugs a hole in the rock;
//! - in the room before the boss, `N` the nest where one is whole again and, in the
//!   rock, `M` the medal of who waits behind.
//!
//! Then a line for what needs one, places being those of top left blocks:
//!
//! - `trigger COL ROW COLOR LOCK`, `door COL ROW LOCK`: as in `map_text`. A trigger that
//!   uncovers another one comes before it. Lock 1 is that of the way out, 9 that of a
//!   detour, 2 to 6 those of doors that hide a trigger, 7 that of what only serves the detour, 8 that of what opens nothing (a
//!   moth's lamps);
//! - `step COL ROW LOCK`: with lock 8, the brake of the train; `half COL ROW COLOR LOCK`: half a mask, a trigger;
//! - `knocker COL ROW TIMES LOCK`: how many times it knocks, and wants to hear back;
//! - `tub COL ROW COLOR`: its leaves, at first;
//! - `dark`: night in the wood, one only sees what is near and what waves touch;
//! - `lamps`: those of the fair burn there, and somebody does again what one did. With lamps on
//!   the floor, only while one of them does;
//! - `field`: a field of the survival mode, that nobody comes into nor leaves; its middle is `P`;
//! - `glass ROW`: the mirrors of that row are a great glass, and one's image is beyond it;
//! - `gauge COL ROW COLOR LOCK`: a trigger that leaks; `thick COL ROW LOCK`: a red one that
//!   only goes on under waves carried or gathered by ice;
//! - `vane COL ROW WAY COLOR LOCK`: the way its arrow points at first (`left`, `right`,
//!   `up`, `down`), and the trigger on its tail;
//! - `arrow COL ROW WAY`: a vane without a trigger, and `wagons COL ROW WAY COLORS` a train without
//!   any, a wagon for each color: iron, that leads lightning and that nothing stops;
//! - `eye COL ROW WAY LOCK`: the way it looks, and the lock it keeps shut;
//! - `furnace COL ROW WAY COLORS LOCK`: the way it spits, its balls in turn (`brb`);
//! - `train COL ROW WAY COLORS LOCK`: where its engine starts and the way it goes, its
//!   wagons from the tail;
//! - `vat COL ROW BLUE RED LOCK`: its marks, in tenths; `0 0` if it only spills;
//! - `lamp COL ROW NOW WANTED LOCK`: how it is, then how its door wants it, `r` if it burns, `b`
//!   if not; `iron COL ROW LOCK`;
//! - `jaws COL ROW COL ROW LOCK`: their two leaves, and the lock that holds them open;
//! - `vine COL ROW COL ROW COLOR LOCK`: what grows, then its root, and what burns it;
//! - `perch COL ROW WAY COLOR LOCK`, `shy COL ROW WAY COLOR LOCK`: as a vane;
//! - `exchanger COL ROW SIDE IN OUT`: a plate, the side it works on, what it takes and sends;
//! - `pad COL ROW LOCK`: a crane follows whoever is in a room that has some;
//! - `hut COL ROW WAY COLOR LOCK LEGS`: as a vane; it limps once the triggers of lock LEGS are on;
//! - `stone COL ROW LOCK`: those of a room do not burn together;
//! - `ear COL ROW LOCK`: a listening post, deaf once that lock is on;
//! - `flock COL ROW COLOR LOCK`: eight sparrows;
//! - `lantern COL ROW COLOR LOCK`: lit once that lock is on, or always with lock 8;
//! - `current COL ROW WAY`;
//! - `rings COL ROW COLORS LOCK`: a trigger in a trigger, the outer one first, a `fire` line for
//!   each, after those of the vanes;
//! - `conch COL ROW WAY`: the way it throws;
//! - `horn COL ROW COLOR`: a blue one rains, a red one dries;
//! - `hammer COL ROW COL ROW COLORS LOCK`: two heads, the first one down first, a color each;
//! - `song LOCK`: the rings of that lock sing their colors, and do not show them;
//! - `turn LOCK`: the triggers of that lock are lit in turn, in the order of their lines;
//! - `den LOCK`: enemies live there, and keep that lock shut;
//! - `fire COL ROW at COL ROW COLOR`: how to set each trigger off, in the same order, vanes
//!   last: the tests try it, and it is where the glimmer shows who is stuck to fire; `v` is let
//!   go after it was taken from the well; `fire spill` for one that only what a vat spills
//!   reaches, `fire throw` for what a conch throws, `fire bolt` for lightning. `after` at the end of the line: that alone
//!   does nothing, something else comes first, that the play of the room tells.

use super::made::box_around;
use super::{BLOCK, Box, LOCKS, NOTHING, Point, add};
use crate::arena::{SWEEPS, UNIT_RADIUS};
use crate::footprint::Side;
use crate::structure::Columns;
use crate::tuning::{SHOT_LEVELS, VIOLET, YELLOW};

/// What a line says after its word and the place of its block, each with a word more, or
/// two for a place and for marks.
#[derive(Clone, Copy)]
enum Field {
    /// The place of a second block, of that letter.
    To(char),
    Way,
    Color,
    /// Several, in one word.
    Colors,
    /// In tenths.
    Marks,
    Times,
    Lock,
    /// A second lock, that changes how it is.
    Legs,
}

/// The lines about a block: their word, its letter, what they say.
const LINES: &[(&str, char, &[Field])] = {
    use Field::{Color, Colors, Legs, Lock, Marks, Times, To, Way};
    &[
        ("trigger", 't', &[Color, Lock]),
        ("gauge", 'a', &[Color, Lock]),
        ("thick", 'B', &[Lock]),
        ("half", 'g', &[Color, Lock]),
        ("step", 'q', &[Lock]),
        ("tub", '&', &[Color]),
        ("vane", 'V', &[Way, Color, Lock]),
        ("arrow", 'V', &[Way]),
        ("perch", 'Q', &[Way, Color, Lock]),
        ("shy", 'L', &[Way, Color, Lock]),
        ("hut", 'T', &[Way, Color, Lock, Legs]),
        // The side it works on, what it takes in and sends out.
        ("exchanger", 'e', &[Way, Color, Color]),
        ("eye", 'r', &[Way, Lock]),
        ("furnace", 'f', &[Way, Colors, Lock]),
        // Their rails are drawn, not where they are.
        ("train", '+', &[Way, Colors, Lock]),
        ("wagons", '+', &[Way, Colors]),
        ("vat", 'y', &[Marks, Lock]),
        ("jaws", 'j', &[To('j'), Lock]),
        ("vine", 'l', &[To('o'), Color, Lock]),
        ("pad", 'x', &[Lock]),
        ("hammer", 'H', &[To('H'), Colors, Lock]),
        ("stone", 'S', &[Lock]),
        ("ear", 'E', &[Lock]),
        ("flock", 'F', &[Color, Lock]),
        ("lantern", 'i', &[Color, Lock]),
        ("aurora", 'A', &[Colors, Lock]),
        ("lamp", 'p', &[Color, Color, Lock]),
        ("iron", 'I', &[Lock]),
        ("current", 'v', &[Way]),
        // The outer one first.
        ("rings", 'O', &[Colors, Lock]),
        // The way it throws.
        ("conch", 'c', &[Way]),
        ("horn", 'C', &[Color]),
        ("knocker", '?', &[Times, Lock]),
        ("door", 'd', &[Lock]),
    ]
};

/// The letters that no line tells more about.
const PLAIN: &str = "%.#m~knuwGPhbszNMWKDRUXYZ-=:^_J|,/@!12345678$0";

/// What a line tells of a block: what it does not say is left empty.
#[derive(Clone, Debug)]
pub(super) struct Thing {
    pub(super) word: &'static str,
    pub(super) at: Point,
    /// The lock it is for, or that shuts it.
    pub(super) lock: usize,
    pub(super) colors: Vec<f32>,
    pub(super) marks: Columns,
    pub(super) times: u32,
    pub(super) legs: Option<usize>,
    to: Option<Point>,
    way: Option<Side>,
}

impl Thing {
    /// Its second block.
    pub(super) fn to(&self) -> Point {
        self.to.expect("a line with a second place")
    }

    /// The way it points, spits, looks or goes, as drawn.
    pub(super) fn way(&self) -> Side {
        self.way.expect("a line with a way")
    }

    pub(super) fn color(&self) -> f32 {
        self.colors[0]
    }

    /// Whether it is a vane, or a train, without a trigger.
    pub(super) fn is_bare(&self) -> bool {
        ["arrow", "wagons"].contains(&self.word)
    }
}

/// How to set a trigger off: from where, toward where (blocks), with which color.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fire {
    pub(super) from: Point,
    pub(super) at: Point,
    pub(super) color: f32,
    /// Something else has to be done before: the play of the room tells it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) is_after: bool,
}

/// The letters a line is about, and whether each is that of its second block.
fn letters_of(&(_, letter, fields): &(&str, char, &[Field])) -> impl Iterator<Item = (char, bool)> {
    let second = fields.iter().filter_map(|f| if let Field::To(c) = f { Some((*c, true)) } else { None });
    std::iter::once((letter, false)).chain(second)
}

/// A room, as its text says.
#[derive(Clone, Debug, Default)]
pub(super) struct Drawing {
    pub(super) grid: Vec<Vec<char>>,
    things: Vec<Thing>,
    pub(super) den: Option<usize>,
    /// The lock whose triggers are lit in turn.
    pub(super) turns: Option<usize>,
    /// Whether the lamps of the fair burn there.
    pub(super) lamps: bool,
    /// Whether it is night there.
    pub(super) dark: bool,
    /// Whether it is a field of the survival mode.
    pub(super) is_a_field: bool,
    /// The row of the great glass, that lies across it.
    pub(super) glass: Option<i64>,
    /// The lock in rings that sings its colors instead of showing them.
    pub(super) song: Option<usize>,
    /// How to set off each trigger, vanes last: none if a hand cannot.
    pub(super) fires: Vec<Option<Fire>>,
}

/// The words of a line, read one after the other.
struct Words<'a> {
    line: &'a str,
    left: std::str::SplitWhitespace<'a>,
}

impl<'a> Words<'a> {
    fn next(&mut self) -> &'a str {
        self.left.next().unwrap_or_else(|| panic!("a word more in: {}", self.line))
    }

    fn number(&mut self) -> i64 {
        self.next().parse().unwrap_or_else(|_| panic!("a number in: {}", self.line))
    }

    fn place(&mut self) -> Point {
        (self.number(), self.number())
    }

    fn lock(&mut self) -> usize {
        let lock = self.number() as usize;
        assert!((1..LOCKS).contains(&lock), "locks from 1 to 9 in: {}", self.line);
        lock
    }

    fn colors(&mut self) -> Vec<f32> {
        let color = |letter| match letter {
            'b' => SHOT_LEVELS[0],
            'g' => SHOT_LEVELS[1],
            'r' => SHOT_LEVELS[2],
            'v' => VIOLET,
            'y' => YELLOW,
            _ => panic!("a color in: {}", self.line),
        };
        self.left.next().unwrap_or_default().chars().map(color).collect()
    }

    fn color(&mut self) -> f32 {
        let colors = self.colors();
        assert_eq!(colors.len(), 1, "one color in: {}", self.line);
        colors[0]
    }

    fn way(&mut self) -> Side {
        match self.next() {
            "left" => Side::Left,
            "right" => Side::Right,
            "up" => Side::Top,
            "down" => Side::Bottom,
            _ => panic!("a side in: {}", self.line),
        }
    }

    fn thing(&mut self, word: &'static str, fields: &[Field]) -> Thing {
        let at = self.place();
        let mut thing =
            Thing { word, at, lock: 0, colors: Vec::new(), marks: [0.0; 2], times: 0, legs: None, to: None, way: None };
        for field in fields {
            match field {
                Field::To(_) => thing.to = Some(self.place()),
                Field::Way => thing.way = Some(self.way()),
                Field::Color => thing.colors.push(self.color()),
                Field::Colors => thing.colors = self.colors(),
                Field::Marks => thing.marks = [self.number(), self.number()].map(|tenths| tenths as f32 / 10.0),
                Field::Times => thing.times = self.number() as u32,
                Field::Lock => thing.lock = self.lock(),
                Field::Legs => thing.legs = Some(self.lock()),
            }
        }
        thing
    }
}

impl Drawing {
    /// Reads a drawing. They are part of the game: what is wrong with one is a bug.
    pub(super) fn read(text: &str) -> Self {
        let mut d = Self::default();
        for line in text.lines().filter(|l| !l.starts_with(';') && !l.is_empty()) {
            let mut words = Words { line, left: line.split_whitespace() };
            let word = words.next();
            if let Some(&(word, _, fields)) = LINES.iter().find(|l| l.0 == word) {
                d.things.push(words.thing(word, fields));
                continue;
            }
            match word {
                "den" => d.den = Some(words.lock()),
                "turn" => d.turns = Some(words.lock()),
                "lamps" => d.lamps = true,
                "dark" => d.dark = true,
                "field" => d.is_a_field = true,
                "glass" => d.glass = Some(words.number()),
                "song" => d.song = Some(words.lock()),
                "fire" if ["fire spill", "fire throw", "fire bolt"].contains(&line) => {
                    words.next();
                    d.fires.push(None);
                }
                "fire" => {
                    let from = words.place();
                    assert_eq!(words.next(), "at", "in: {line}");
                    let (at, color) = (words.place(), words.color());
                    let is_after = line.ends_with(" after") && words.next() == "after";
                    d.fires.push(Some(Fire { from, at, color, is_after }));
                }
                blocks => {
                    let known = |c| PLAIN.contains(c) || LINES.iter().any(|l| letters_of(l).any(|(k, _)| k == c));
                    assert!(blocks.chars().all(known), "a letter unknown in: {line}");
                    d.grid.push(blocks.chars().collect());
                }
            }
            assert!(words.left.next().is_none(), "a word too many in: {line}");
        }
        assert!(d.grid.iter().all(|row| row.len() == d.grid[0].len()), "uneven rows: {}", d.grid[0].len());
        d.check(text);
        d
    }

    /// The things that lines with one of these words tell about, in the order of the text.
    pub(super) fn things<'a>(&'a self, words: &'a [&str]) -> impl Iterator<Item = &'a Thing> {
        self.things.iter().filter(|t| words.contains(&t.word))
    }

    /// What a slip in a drawing would leave unseen: a line about nothing, a door that
    /// fills half of the way out...
    fn check(&self, text: &str) {
        let mut places: Vec<(char, Vec<Point>)> = vec![('G', self.find('G').into_iter().collect())];
        for line in LINES.iter().filter(|l| l.1 != '+') {
            for (letter, second) in letters_of(line) {
                let of = self.things(&[line.0]).map(|t| if second { t.to() } else { t.at }).collect::<Vec<_>>();
                match places.iter_mut().find(|p| p.0 == letter) {
                    Some(all) => all.1.extend(of),
                    None => places.push((letter, of)),
                }
            }
        }
        for (letter, places) in places {
            let groups = self.groups(letter);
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
        for letter in "12345678$0".chars() {
            for group in self.groups(letter) {
                let (x0, y0, x1, y1) = box_around(&group);
                assert!((x1 - x0) * (y1 - y0) == group.len() as i64, "`{letter}` is no rectangle in:\n{text}");
            }
        }
        let opens = self.den.is_none() || self.find('n').is_some();
        assert!(opens, "those who live there have no burrow in:\n{text}");
        let (x, _) = self.size();
        let out = self.way(x - 1).map(|(top, _)| (x - 1, top));
        assert_eq!(out.is_none(), self.is_a_field, "a room has a way out, a field has none:\n{text}");
        let shut = out.is_some_and(|at| self.at(at) == 'd');
        let opened = self.things(&["door"]).any(|d| Some(d.at) == out && d.lock == 1);
        assert!(!shut || opened, "the way out has lock 1 in:\n{text}");
        let rings = self.things(&["rings"]).map(|r| r.colors.len()).sum::<usize>();
        let shot = self.things(&["trigger", "gauge", "thick", "half", "vane"]).count() + rings;
        assert_eq!(self.fires.len(), shot, "a shot for each trigger in:\n{text}");
        let in_turn = |lock| self.things(&["trigger"]).filter(|t| t.lock == lock).count();
        assert!(self.turns.is_none_or(|l| in_turn(l) > 1), "what is lit in turn is several in:\n{text}");
        let closed = self.things(&["train", "wagons"]).all(|t| self.rails(t.at, t.way()).is_some());
        assert!(closed, "rails that do not close in:\n{text}");
        // What only watches a lock: nothing holds it, and it would be on from the start.
        let lit = self.things(&["lantern", "aurora"]).map(|l| l.lock).filter(|&l| l != NOTHING);
        let watched =
            self.things(&["ear", "jaws"]).map(|t| t.lock).chain(lit).chain(self.things.iter().filter_map(|t| t.legs));
        let watches =
            |t: &&Thing| ["ear", "jaws", "door", "furnace", "train", "vat", "lantern", "aurora"].contains(&t.word);
        let held = |lock: usize| self.den == Some(lock) || self.things.iter().any(|t| t.lock == lock && !watches(&t));
        assert!(watched.into_iter().all(held), "a lock that nothing holds in:\n{text}");
        // A vane sweeps the ground round its mast: one never comes back there.
        let (x, y) = self.stand();
        let far = |p: Point| (((p.0 - x) * BLOCK as i64) as f32).hypot(((p.1 - y) * BLOCK as i64) as f32);
        let mut masts = self.things(&["vane", "arrow", "perch", "shy", "hut"]).map(|v| v.at);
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
