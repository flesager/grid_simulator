// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kraken, level 55: six arms, each up in a basin the tide left, and a head in the middle, its eye
//! shut until none is left. Lightning goes through all the water that is joined, and through all the
//! arms that stand in it.

use super::{Do, Does, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Strip, Timed, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;
use std::f32::consts::{FRAC_PI_2, PI};

const EYE: &str = "eye";
const ARMS: usize = 6;
const SUCKERS: [&str; ARMS] =
    ["first blue suckers", "blue suckers", "first green suckers", "green suckers", "first red suckers", "red suckers"];
const SKINS: [&str; ARMS] = ["first arm", "second arm", "third arm", "fourth arm", "fifth arm", "last arm"];
const ALL_OF_IT: &[&str] = &[SUCKERS[0], SUCKERS[1], SUCKERS[2], SUCKERS[3], SUCKERS[4], SUCKERS[5], EYE];
/// The suckers of each: two arms of a color.
const LETTERS: [char; 3] = ['b', 'g', 'r'];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 110.0,
        'g' => 160.0,
        'r' => 34.0,
        // Its eye.
        _ => 5.5,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-kraken/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $arm:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || Blueprint {
            in_order: true,
            pivots: vec![(16.0, 51.0)],
            ..Blueprint::new(shape!($file), vec![
                Piece::new(SUCKERS[$arm], LETTERS[$arm / 2], ALL, Role::Limb),
                Piece::new(SKINS[$arm], '#', ALL, Role::Armor),
            ], strength)
        }, ..PLAIN };)*
    };
}
poses! {
    FIRST_LIES 0 "shape-arm-lies";
    FIRST_SWEEPS 0 "shape-arm-sweeps";
    SECOND_LIES 1 "shape-arm-lies";
    SECOND_SWEEPS 1 "shape-arm-sweeps";
    THIRD_LIES 2 "shape-arm-green-lies";
    THIRD_SWEEPS 2 "shape-arm-green-sweeps";
    FOURTH_LIES 3 "shape-arm-green-lies";
    FOURTH_SWEEPS 3 "shape-arm-green-sweeps";
    FIFTH_LIES 4 "shape-arm-red-lies";
    FIFTH_SWEEPS 4 "shape-arm-red-sweeps";
    LAST_LIES 5 "shape-arm-red-lies";
    LAST_SWEEPS 5 "shape-arm-red-sweeps";
}
/// The place of each among the drawings of an arm.
const UP: usize = 0;
const LYING: usize = 1;
const SWEEPING: usize = 2;

static LID_SHUT: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(59.0, 50.0)],
        reads: eyed,
        ..Blueprint::new(shape!("shape"), head(ALL).into(), strength)
    },
    ..PLAIN
};

/// The eye has a letter of its own: it is not as strong as red suckers.
fn eyed(head: &[&str]) -> Vec<String> {
    head.iter().map(|row| row.replace('r', "R")).collect()
}

fn head(within: crate::structure::Rect) -> [Piece; 2] {
    [Piece::new(EYE, 'R', within, Role::Core), Piece::new("head", '#', within, Role::Armor)]
}

/// How large the drawing of all of it is; where the point of the head and of each arm is on it.
const SIZE: (usize, usize) = (212, 202);
const HEAD_AT: (usize, usize) = (107, 102);
const AT: [(usize, usize); ARMS] = [(18, 52), (184, 52), (18, 119), (184, 119), (18, 186), (184, 186)];

pub(crate) static KRAKEN: Recipe = Recipe {
    name: "THE KRAKEN",
    epithet: "the island was not one",
    blueprint: || {
        let around = |k: usize| {
            let (x, y) = AT[k];
            (x - 17, y - 52, x + 26, y + 16)
        };
        let mut pieces = Vec::new();
        for k in 0..ARMS {
            pieces.push(Piece::new(SUCKERS[k], LETTERS[k / 2], around(k), Role::Limb).of_body(k + 1));
        }
        for k in 0..ARMS {
            let skin = Piece::new(SKINS[k], '#', around(k), Role::Armor).hanging_on(SUCKERS[k]);
            pieces.push(skin.of_body(k + 1));
        }
        pieces.extend(head(ALL));
        Blueprint {
            in_order: true,
            reads: |head| {
                let mut all = Canvas::new(SIZE);
                all.lay(&eyed(head), (59, 50), HEAD_AT);
                for (k, arm) in
                    [shape!("shape-arm"), shape!("shape-arm-green"), shape!("shape-arm-red")].iter().enumerate()
                {
                    all.lay(&rows_of(arm)[..67], (16, 51), AT[2 * k]);
                    all.lay(&rows_of(arm)[..67], (16, 51), AT[2 * k + 1]);
                }
                all.rows()
            },
            pivots: std::iter::once(HEAD_AT).chain(AT).map(|(x, y)| (x as f32, y as f32)).collect(),
            ..Blueprint::new(shape!("shape-open"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-open")),
    poses: &[
        (0, &LID_SHUT),
        (1, &FIRST_LIES),
        (1, &FIRST_SWEEPS),
        (2, &SECOND_LIES),
        (2, &SECOND_SWEEPS),
        (3, &THIRD_LIES),
        (3, &THIRD_SWEEPS),
        (4, &FOURTH_LIES),
        (4, &FOURTH_SWEEPS),
        (5, &FIFTH_LIES),
        (5, &FIFTH_SWEEPS),
        (6, &LAST_LIES),
        (6, &LAST_SWEEPS),
    ],
    stages: &[
        Stage { standing: 5, pace: 1.0, steps: &[FALLS, INK, FALLS, SWEEPS] },
        Stage { standing: 2, pace: 1.0, steps: &[FALLS, CHANGES, INK, FALLS, SWEEPS] },
        Stage { standing: 0, pace: 1.0, steps: &[COMES_UP, LOOKS, INK, SHUTS] },
    ],
    drawn: Some(Side::Bottom),
    in_turn: &[EYE],
    room: RoomOf { larger: true, storm: BASINS, ..NO_SHELTER },
    rule: Some(reaches),
    ..PLAIN
};

/// Three basins a side, that the tide left full; from one to the next a gutter, dry but for one; two
/// cranes by the walls, each wired to a basin.
const BASINS: &[Strip] = &[
    strip(Laid::Wet, (-24, -17), (-16, -9)),
    strip(Laid::Wet, (-4, -17), (4, -9)),
    strip(Laid::Wet, (16, -17), (24, -9)),
    strip(Laid::Wet, (-16, -14), (-4, -12)),
    strip(Laid::Dry, (4, -14), (16, -12)),
    strip(Laid::Wet, (-24, 9), (-16, 17)),
    strip(Laid::Wet, (-4, 9), (4, 17)),
    strip(Laid::Wet, (16, 9), (24, 17)),
    strip(Laid::Dry, (-16, 12), (-4, 14)),
    strip(Laid::Dry, (4, 12), (16, 14)),
    strip(Laid::Rod, (-11, -21), (-9, -19)),
    strip(Laid::Wire, (-20, -20), (-11, -19)),
    strip(Laid::Wire, (-20, -19), (-19, -17)),
    strip(Laid::Rod, (9, 19), (11, 21)),
    strip(Laid::Wire, (11, 19), (20, 20)),
    strip(Laid::Wire, (19, 17), (20, 19)),
];
/// The middle of each basin, from that of the room, in cells: in the order the arms come up in.
const WELLS: [(f32, f32); ARMS] =
    [(-120.0, -78.0), (120.0, 78.0), (0.0, -78.0), (0.0, 78.0), (120.0, -78.0), (-120.0, 78.0)];

/// An arm falls on who is near, and lies there.
const FALLS: Step = Step { lasts: 480, moves: Move::Rule(0), does: &[], open: ALL_OF_IT, warns: false, yields: false };
/// Two of them sweep toward each other.
const SWEEPS: Step = Step { lasts: 760, moves: Move::Rule(1), ..FALLS };
const DROP: Shot = Shot { color: 0, speed: 0.8, radius: 6.0, waits: 40, bounces: 0 };
const INK: Step = Step {
    lasts: 420,
    moves: Move::Rule(2),
    does: &[Timed { at: 120, every: 0, does: Do::Fan { count: 7, spread: 0.32, shot: DROP, ahead: 0 } }],
    ..FALLS
};
/// One goes under, and comes up in a basin that is free.
const CHANGES: Step = Step { lasts: 330, moves: Move::Rule(3), ..FALLS };
/// The head, alone: up in the basin nearest to them, its eye open a while, then shut.
const COMES_UP: Step = Step { lasts: 230, moves: Move::Rule(4), ..FALLS };
const LOOKS: Step = Step { lasts: 620, moves: Move::Rule(5), ..FALLS };
const SHUTS: Step = Step { lasts: 510, moves: Move::Still, ..FALLS };

/// What a bolt takes off each arm it goes through, and off the eye; how long it opens that for.
const BOLT: f32 = 0.6;
const BLINDS: f32 = 0.34;
const DAZED: u64 = 900;
/// How long an arm shows it falls, lies, and how far it goes; how long it leans before it sweeps, and
/// how long that takes for a quarter of a turn.
const FALL_WARNS: u64 = 171;
const LIES: u64 = 540;
const REACH: (f32, f32) = (88.0, 17.0);
const LEANS: u64 = 180;
const SWEEP: u64 = 150;
const BUBBLES: u64 = 216;

/// What an arm does (`Play::each`).
const LOOKING: u8 = 0;
const FALLING: u8 = 1;
const DOWN: u8 = 2;
const LEANING: u8 = 3;
const ROUND: u8 = 4;
const UNDER: u8 = 5;

/// `notes`: the basin each arm is in, three bits each; the basin the head is in, from 1, or 0; the way
/// the two arms that sweep turn, a bit each; whether all are where they belong.
fn reaches(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let c = arena.middle_of_the_lair();
    let place = |k: usize| (c.0 + WELLS[k].0, c.1 + WELLS[k].1);
    // As it wakes, or once one comes back: each arm that is left goes to its basin.
    if play.notes[3] == 0 {
        play.notes[3] = 1;
        for (k, well) in WELLS.iter().enumerate() {
            if arena.is_a_body_left(k + 1) {
                let way = if well.1 < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
                arena.puts_a_body(k + 1, place(k), way, false);
            }
            play.notes[0] |= (k as i32) << (3 * k);
        }
        arena.puts_a_body(0, c, FRAC_PI_2, false);
        arena.take_the_pose(0, 1);
    }
    let Some(step) = KRAKEN.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let me = arena.player_soon_at(0);
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let basin = |notes: i32, k: usize| (notes >> (3 * k) & 7) as usize;
    let arms: Vec<usize> = (0..ARMS).filter(|&k| arena.is_a_body_left(k + 1)).collect();
    let free: Vec<usize> = arms.iter().copied().filter(|&k| play.each[k].what == LOOKING).collect();
    let near = |k: &usize| far(place(basin(play.notes[0], *k)), me);
    match step.moves {
        Move::Rule(0) if since == 0 => {
            if let Some(&k) = free.iter().min_by(|a, b| near(a).total_cmp(&near(b))) {
                let from = place(basin(play.notes[0], k));
                let to = arena.player_soon_at(90);
                let long = far(from, to).max(1.0);
                let to = (from.0 + REACH.0 * (to.0 - from.0) / long, from.1 + REACH.0 * (to.1 - from.1) / long);
                arena.look_at(k + 1, to);
                arena.call_strike(Zone::Lane { from, to, half: REACH.1 }, FALL_WARNS);
                play.each[k] = Does { what: FALLING, from: tick, until: tick + FALL_WARNS };
            }
        }
        Move::Rule(1) if since == 0 && free.len() > 1 => {
            let mut two = free.clone();
            two.sort_by(|a, b| near(a).total_cmp(&near(b)));
            for (n, &k) in two.iter().take(2).enumerate() {
                // From an eighth of a turn beside them, to as much on the other side: one each way.
                let at = place(basin(play.notes[0], k));
                let way = if n == 0 { 1.0 } else { -1.0 };
                let toward = (me.1 - at.1).atan2(me.0 - at.0) - way * PI / 4.0;
                arena.look_at(k + 1, (at.0 + 50.0 * toward.cos(), at.1 + 50.0 * toward.sin()));
                play.notes[2] = play.notes[2] & !(1 << k) | i32::from(n == 0) << k;
                play.each[k] = Does { what: LEANING, from: tick, until: tick + LEANS };
            }
        }
        Move::Rule(3) if since == 0 => {
            let taken: Vec<usize> = arms.iter().map(|&k| basin(play.notes[0], k)).collect();
            let empty = (0..ARMS).filter(|b| !taken.contains(b));
            let to = empty.min_by(|&a, &b| far(place(a), me).total_cmp(&far(place(b), me)));
            let last = free.iter().max_by(|a, b| near(a).total_cmp(&near(b)));
            if let (Some(to), Some(&k)) = (to, last) {
                play.notes[0] = play.notes[0] & !(7 << (3 * k)) | (to as i32) << (3 * k);
                arena.send_away(k + 1);
                arena.strike_there(place(to), 24.0, BUBBLES);
                play.each[k] = Does { what: UNDER, from: tick, until: tick + BUBBLES };
            }
        }
        Move::Rule(4) => {
            if since == 0 {
                if arena.has_a_body(0) {
                    arena.send_away(0);
                }
                let to = (0..ARMS).min_by(|&a, &b| far(place(a), me).total_cmp(&far(place(b), me))).expect("six");
                play.notes[1] = to as i32 + 1;
                arena.strike_there(place(to), 46.0, BUBBLES);
            }
            if since == BUBBLES {
                let to = place(play.notes[1] as usize - 1);
                arena.puts_a_body(0, to, FRAC_PI_2, false);
                // It is wet where it comes up.
                arena.wet_the_ground(true, |p| (p.0 - to.0).abs() < 25.0 && (p.1 - to.1).abs() < 25.0);
            }
        }
        Move::Rule(5) if since == 0 => {
            (play.acts[0], play.bare[0]) = (tick, play.bare[0].max(tick + LOOKS.lasts));
        }
        _ => {}
    }
    let sees = (play.acts[0]..play.bare[0]).contains(&tick) && arms.is_empty();
    if arena.has_a_body(0) {
        arena.take_the_pose(0, usize::from(!sees));
        if arms.is_empty() && arena.lightning_through(0) {
            arena.wear_down(EYE, BLINDS, events);
            (play.acts[0], play.bare[0]) = (tick, tick + DAZED);
            dry_beside(arena, arena.point_of(0));
            if step.moves != Move::Rule(4) {
                play.until = play.until.max(tick + DAZED);
            }
        }
    }
    for k in arms {
        let body = k + 1;
        let does = play.each[k];
        let at = place(basin(play.notes[0], k));
        if does.what != UNDER && arena.lightning_through(body) {
            arena.wear_down(SUCKERS[k], BOLT, events);
            dry_beside(arena, at);
            continue;
        }
        let is_over = tick >= does.until;
        let then = |what: u8, lasts: u64| Does { what, from: tick, until: tick + lasts };
        match does.what {
            FALLING if is_over => {
                arena.take_the_pose(body, LYING);
                let angle = arena.front_of(body);
                let on = |p: (f32, f32)| {
                    let (dx, dy) = (p.0 - at.0, p.1 - at.1);
                    let (along, aside) = (dx * angle.cos() + dy * angle.sin(), dy * angle.cos() - dx * angle.sin());
                    (0.0..REACH.0).contains(&along) && aside.abs() < REACH.1
                };
                arena.wet_the_ground(true, on);
                play.each[k] = then(DOWN, LIES);
            }
            DOWN | ROUND if is_over => {
                arena.take_the_pose(body, UP);
                play.each[k] = then(LOOKING, 0);
            }
            LEANING => {
                arena.take_the_pose(body, SWEEPING);
                if is_over {
                    play.each[k] = then(ROUND, SWEEP);
                }
            }
            // A step of its drawing every other tick.
            ROUND if (tick - does.from).is_multiple_of(2) => {
                let way = if play.notes[2] >> k & 1 == 1 { 1 } else { -1 };
                arena.turn_further(body, way, events);
                arena.run_over(body, events);
            }
            UNDER if is_over => {
                arena.puts_a_body(body, at, (me.1 - at.1).atan2(me.0 - at.0), false);
                play.each[k] = then(LOOKING, 0);
            }
            LOOKING if tick.is_multiple_of(6) => {
                arena.turn_by_hand(body, (me.1 - at.1).atan2(me.0 - at.0), 2, events);
            }
            _ => {}
        }
    }
}

/// The gutters beside what was struck boil dry; a basin is too deep for that.
fn dry_beside(arena: &mut Arena, at: (f32, f32)) {
    let c = arena.middle_of_the_lair();
    let is_gutter = |x: f32| (24.0..96.0).contains(&(x - c.0).abs());
    arena.wet_the_ground(false, |p| is_gutter(p.0) && (p.0 - at.0).abs() < 100.0 && (p.1 - at.1).abs() < 25.0);
}
