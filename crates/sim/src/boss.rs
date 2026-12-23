// SPDX-License-Identifier: GPL-3.0-or-later
//! Bosses: large monsters made of several structures that move as one. Their
//! shapes are the drawings of `art/monsters`, cut into parts: limbs and a
//! core that break to their color, and armor that reflects. Some of the
//! armor, the plate, shuts the core in until the limbs are broken; the core
//! broken, the boss is beaten. The arena moves them (`arena::bosses`); this
//! is what they are made of.

use std::collections::{BTreeMap, VecDeque};

use crate::footprint::{Footprint, Side};
use crate::structure::{Rect, Structure};
use crate::tuning::{
    AMMOUT_BELLY, AMMOUT_JAWS, AMMOUT_MANE, BALLS_REST, BOSS_REST, BOSS_STRENGTH, EAGLE_ARMS, EAGLE_BODY, EAGLE_GLIDES,
    EAGLE_TIPS, NET_BAG, NET_FLOATS, NET_RESTS, NET_WINGS, SHOT_LEVELS, VIOLET,
};

/// The bosses there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    /// The crab of Lerna: two blue claws, then its green back.
    Carcinos,
    /// The bull of the bestiaries: it flees, and fires behind it. Two blue
    /// haunches, then its green rump. Its front, here, is its rear.
    Bonnacon,
    /// The Devourer of the Egyptian scales: green jaws and a red mane, to be
    /// hurt evenly, then its blue belly, from behind.
    Ammout,
    /// The lost fishing net that goes on fishing: its red bag is open to who
    /// dares into its mouth, between two green wings that shut as long as
    /// their blue floats hold them.
    GhostNet,
    /// The eagle whose wings make the wind: bone in front, feathers behind,
    /// blue at the tips of its wings, green on its arms, its body red.
    Eagle,
}

/// What a boss is drawn from.
struct Blueprint {
    /// Its shape as text, front downward (see art/monsters/README.md).
    shape: &'static str,
    /// What its cells are for: the first piece that fits. Other white cells
    /// (`#`) are armor.
    pieces: Vec<Piece>,
    /// A plate that is not drawn, this many cells thick: all around where the
    /// core is open or next to a limb, which may break first.
    plate_around: Option<usize>,
    /// How strong its parts are, next to breakable blocks of their size, by
    /// letter.
    strength: fn(char) -> f32,
    /// Holes too small for a wave are filled, and only drawn.
    fill_holes: bool,
}

/// Some of the cells of a drawing.
struct Piece {
    /// What it is of the boss: pieces of one name and one role make one part.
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
}

impl Piece {
    const fn new(name: &'static str, letter: char, within: Rect, role: Role) -> Self {
        Self { name, letter, within, role, apart: false, hangs_on: None }
    }

    const fn apart(self) -> Self {
        Self { apart: true, ..self }
    }

    const fn hanging_on(self, limb: &'static str) -> Self {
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
    pub(crate) structure: Structure,
}

/// All of a drawing.
const ALL: Rect = (0, 0, usize::MAX, usize::MAX);

impl BossKind {
    fn blueprint(self) -> Blueprint {
        use Role::{Armor, Core, Limb, Plate};
        let piece = Piece::new;
        let fill_holes = matches!(self, BossKind::GhostNet | BossKind::Eagle);
        let (shape, pieces, plate_around, strength): (_, Vec<Piece>, _, fn(char) -> f32) =
            match self {
                BossKind::Carcinos => (
                    include_str!("../../../art/monsters/boss-carcinos/shape.txt"),
                    vec![
                        piece("claw", 'b', ALL, Limb).apart(),
                        piece("back", 'g', ALL, Core),
                        // The front edge of the shell between the arms, and the
                        // eyes.
                        piece("plate", '#', (42, 36, 84, 72), Plate),
                    ],
                    None,
                    |_| BOSS_STRENGTH,
                ),
                BossKind::Bonnacon => (
                    include_str!("../../../art/monsters/boss-bonnacon/shape.txt"),
                    vec![piece("haunch", 'b', ALL, Limb).apart(), piece("rump", 'g', ALL, Core)],
                    Some(3),
                    |_| BOSS_STRENGTH,
                ),
                BossKind::Ammout => (
                    include_str!("../../../art/monsters/boss-ammout/shape.txt"),
                    vec![
                        piece(ammout::JAWS, 'g', ALL, Limb),
                        piece(ammout::MANE, 'r', ALL, Limb),
                        piece("belly", 'b', ALL, Core),
                        // The ribs, drawn on the belly.
                        piece("belly", '#', (26, 7, 54, 27), Core),
                        // The back of the rump.
                        piece("plate", '#', (22, 0, 58, 12), Plate),
                        // The eyes and the teeth go with the jaws, the front legs
                        // with the mane.
                        piece("teeth", '#', (26, 44, 54, 113), Armor).hanging_on(ammout::JAWS),
                        piece("front legs", '#', (0, 44, 80, 113), Armor).hanging_on(ammout::MANE),
                    ],
                    None,
                    |letter| match letter {
                        'g' => AMMOUT_JAWS,
                        'r' => AMMOUT_MANE,
                        _ => AMMOUT_BELLY,
                    },
                ),
                BossKind::GhostNet => {
                    let mut pieces = vec![piece("bag", 'r', ALL, Core)];
                    for (k, side) in ghost_net::SIDES.iter().enumerate() {
                        let half = [(0, 0, 63, 108), (63, 0, 126, 108)][k];
                        // The steel doors, and the ropes along the mouth: not the
                        // net around the bag.
                        let outer = [(0, 0, 30, 108), (96, 0, 126, 108)][k];
                        let inner = [(30, 38, 47, 108), (79, 38, 96, 108)][k];
                        pieces.extend([
                            piece(side.wing, 'g', half, Limb),
                            piece(side.floats, 'b', half, Limb).apart().hanging_on(side.wing),
                            piece(side.ropes, '#', outer, Armor).hanging_on(side.wing),
                            piece(side.ropes, '#', inner, Armor).hanging_on(side.wing),
                        ]);
                    }
                    (include_str!("../../../art/monsters/boss-filet-fantome/shape.txt"), pieces, None, |letter| {
                        match letter {
                            'b' => NET_FLOATS,
                            'g' => NET_WINGS,
                            _ => NET_BAG,
                        }
                    })
                }
                BossKind::Eagle => {
                    let halves = [(0, 0, 65, 98), (65, 0, 130, 98)];
                    let mut pieces = vec![piece("body", 'r', ALL, Core), piece(eagle::BONE, '#', ALL, Armor)];
                    pieces.extend([0, 1].map(|k| piece(eagle::TIPS[k], 'b', halves[k], Limb)));
                    pieces.extend([0, 1].map(|k| piece(eagle::ARMS[k], 'g', halves[k], Limb)));
                    (include_str!("../../../art/monsters/boss-aigle-du-ciel/shape.txt"), pieces, None, |letter| {
                        match letter {
                            'b' => EAGLE_TIPS,
                            'g' => EAGLE_ARMS,
                            _ => EAGLE_BODY,
                        }
                    })
                }
            };
        Blueprint { shape, pieces, plate_around, strength, fill_holes }
    }

    /// Its name, as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Carcinos => "CARCINOS",
            BossKind::Bonnacon => "THE BONNACON",
            BossKind::Ammout => "AMMOUT",
            BossKind::GhostNet => "THE GHOST NET",
            BossKind::Eagle => "THE EAGLE",
        }
    }

    /// What it does as the fight begins, at `tick`.
    pub(crate) fn first_act(self, tick: u64) -> Act {
        let next = tick + BOSS_REST;
        match self {
            BossKind::Carcinos => Act::Carcinos(carcinos::Act::Following { next }),
            BossKind::Bonnacon => Act::Bonnacon(bonnacon::Act::Fleeing { next: tick + BALLS_REST }),
            BossKind::Ammout => Act::Ammout(ammout::Act::Stalking { next }),
            BossKind::GhostNet => Act::GhostNet(ghost_net::Act::Drifting { fires: tick + NET_RESTS, shuts: tick }),
            // First it shows its back.
            BossKind::Eagle => Act::Eagle(eagle::Act::Gliding { legs: 2, until: tick + EAGLE_GLIDES }),
        }
    }

    /// What it has in mind as the fight begins.
    pub(crate) fn first_memory(self) -> Memory {
        match self {
            BossKind::Carcinos | BossKind::Bonnacon | BossKind::Eagle => Memory::Nothing,
            BossKind::Ammout => Memory::AloneSince(None),
            BossKind::GhostNet => Memory::Shut([0; 2]),
        }
    }

    /// Its size facing this way (width, height), in cells.
    pub fn size(self, facing: Side) -> (usize, usize) {
        let rows = self.rows();
        let (w, h) = (rows[0].len(), rows.len());
        if matches!(facing, Side::Top | Side::Bottom) { (w, h) } else { (h, w) }
    }

    /// The rows of its drawing, its plate added (`PLATE`) if it is not drawn;
    /// a margin around for it then.
    fn rows(self) -> Vec<String> {
        let blueprint = self.blueprint();
        let drawn = rows(blueprint.shape);
        if blueprint.fill_holes {
            return filled(&drawn);
        }
        let Some(thick) = blueprint.plate_around else { return drawn.into_iter().map(str::to_owned).collect() };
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

    /// Its parts, its box starting at `at`, facing that way: in the same
    /// order whatever the way.
    pub(crate) fn parts(self, at: (usize, usize), facing: Side) -> Vec<Cut> {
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
            let same = |p: &&Piece| (p.role, p.name) == (piece.role, piece.name);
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
                Role::Armor | Role::Plate => Structure::scenery_shaped(corner, shape),
            };
            let Piece { role, name, hangs_on, .. } = *piece;
            parts.push(Cut { role, name, hangs_on, structure: structure.of_a_boss(marks) });
        }
        parts
    }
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

/// The wavelength a color's letter stands for, in the drawings.
pub(crate) fn color_of(letter: char) -> Option<f32> {
    match letter {
        'b' => Some(SHOT_LEVELS[0]),
        'g' => Some(SHOT_LEVELS[1]),
        'r' => Some(SHOT_LEVELS[2]),
        'v' => Some(VIOLET),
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

/// A cell of a plate that is not drawn.
const PLATE: char = '=';

/// The rows of a drawing: its lines but for the comments (`;`).
fn rows(shape: &str) -> Vec<&str> {
    shape.lines().filter(|l| !l.is_empty() && !l.starts_with(';')).collect()
}

/// A drawing whose holes, the empty cells nothing outside of it reaches, are
/// dark details (`o`).
fn filled(drawn: &[&str]) -> Vec<String> {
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

/// What a part of a boss is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Reflects, never breaks.
    Armor,
    /// Armor that shuts the core in, and falls once the limbs are broken.
    Plate,
    /// Breaks to its color.
    Limb,
    /// Breaks to its color; then the boss is beaten.
    Core,
}

/// A part of a boss on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Part {
    pub(crate) role: Role,
    pub(crate) name: &'static str,
    /// The limb it falls with, by name.
    pub(crate) hangs_on: Option<&'static str>,
    /// Its number among the structures.
    pub(crate) number: usize,
}

/// What a boss keeps in mind through a fight, besides what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Memory {
    Nothing,
    /// Since when one limb of Ammout is broken and not the other.
    AloneSince(Option<u64>),
    /// How far each wing of the Ghost Net is shut, in steps: from 0, open, to
    /// `ghost_net::SHUT`.
    Shut([u32; 2]),
}

impl Memory {
    /// The boss just turned: its parts are where they are drawn.
    pub(crate) fn turned(&mut self) {
        if let Memory::Shut(shut) = self {
            *shut = [0; 2];
        }
    }
}

/// Whether a boss fights, and what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Nobody in its room: it waits.
    Asleep,
    Fighting(Act),
    /// Its core is broken.
    Beaten,
}

/// What a boss that fights is doing: each has its own ways.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Carcinos(carcinos::Act),
    Bonnacon(bonnacon::Act),
    Ammout(ammout::Act),
    GhostNet(ghost_net::Act),
    Eagle(eagle::Act),
}

pub mod carcinos {
    use crate::footprint::Side;

    /// What the crab is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Goes sideways, facing the player, until `next`, the tick it can
        /// strike again from.
        Following { next: u64 },
        /// The walls keep it from lining up with the player, in a corner in
        /// front of it: turns to this side to get at them, until tick
        /// `until`.
        Turning { side: Side, until: u64 },
        /// About to strike with this part (its number among the
        /// structures), at tick `at`: it shows.
        Warning { at: u64, part: usize },
        /// Strikes: rushes forward, `left` cells to go, `gone` behind it.
        Striking { left: u32, gone: u32 },
        /// Goes back where it struck from, `left` cells to go.
        Retreating { left: u32 },
    }
}

pub mod bonnacon {
    /// What the bull that runs away is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Keeps away from the player, its rump to them, until tick `next`:
        /// then it fires.
        Fleeing { next: u64 },
        /// About to fire, at tick `at`: it shows.
        Warning { at: u64 },
    }
}

pub mod ammout {
    use crate::footprint::Side;

    /// Her limbs, by name.
    pub(crate) const JAWS: &str = "jaws";
    pub(crate) const MANE: &str = "mane";

    /// What the Devourer is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Walks to the player until `next`, the tick she can charge again
        /// from.
        Stalking { next: u64 },
        /// Comes from another side, as the crab does.
        Turning { side: Side, until: u64 },
        /// About to charge, at tick `at`: it shows.
        Warning { at: u64 },
        /// Charges straight on, `left` cells at most.
        Charging { left: u32 },
        /// Stunned by a wall, until this tick.
        Stunned { until: u64 },
        /// Steps back from it, `left` cells to go.
        Backing { left: u32 },
    }
}

pub mod ghost_net {
    use crate::footprint::Side;

    /// What the net is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Drifts to the player, mouth first. It can spit from tick `fires`,
        /// and shut its mouth from tick `shuts`.
        Drifting { fires: u64, shuts: u64 },
        /// About to spit, at tick `at`: its bag shows it.
        Warning { at: u64, shuts: u64 },
        /// Comes from another side, as the crab does.
        Turning { side: Side, until: u64 },
        /// The player is in its mouth, which shuts from tick `at`: its wings
        /// show it.
        Luring { at: u64 },
        /// Its wings shut on the player.
        Shutting,
        /// The player got out in time: it stays shut, and still, until this tick,
        /// then spits.
        Missed { until: u64 },
        /// It lost a wing: it whirls, turning to `to`, then spits all around at
        /// tick `at`; it `shows` when about to.
        Whirling { at: u64, to: Side, shows: bool },
    }

    /// One half of the net: the names of its parts. Its floats and its ropes
    /// fall with its wing.
    pub(crate) struct Half {
        pub(crate) wing: &'static str,
        pub(crate) floats: &'static str,
        pub(crate) ropes: &'static str,
    }

    pub(crate) const SIDES: [Half; 2] = [
        Half { wing: "left wing", floats: "left floats", ropes: "left ropes" },
        Half { wing: "right wing", floats: "right floats", ropes: "right ropes" },
    ];

    /// The size of its drawing.
    pub(crate) const SIZE: (usize, usize) = (126, 108);

    /// The steps from a mouth open to one shut: cells the tips of the wings go;
    /// and to one half shut, which lets little through.
    pub(crate) const SHUT: u32 = 33;
    pub(crate) const HALF_SHUT: u32 = 24;
    /// The rows of the drawing where the wings are hinged, and where their tips
    /// are.
    const HINGE: usize = 42;
    const TIPS: usize = 100;
    /// The middle column of the drawing, and half the width of the mouth at
    /// its back; it widens from there on by so much a row.
    const MIDDLE: f32 = 63.0;
    const HALF_MOUTH: f32 = 17.0;
    const WIDENS: f32 = 0.31;

    /// How far toward the middle a cell of a wing at this row of the drawing
    /// is, the wings shut by so many steps.
    pub(crate) fn shift(row: usize, shut: u32) -> usize {
        (row.saturating_sub(HINGE) * shut as usize + (TIPS - HINGE) / 2) / (TIPS - HINGE)
    }

    /// Whether a point of the drawing is in the mouth, between the wings.
    pub(crate) fn is_in_the_mouth((x, y): (f32, f32)) -> bool {
        let far = y - HINGE as f32;
        (0.0..(TIPS - HINGE) as f32).contains(&far) && (x - MIDDLE).abs() < HALF_MOUTH + WIDENS * far
    }

    /// Whether a point of the drawing is in the mouth or before it, no farther
    /// from its tips than `reach`.
    pub(crate) fn is_before_the_mouth((x, y): (f32, f32), reach: f32) -> bool {
        (HINGE as f32..TIPS as f32 + reach).contains(&y) && (x - MIDDLE).abs() < MIDDLE
    }

    /// Whether a point of the drawing is against the tip of a wing, no farther
    /// than `near`: before the net, but not before its mouth.
    pub(crate) fn is_against_a_tip((x, y): (f32, f32), near: f32) -> bool {
        let aside = (x - MIDDLE).abs();
        (TIPS as f32..SIZE.1 as f32 + near).contains(&y) && (HALF_MOUTH * 1.5..MIDDLE + near).contains(&aside)
    }

    /// Whether a point of the drawing is past the tips of the wings, however
    /// near: in front of the net, not in its mouth.
    pub(crate) fn is_past_the_tips((x, y): (f32, f32)) -> bool {
        y >= TIPS as f32 && (x - MIDDLE).abs() < MIDDLE
    }
}

pub mod eagle {
    use crate::footprint::Side;

    /// What the eagle is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Glides round the room, its back to who follows it: so many walls to
        /// go to, until this tick at most.
        Gliding { legs: u32, until: u64 },
        /// Stops and turns to the player, or gives up at tick `until`.
        Facing { until: u64 },
        /// About to beat its wings, at tick `at`: its bones show it.
        Warning { at: u64 },
        /// Beats its wings until this tick: a gust, and feathers in it.
        Beating { until: u64 },
        /// Its feathers gone, on the ground: it can peck from tick `next`.
        Fallen { next: u64 },
        /// A wall holds it on the ground: comes from another side, as the crab
        /// does.
        Rounding { side: Side, until: u64 },
        /// About to peck, at tick `at`: it shows.
        Aiming { at: u64 },
        /// Pecks: rushes forward, `left` cells to go, `gone` behind it.
        Pecking { left: u32, gone: u32 },
        /// Draws back, `left` cells to go.
        Drawing { left: u32 },
    }

    /// Its parts, by name, those on the left of the drawing first.
    pub(crate) const BONE: &str = "bone";
    pub(crate) const TIPS: [&str; 2] = ["left tip", "right tip"];
    pub(crate) const ARMS: [&str; 2] = ["left arm", "right arm"];
}

/// What of a boss shows that it is about to act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// This part (its number among the structures).
    Part(usize),
    /// Its plate, or its core once the plate has fallen.
    Outermost,
    /// Its limbs, or its armor once they are broken.
    Limbs,
}

/// A boss on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub(crate) kind: BossKind,
    pub(crate) facing: Side,
    pub(crate) parts: Vec<Part>,
    pub(crate) mood: Mood,
    /// Where the box of its whole drawing starts, broken parts included.
    pub(crate) corner: (usize, usize),
    /// Fraction of a cell it moved since its last step.
    pub(crate) travel: f32,
    /// Ticks the player has not been in front of it, in a row.
    pub(crate) flanked: u32,
    /// The tick it can turn again from.
    pub(crate) turns_from: u64,
    pub(crate) memory: Memory,
}

impl Boss {
    pub fn kind(&self) -> BossKind {
        self.kind
    }

    /// The side its front is on.
    pub fn facing(&self) -> Side {
        self.facing
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// The part that shows it is about to strike or fire, if it is.
    pub fn warning_part(&self) -> Option<Warning> {
        match self.mood {
            Mood::Fighting(Act::Carcinos(carcinos::Act::Warning { part, .. })) => Some(Warning::Part(part)),
            Mood::Fighting(Act::Bonnacon(bonnacon::Act::Warning { .. })) => Some(Warning::Outermost),
            Mood::Fighting(Act::Ammout(ammout::Act::Warning { .. })) => Some(Warning::Limbs),
            Mood::Fighting(Act::GhostNet(act)) => match act {
                ghost_net::Act::Warning { .. } | ghost_net::Act::Whirling { shows: true, .. } => {
                    Some(Warning::Outermost)
                }
                ghost_net::Act::Luring { .. } | ghost_net::Act::Shutting => Some(Warning::Limbs),
                _ => None,
            },
            Mood::Fighting(Act::Eagle(eagle::Act::Warning { .. } | eagle::Act::Aiming { .. })) => {
                self.named(eagle::BONE).next().map(Warning::Part)
            }
            _ => None,
        }
    }

    /// Whether it is rushing at the player.
    pub(crate) fn is_striking(&self) -> bool {
        use {ammout::Act::Charging, carcinos::Act::Striking, eagle::Act::Pecking};
        matches!(
            self.mood,
            Mood::Fighting(Act::Carcinos(Striking { .. }) | Act::Ammout(Charging { .. }) | Act::Eagle(Pecking { .. }))
        )
    }

    /// Whether it beats its wings.
    pub(crate) fn is_beating(&self) -> bool {
        matches!(self.mood, Mood::Fighting(Act::Eagle(eagle::Act::Beating { .. })))
    }

    /// Whether it cannot do anything for a while.
    pub fn is_stunned(&self) -> bool {
        matches!(self.mood, Mood::Fighting(Act::Ammout(ammout::Act::Stunned { .. })))
    }

    pub fn is_beaten(&self) -> bool {
        self.mood == Mood::Beaten
    }

    /// Whether the fight is on.
    pub fn is_awake(&self) -> bool {
        !matches!(self.mood, Mood::Asleep | Mood::Beaten)
    }

    /// All its parts, by number among the structures.
    pub fn every_part(&self) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().map(|p| p.number)
    }

    /// Its parts of this role, by number among the structures.
    pub fn parts(&self, role: Role) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.role == role).map(|p| p.number)
    }

    /// Its parts of this name, by number among the structures.
    pub(crate) fn named(&self, name: &'static str) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.name == name).map(|p| p.number)
    }

    /// What falls with this limb, by number among the structures.
    pub(crate) fn hanging_on(&self, limb: &'static str) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.hangs_on == Some(limb)).map(|p| p.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those with two limbs, a core and a plate.
    const KINDS: [BossKind; 3] = [BossKind::Carcinos, BossKind::Bonnacon, BossKind::Ammout];

    #[test]
    fn a_boss_is_cut_into_two_limbs_a_core_a_plate_and_its_armor() {
        let sides = [Side::Bottom, Side::Top, Side::Left, Side::Right];
        for (kind, facing) in KINDS.into_iter().flat_map(|k| sides.map(|s| (k, s))) {
            let parts = kind.parts((10, 20), facing);
            let count = |role| parts.iter().filter(|p| p.role == role).count();
            assert_eq!((count(Role::Limb), count(Role::Core), count(Role::Plate)), (2, 1, 1), "{kind:?}, {facing:?}");
            // As many cells as the drawing, all in its box, none twice.
            let mut cells: Vec<_> = parts.iter().flat_map(|p| p.structure.cells()).collect();
            let drawn = kind.rows().concat().chars().filter(|&c| c != '.').count();
            assert_eq!(cells.len(), drawn);
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), drawn, "cells in two parts");
            let (w, h) = kind.size(facing);
            assert!(cells.iter().all(|&(x, y)| (10..10 + w).contains(&x) && (20..20 + h).contains(&y)));
        }
    }

    #[test]
    fn the_eagle_is_a_body_four_groups_of_feathers_and_its_bones() {
        let parts = BossKind::Eagle.parts((0, 0), Side::Bottom);
        let count = |name| parts.iter().filter(|p| p.name == name).count();
        let names = ["body", eagle::BONE, eagle::TIPS[0], eagle::TIPS[1], eagle::ARMS[0], eagle::ARMS[1]];
        assert_eq!((names.map(count), parts.len()), ([1; 6], 6));
    }

    #[test]
    fn what_hangs_on_a_limb_hangs_on_one_that_exists() {
        for kind in [BossKind::Carcinos, BossKind::Bonnacon, BossKind::Ammout, BossKind::GhostNet, BossKind::Eagle] {
            let parts = kind.parts((0, 0), Side::Bottom);
            for limb in parts.iter().filter_map(|p| p.hangs_on) {
                assert!(parts.iter().any(|p| p.role == Role::Limb && p.name == limb), "{kind:?}: no {limb}");
            }
        }
    }

    #[test]
    fn the_net_is_a_bag_two_wings_and_their_six_floats() {
        let kind = BossKind::GhostNet;
        assert_eq!(kind.size(Side::Bottom), ghost_net::SIZE);
        for facing in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
            let parts = kind.parts((0, 0), facing);
            let count = |name| parts.iter().filter(|p| p.name == name).count();
            let names = ["bag", "left wing", "right wing", "left floats", "right floats"];
            assert_eq!(names.map(count), [1, 1, 1, 3, 3], "{facing:?}");
            // Whatever cell it is, it comes back to its place in the drawing.
            for (x, y) in parts.iter().flat_map(|p| p.structure.cells()) {
                let there = drawn((x, y), ghost_net::SIZE, facing);
                assert_eq!(turned(there, ghost_net::SIZE, facing), (x, y));
            }
        }
        // Its wings torn off, what is left holds together.
        let left: Vec<_> = kind.parts((0, 0), Side::Bottom).into_iter().collect();
        let left = left.iter().filter(|p| p.role != Role::Limb && p.hangs_on.is_none());
        let mut cells: std::collections::BTreeSet<_> = left.flat_map(|p| p.structure.cells()).collect();
        let mut todo = vec![*cells.iter().next().unwrap()];
        while let Some((x, y)) = todo.pop() {
            if cells.remove(&(x, y)) {
                todo.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
            }
        }
        assert!(cells.is_empty(), "left in the air: {cells:?}");
    }

    #[test]
    fn the_core_is_shut_in_until_the_plate_falls() {
        // From the outside, no way to a cell next to the core, armor and
        // plate standing, even with its limbs broken; there is one without
        // the plate.
        for (kind, (plate, open)) in KINDS.into_iter().flat_map(|k| [(true, false), (false, true)].map(|p| (k, p))) {
            let parts = kind.parts((1, 1), Side::Bottom);
            let (w, h) = kind.size(Side::Bottom);
            let (w, h) = (w + 2, h + 2);
            let mut wall = vec![false; w * h];
            let gone = |p: &Cut| p.role == Role::Limb || p.hangs_on.is_some() || (p.role == Role::Plate && !plate);
            let standing = parts.iter().filter(|p| !gone(p));
            standing.flat_map(|p| p.structure.cells()).for_each(|(x, y)| wall[y * w + x] = true);
            let core: Vec<_> = parts.iter().find(|p| p.role == Role::Core).unwrap().structure.cells().collect();
            let mut seen = vec![false; w * h];
            let mut todo = vec![(0usize, 0usize)];
            let mut reached = false;
            while let Some((x, y)) = todo.pop() {
                if seen[y * w + x] {
                    continue;
                }
                seen[y * w + x] = true;
                for (nx, ny) in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
                    if nx < w && ny < h {
                        reached |= core.contains(&(nx, ny));
                        if !wall[ny * w + nx] {
                            todo.push((nx, ny));
                        }
                    }
                }
            }
            assert_eq!(reached, open, "{kind:?}, with the plate: {plate}");
        }
    }

    #[test]
    fn a_boss_turns_without_changing_hands() {
        // Seen from behind it, the claw listed first is always on the same
        // side.
        let hand = |facing| {
            let parts = BossKind::Carcinos.parts((200, 200), facing);
            let claws: Vec<_> = parts.iter().filter(|p| p.role == Role::Limb).map(|p| p.structure.center()).collect();
            let (dx, dy) = (claws[0].0 - claws[1].0, claws[0].1 - claws[1].1);
            let (out_x, out_y) = crate::structure::outward(facing);
            (dx * out_y - dy * out_x).signum()
        };
        let hands = [Side::Bottom, Side::Top, Side::Left, Side::Right].map(hand);
        assert!(hands.iter().all(|&h| h == hands[0]), "{hands:?}");
    }
}
