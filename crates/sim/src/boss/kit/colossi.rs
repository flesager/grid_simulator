// SPDX-License-Identifier: GPL-3.0-or-later
//! The Colossi of Memnon, level 45: two seated kings, one at each end. They sing in turn, a blue
//! voice and a red one at once; two beds of dyed sand lie between them. Through red glass only the
//! red comes out, and breaks the hot seal; through blue glass the blue, and the cold one.

use super::{ASIDE, Bed, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Stage, Step, Timed};
use crate::arena::{Arena, Dust, Events, SandState};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};

/// The hot one is the first body, on the left as one comes in; the cold one the second.
const SEALS: [&str; 2] = ["hot seal", "cold seal"];
const CRACKS: [&str; 2] = ["hot crack", "cold crack"];
const STONES: [&str; 2] = ["hot king", "cold king"];
const ALL_OF_THEM: &[&str] = &[SEALS[0], SEALS[1], CRACKS[0], CRACKS[1]];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 300.0,
        'r' => 270.0,
        _ => 660.0,
    }
}

/// How large the drawing of both is, and where the point of each is on it: they face each other.
const SIZE: (usize, usize) = (312, 112);
const AT: [(usize, usize); 2] = [(44, 56), (268, 56)];
/// The same for one alone.
const ALONE: (usize, usize) = (112, 112);
const MIDDLE: (usize, usize) = (56, 56);

fn pieces(king: usize, within: crate::structure::Rect, body: usize) -> Vec<Piece> {
    let letter = if king == 0 { 'r' } else { 'b' };
    vec![
        Piece::new(SEALS[king], letter, within, Role::Limb).of_body(body),
        Piece::new(CRACKS[king], 'g', within, Role::Core).of_body(body),
        Piece::new(STONES[king], '#', within, Role::Armor).of_body(body),
    ]
}

/// What a drawing does not show of one is a few cells of its lap; front downward, its point given.
fn whole(king: usize, shape: &[&str], point: (usize, usize)) -> Vec<String> {
    let letter = if king == 0 { 'r' } else { 'b' };
    let mut all = Canvas::new((shape[0].len(), shape.len()));
    all.lay(shape, (0, 0), (0, 0));
    let has = |letter: char| shape.iter().any(|row| row.contains(letter));
    for (letter, aside) in [(letter, 8), ('g', 14)] {
        if !has(letter) {
            all.fill((point.0 - aside, point.1 - 12), (4, 4), b'#');
            all.fill((point.0 - aside + 1, point.1 - 11), (2, 2), letter as u8);
        }
    }
    all.rows()
}

/// From a point of a drawing to the same, turned.
type Turn = fn((i32, i32)) -> (i32, i32);
/// Turned to the other one: its front to the right for the first, to the left for the second.
const TURNED: [Turn; 2] = [|(x, y)| (y, -x), |(x, y)| (-y, x)];

macro_rules! drawn {
    ($($name:ident $king:literal $file:literal $x:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || Blueprint {
            in_order: true,
            reads: |shape| {
                let mut all = Canvas::new(ALONE);
                all.lay_turned(&whole($king, shape, ($x, 43)), ($x, 43), MIDDLE, TURNED[$king]);
                all.rows()
            },
            pivots: vec![(MIDDLE.0 as f32, MIDDLE.1 as f32)],
            ..Blueprint::new(include_str!(concat!("../../../../../art/monsters/boss-colossi/", $file, ".txt")),
                pieces($king, ALL, 0), strength)
        }, ..PLAIN };)*
    };
}
drawn! {
    HOT_APART 0 "shape-apart" 55;
    HOT_CRACKED 0 "shape-crack-crossed" 54;
    HOT_CRACKED_APART 0 "shape-crack" 55;
    COLD_APART 1 "shape-cold-apart" 55;
    COLD_CRACKED 1 "shape-cold-crack-crossed" 54;
    COLD_CRACKED_APART 1 "shape-cold-crack" 55;
}

pub(crate) static COLOSSI: Recipe = Recipe {
    name: "THE COLOSSI OF MEMNON",
    epithet: "one of them sang at dawn",
    blueprint: || {
        let half = SIZE.0 / 2;
        let mut all = pieces(0, (0, 0, half, SIZE.1), 0);
        all.extend(pieces(1, (half, 0, SIZE.0, SIZE.1), 1));
        let shape = include_str!("../../../../../art/monsters/boss-colossi/shape.txt");
        let pivots = AT.map(|(x, y)| (x as f32, y as f32)).to_vec();
        Blueprint { in_order: true, reads: both, pivots, ..Blueprint::new(shape, all, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-colossi/shape.txt")),
    poses: &[
        (0, &HOT_APART),
        (0, &HOT_CRACKED),
        (0, &HOT_CRACKED_APART),
        (1, &COLD_APART),
        (1, &COLD_CRACKED),
        (1, &COLD_CRACKED_APART),
    ],
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[DRONES, SINGS, CLAPS] },
        Stage { standing: 2, pace: 1.0, steps: &[DRONES, SINGS, CLAPS] },
        Stage { standing: 0, pace: 1.1, steps: &[DRONES, SINGS, CLAPS] },
    ],
    aside: &[SHAKEN],
    keeps_aside: true,
    room: RoomOf { sands: &[bed(-8.5, Dust::Red), bed(8.5, Dust::Blue)], ..NO_SHELTER },
    rule: Some(sing),
    ..PLAIN
};

fn both(hot: &[&str]) -> Vec<String> {
    let mut all = Canvas::new(SIZE);
    all.lay_turned(&whole(0, hot, (54, 43)), (54, 43), AT[0], TURNED[0]);
    let cold = rows_of(include_str!("../../../../../art/monsters/boss-colossi/shape-cold.txt"));
    all.lay_turned(&whole(1, &cold, (54, 43)), (54, 43), AT[1], TURNED[1]);
    all.rows()
}

const fn bed(y: f32, dust: Dust) -> Bed {
    let area = Pool { at: (0.0, y), half: (1.0, 4.5), is_round: false, ..POOL };
    Bed { area, dust, state: SandState::Heap }
}

/// Dust falls from the lips of one, a low hum grows: both lanes of its song show.
const DRONES: Step =
    Step { lasts: 330, moves: Move::Rule(0), does: &[], open: ALL_OF_THEM, warns: true, yields: false };
/// The song; meanwhile the ground shakes where they are.
const SINGS: Step = Step {
    lasts: 720,
    moves: Move::Rule(1),
    does: &[
        Timed { at: 240, every: 0, does: Do::Aim { ahead: 0, apart: 0.0 } },
        Timed { at: 241, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 165 } },
    ],
    warns: false,
    ..DRONES
};
/// Stones fall from both, where they are, then where they go.
const FALLS: &[Timed] = &[aims(230, 0), falls(231), aims(420, 150), falls(421), aims(600, 0), falls(601)];
const fn aims(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Aim { ahead, apart: 0.0 } }
}
const fn falls(at: u64) -> Timed {
    Timed { at, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 23.0 }, after: 165 } }
}
/// The other one claps; then its hands are apart. So are those of who sang, once it is cracked.
const CLAPS: Step = Step { lasts: 900, moves: Move::Rule(2), does: FALLS, warns: false, ..DRONES };
/// The song got through: its hands fly apart.
const SHAKEN: Step = Step { lasts: 720, moves: Move::Rule(3), does: FALLS, warns: false, ..DRONES };

/// So many blocks of the right glass let enough of a song by; how much of a seal it wears, for one
/// that lasts to its end.
const ENOUGH: usize = 6;
const BREAKS: f32 = 0.51;
const CLAP: (f32, f32, f32) = (46.0, 104.0, 24.0);

/// `notes`: who sings, 0 or 1; how long the right pane has let its song by, in ticks.
fn sing(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = COLOSSI.step(*play) else {
        // The one that is broken sings first.
        play.notes[0] = 0;
        return;
    };
    let since = tick - play.from;
    let is_cracked = |a: &Arena, k: usize| !a.stands(SEALS[k]);
    let lives = |a: &Arena, k: usize| a.stands(CRACKS[k]);
    let pose = |a: &mut Arena, k: usize, apart: bool| {
        if a.has_a_body(k) {
            a.take_the_pose(k, usize::from(apart) + 2 * usize::from(is_cracked(a, k)));
        }
    };
    if step.moves == DRONES.moves && since == 0 {
        // In turn.
        play.notes[0] = 1 - play.notes[0];
        play.notes[1] = 0;
        // Broken, one sings on: at the one that is left.
        if let Some(left) = (0..2).find(|&k| !lives(arena, 1 - k)) {
            play.notes[0] = 1 - left as i32;
        }
        (0..2).for_each(|k| pose(arena, k, false));
        play.warns = 1 << play.notes[0];
        arena.call_a_song(play.notes[0] as usize, DRONES.lasts);
    }
    let singer = play.notes[0] as usize;
    let other = 1 - singer;
    match step.moves {
        Move::Rule(1) => {
            arena.sing_across(singer, since);
            // The hot one is shaken by red, the cold one by blue.
            let dust = if other == 0 { Dust::Red } else { Dust::Blue };
            if arena.stands(SEALS[other]) && arena.glass_of(dust) >= ENOUGH {
                play.notes[1] += 1;
            }
            if play.notes[1] >= 300 {
                arena.wear_down(SEALS[other], BREAKS, events);
                pose(arena, other, true);
                arena.turn_the_sand(SandState::Heap, |_| true);
                play.goes_on_to(ASIDE, tick, SHAKEN.lasts);
            }
        }
        Move::Rule(2) => {
            if since == 0 {
                // The wind heaps the middle up: they have to choose again.
                arena.turn_the_sand(SandState::Heap, |_| true);
                if is_cracked(arena, singer) {
                    pose(arena, singer, true);
                }
                if lives(arena, other) {
                    let (from, to) = arena.before_a_body(other, CLAP.0, CLAP.1);
                    arena.call_strike(crate::arena::Zone::Lane { from, to, half: CLAP.2 }, 175);
                    play.warns = 1 << other;
                }
            }
            if since == 175 {
                pose(arena, other, true);
            }
        }
        // A part that breaks meanwhile: another drawing.
        Move::Rule(3) => pose(arena, other, true),
        _ => {}
    }
}
