// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snowman, level 37: three balls of snow in the middle of a moat, and a face drawn by a child
//! who was cross. Children of snow bring back what breaks, over three bridges of ice: red cuts
//! them. His largest ball gone, he hops off his isle, and nobody mends him any more.

use super::{Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece};
use crate::footprint::Side;
use crate::structure::Rect;

const QUARTERS: [&str; 4] = ["back left", "back right", "front left", "front right"];
const HALVES: [&str; 2] = ["left half", "right half"];
const HEAD: &str = "head";
const LARGEST: &[&str] = &QUARTERS;
const SMALLER: &[&str] = &[HALVES[0], HALVES[1], HEAD];

/// The same parts, on either of his drawings: how wide it is, and where the quarters, the carrot
/// and the snow between two of them are.
fn pieces(wide: usize, quarters: [Rect; 4], carrot: Rect, snow: [Rect; 2], twigs: [Rect; 2]) -> Vec<Piece> {
    let half = wide / 2;
    vec![
        Piece::new(QUARTERS[0], 'r', quarters[0], Role::Limb),
        Piece::new(QUARTERS[1], 'r', quarters[1], Role::Limb),
        Piece::new(QUARTERS[2], 'r', quarters[2], Role::Limb),
        Piece::new(QUARTERS[3], 'r', quarters[3], Role::Limb),
        Piece::new(HALVES[0], 'g', (0, 0, half, 92), Role::Limb),
        Piece::new(HALVES[1], 'g', ALL, Role::Limb),
        Piece::new(HEAD, 'b', ALL, Role::Core),
        Piece::new("carrot", '#', carrot, Role::Armor).hanging_on(HEAD),
        Piece::new("back snow", '#', snow[0], Role::Armor).hanging_on(QUARTERS[0]),
        Piece::new("front snow", '#', snow[1], Role::Armor).hanging_on(QUARTERS[2]),
        Piece::new("left twig", '#', twigs[0], Role::Armor).hanging_on(HALVES[0]),
        Piece::new("right twig", '#', twigs[1], Role::Armor).hanging_on(HALVES[1]),
        Piece::new("snow", '#', ALL, Role::Armor).hanging_on(HALVES[0]),
    ]
}

fn strength(letter: char) -> f32 {
    match letter {
        'r' => 5.5,
        'g' => 8.0,
        _ => 12.0,
    }
}

pub(crate) static SNOWMAN: Recipe = Recipe {
    name: "THE SNOWMAN",
    epithet: "his children mend him",
    blueprint: || {
        let quarters = [(0, 0, 52, 46), (52, 0, 105, 46), (0, 46, 52, 92), ALL];
        let twigs = [(0, 30, 30, 60), (75, 30, 105, 60)];
        let pieces = pieces(105, quarters, (40, 36, 65, 58), [(46, 0, 59, 9), (46, 82, 59, 92)], twigs);
        let shape = include_str!("../../../../../art/monsters/boss-snowman/shape.txt");
        Blueprint { in_order: true, pivots: vec![(52.5, 45.5)], ..Blueprint::new(shape, pieces, strength) }
    },
    second: Some(&HIGH),
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[THROWS, WAITS] },
        Stage { standing: 4, pace: 1.0, steps: &[THROWS, WAITS, THROWS, BLOWS] },
        // Off his isle.
        Stage { standing: 0, pace: 1.0, steps: &[STOOPS, HOPS, LANDED, THROWS] },
    ],
    drawn: Some(Side::Bottom),
    room: RoomOf { waters: MOAT, heaps: HEAPS, ..NO_SHELTER },
    rule: Some(mended),
    ..PLAIN
};

/// Two balls high: the quarters are gone by then, a cell of each is in a corner of the drawing.
static HIGH: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || {
        let quarters = [(0, 0, 1, 1), (74, 0, 75, 1), (0, 60, 1, 61), (74, 60, 75, 61)];
        let twigs = [(0, 15, 15, 45), (60, 15, 75, 45)];
        let pieces = pieces(75, quarters, (25, 21, 50, 43), [(2, 0, 3, 1), (2, 60, 3, 61)], twigs);
        let shape = include_str!("../../../../../art/monsters/boss-snowman/shape-high.txt");
        Blueprint {
            in_order: true,
            reads: with_the_quarters,
            pivots: vec![(37.5, 30.5)],
            ..Blueprint::new(shape, pieces, strength)
        }
    },
    ..PLAIN
};

fn with_the_quarters(high: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((high[0].len(), high.len()));
    all.lay(high, (0, 0), (0, 0));
    for y in [0, 60] {
        for (x, letter) in [(0, b'r'), (74, b'r'), (2, b'#')] {
            all.fill((x, y), (1, 1), letter);
        }
    }
    all.rows()
}

/// Three heaps in the corners, nobody behind them, a bridge of ice before each.
const HEAPS: &[(f32, f32)] = &[(-24.3, -19.3), (24.3, -19.3), (24.3, 19.3)];
const MOAT: &[Pool] = &[Pool { half: (14.0, 14.0), isle: 9.6 / 14.0, bridges: &[-2.47, -0.671, 0.671], ..POOL }];

const SNOWBALL: Shot = Shot { color: 0, speed: 0.9, radius: 6.0, waits: 40, bounces: 0 };
/// He leans back, then throws, where they are and where they go.
const THROWS: Step = Step {
    lasts: 330,
    moves: Move::Still,
    does: &[
        throws(155, 0),
        // The next one goes up, and comes down where they are going: over a heap too.
        Timed { at: 150, every: 0, does: Do::Aim { ahead: 160, apart: 0.0 } },
        Timed { at: 151, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: 165 } },
    ],
    open: LARGEST,
    warns: true,
    yields: false,
};
const fn throws(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Fan { count: 3, spread: 0.22, shot: SNOWBALL, ahead } }
}
const WAITS: Step = Step { lasts: 420, does: &[], warns: false, ..THROWS };
/// The moat freezes again where he blows, and one is pushed back.
const BLOWS: Step = Step { moves: Move::Rule(0), lasts: 420, does: &[], ..THROWS };

const STOOPS: Step = Step { lasts: 160, moves: Move::Still, does: &[], open: SMALLER, warns: true, yields: false };
const FLIES: u64 = 180;
const HOPS: Step = Step {
    lasts: FLIES + 2,
    moves: Move::Leap { by: FLIES - 6 },
    does: &[
        Timed::first(Do::Aim { ahead: 60, apart: 0.0 }),
        Timed::first(Do::TakeOff),
        Timed::first(Do::Strike { ground: Ground::Aimed { radius: 40.0 }, after: FLIES }),
        Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: FLIES }),
        Timed { at: FLIES, every: 0, does: Do::Land },
    ],
    open: &[],
    warns: false,
    yields: false,
};
const LANDED: Step = Step { lasts: 340, does: &[], warns: false, ..STOOPS };

/// One child from each heap at a time, then two; how fast they go, how long until the next.
const WALKS: f32 = 0.33;
const NEXT: i32 = 1500;
/// How far his breath goes round the way to them, in radians, and how hard it pushes.
const BREATH: f32 = 0.9;

/// `notes`: when each heap sends its next child, then whether he left his isle.
fn mended(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let last = SNOWMAN.stages.len() - 1;
    let lost: Vec<&'static str> = QUARTERS.into_iter().filter(|q| !arena.stands(q)).collect();
    if lost.len() == QUARTERS.len() {
        if play.notes[3] == 0 {
            play.notes[3] = 1;
            arena.dismiss_the_porters();
            arena.change_shape();
        }
        return;
    }
    if play.stage < last && play.step != usize::MAX {
        for heap in 0..arena.heaps().len().min(3) {
            let most = 1 + play.stage;
            if tick as i32 >= play.notes[heap] && arena.porters_of(heap) < most {
                // Each heap another one, if there are several.
                let worn = QUARTERS.into_iter().filter(|q| arena.stands(q) && arena.wear_of(q) > 0.3);
                let wanted: Vec<&'static str> = lost.iter().copied().chain(worn).collect();
                if let Some(part) = wanted.get(heap % wanted.len().max(1))
                    && arena.send_a_porter(heap, part)
                {
                    play.notes[heap] = tick as i32 + NEXT;
                }
            }
        }
    }
    arena.run_the_porters(play, WALKS, events);
    let blows = SNOWMAN.step(*play).is_some_and(|step| step.moves == BLOWS.moves);
    if blows && tick == play.from + 270 {
        arena.breathe_on_the_waters(BREATH, 0.9);
    }
}
