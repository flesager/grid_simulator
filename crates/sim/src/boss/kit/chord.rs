// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord, level 98: four frogs round a pond, one for each color. Sung to in its own, each rings, the lower
//! the longer. One that rings alone is a wrong note; all of them at once is a chord: begin with the lowest.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::{SHOT_LEVELS, VIOLET};
use std::f32::consts::TAU;

/// Their voices, by body: the small one, the pond frog, the bullfrog, the toad.
const VOICES: &[&str] = &["high voice", "middle voice", "low voice", "lowest voice"];
/// One name each: parts of one name are told apart by nothing else.
const SKINS: [&str; 4] = ["small skin", "green skin", "brown skin", "warts"];
const LETTERS: [char; 4] = ['b', 'g', 'r', 'v'];
const COLORS: [f32; 4] = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], VIOLET];
const TOAD: usize = 3;

/// Many times those of others: at rest, as they are first drawn, their throats are but specks.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 520.0,
        'g' => 440.0,
        'r' => 190.0,
        _ => 400.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-chord/", $file, ".txt"))
    };
}

fn frog(n: usize, at: Rect) -> Vec<Piece> {
    let role = if n == TOAD { Role::Core } else { Role::Limb };
    vec![Piece::new(VOICES[n], LETTERS[n], at, role).of_body(n), Piece::new(SKINS[n], '#', at, Role::Armor).of_body(n)]
}

fn drawn(shape: &'static str, n: usize) -> Blueprint {
    type Reads = fn(&[&str]) -> Vec<String>;
    const READS: [Reads; 4] = [
        |rows| with_specks(rows, "b"),
        |rows| with_specks(rows, "g"),
        |rows| with_specks(rows, "r"),
        |rows| with_specks(rows, "v"),
    ];
    let (x, y) = POINTS[n];
    let pieces = frog(n, ALL).into_iter().map(|p| p.of_body(0)).collect();
    Blueprint {
        in_order: true,
        reads: READS[n],
        pivots: vec![(x as f32, y as f32)],
        ..Blueprint::new(shape, pieces, strength)
    }
}

macro_rules! poses {
    ($($name:ident $n:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file), $n), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$(($n, &$name)),*];
    };
}
poses! {
    BLUE_SWELLS 0 "shape-blue-swells";
    BLUE_GASPS 0 "shape-blue-gasps";
    BLUE_SINGS 0 "shape-blue-sings";
    BLUE_LEAPS 0 "shape-blue-leaps";
    GREEN_SWELLS 1 "shape-green-swells";
    GREEN_GASPS 1 "shape-green-gasps";
    GREEN_SINGS 1 "shape-green-sings";
    GREEN_LEAPS 1 "shape-green-leaps";
    RED_SWELLS 2 "shape-red-swells";
    RED_GASPS 2 "shape-red-gasps";
    RED_SINGS 2 "shape-red-sings";
    RED_LEAPS 2 "shape-red-leaps";
    TOAD_SWELLS 3 "shape-violet-swells";
    TOAD_GASPS 3 "shape-violet-gasps";
    TOAD_SINGS 3 "shape-violet-sings";
    TOAD_LEAPS 3 "shape-violet-leaps";
    TOAD_SLEEPS 3 "shape-violet-sleeps";
}
const SITS: usize = 0;
const SWELLS: usize = 1;
const GASPS: usize = 2;
const SINGS: usize = 3;
const LEAPS: usize = 4;
const SLEEPS: usize = 5;

/// Where each is laid at first in the drawing of them all, by its point.
const SIZE: (usize, usize) = (212, 104);
const AT: [(usize, usize); 4] = [(20, 47), (60, 47), (110, 47), (174, 47)];
const POINTS: [(usize, usize); 4] = [(16, 33), (20, 39), (27, 44), (35, 43)];
const BOXES: [Rect; 4] = [(0, 0, 38, 104), (38, 0, 82, 104), (82, 0, 139, 104), (139, 0, 212, 104)];

pub(crate) static CHORD: Recipe = Recipe {
    name: "THE CHORD",
    epithet: "four voices, one evening",
    blueprint: || Blueprint {
        in_order: true,
        reads: |rows| {
            let mut all = Canvas::new(SIZE);
            all.lay(&with_specks(rows, "b"), POINTS[0], AT[0]);
            all.lay(&with_specks(&rows_of(shape!("shape-green-sits")), "g"), POINTS[1], AT[1]);
            all.lay(&with_specks(&rows_of(shape!("shape-red-sits")), "r"), POINTS[2], AT[2]);
            all.lay(&with_specks(&rows_of(shape!("shape-violet-sits")), "v"), POINTS[3], AT[3]);
            all.rows()
        },
        pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
        ..Blueprint::new(shape!("shape-blue-sits"), (0..4).flat_map(|n| frog(n, BOXES[n])).collect(), strength)
    },
    medal: Some(shape!("shape")),
    poses: POSES,
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[RESTS, TONGUE] },
        Stage { standing: 3, pace: 1.0, steps: &[RESTS, TONGUE, RESTS, ALL_IN] },
        Stage { standing: 0, pace: 1.0, steps: &[RESTS, ALL_IN, RESTS, TONGUE] },
    ],
    aside: &[THE_CHORD],
    keeps_aside: true,
    helpless: 1.0,
    goes_on: true,
    drawn: Some(Side::Bottom),
    in_turn: VOICES,
    room: RoomOf { larger: true, laid: &[strip(Laid::Well, (-2, -2), (2, 2))], ..NO_SHELTER },
    rule: Some(sings_together),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const RESTS: Step = Step { lasts: 620, moves: Move::Rule(0), does: &[], open: VOICES, warns: false, yields: false };
const TONGUE: Step = Step { lasts: SHOWS + 40, moves: Move::Rule(1), warns: true, ..RESTS };
/// All of them to the next stone.
const ALL_IN: Step = Step { lasts: CROUCHES + 50, moves: Move::Rule(2), warns: true, ..RESTS };
/// All of them at once: their eyes shut.
const THE_CHORD: Step = Step { lasts: 810, moves: Move::Rule(3), ..RESTS };

const SHOWS: u64 = 171;
const CROUCHES: u64 = 180;
const GASP: u64 = 324;
/// For how long each rings, in ticks: the lower, the longer.
const RINGS: [u64; 4] = [360, 630, 1080, 1620];
/// How far before its point its throat is, and half as wide as that is; how high its color has to be there,
/// squared, and for how many ticks.
const THROAT: [f32; 4] = [19.0, 22.0, 27.0, 28.0];
const HALF: [f32; 4] = [9.0, 11.0, 14.0, 17.0];
const SUNG: f32 = 0.0010;
const WORD: f32 = 40.0;
/// How much each loses to a chord, and the toad each time another one breaks.
const WORN: f32 = 1.0 / 6.0;
const ALONE: f32 = 1.0 / 3.0;
/// Their stones, from the middle of the room.
const STONES: [(f32, f32); 4] = [(-132.0, -84.0), (132.0, -84.0), (132.0, 84.0), (-132.0, 84.0)];
/// In the last stage they fall silent when one comes that near.
const SHY: f32 = 60.0;
const LANDS: f32 = 30.0;
const TONGUE_LONG: f32 = 150.0;
const TONGUE_HALF: f32 = 14.0;
const NOTES: [(usize, Shot); 4] = [
    (14, Shot { color: 0, speed: 0.9, radius: 3.0, waits: 0, bounces: 0 }),
    (10, Shot { color: 1, speed: 0.75, radius: 4.0, waits: 0, bounces: 0 }),
    (6, Shot { color: 2, speed: 0.55, radius: 6.0, waits: 0, bounces: 0 }),
    (4, Shot { color: 2, speed: 0.7, radius: 6.0, waits: 0, bounces: 1 }),
];

/// What one of them does by itself.
const RINGING: u8 = 1;
const WRONG: u8 = 2;
const GASPING: u8 = 3;

fn stone(m: (f32, f32), play: &Play, n: usize) -> (f32, f32) {
    let (x, y) = STONES[(n + play.notes[0] as usize) % 4];
    (m.0 + x, m.1 + y)
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    let sac = |n: usize| {
        let rings = play.each[n].what == RINGING && play.runs[n].at != (0.0, 0.0);
        rings.then(|| play.each[n].until.saturating_sub(tick) as f32 / RINGS[n] as f32)
    };
    let step = CHORD.step(*play)?.moves;
    let since = tick.saturating_sub(play.from);
    let tongue =
        (step == Move::Rule(1) && since + 20 >= SHOWS && since < SHOWS + 30).then_some((play.left, play.aimed));
    let rests = |n: usize| {
        play.notes[2] & (1 << n) != 0 && play.each[n].what == 0 && step != Move::Rule(3) && (n < TOAD || play.stage > 0)
    };
    Some(SilenceSight::Frogs { sacs: [0, 1, 2, 3].map(sac), rests: [0, 1, 2, 3].map(rests), tongue })
}

/// `runs[n].at`: where each is; `runs[n].to.0`: for how long it was sung to; `each[n]`: whether it rings, is about
/// to give a wrong note, or gasps, and until when; `notes[0]`: how many times they went to the next stone;
/// `notes[1]`: how many of the three others were gone; `notes[2]`: those that are left, a bit for each; `body`: whose tongue it is.
fn sings_together(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = CHORD.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let m = arena.middle_of_the_lair();
    let is_left = |arena: &Arena, n: usize| arena.first_left(&[VOICES[n]]) == 0;
    let to_the_pond = |at: (f32, f32)| (m.1 - at.1).atan2(m.0 - at.0);
    if play.runs[0].at == (0.0, 0.0) {
        for n in 0..4 {
            play.runs[n].at = stone(m, play, n);
            arena.puts_a_body(n, play.runs[n].at, to_the_pond(play.runs[n].at), false);
        }
        arena.take_the_pose(TOAD, SLEEPS);
        // Whoever fled finds the toad as worn as those that are gone left it, whatever mended since.
        play.notes[1] = (0..TOAD).filter(|&n| !is_left(arena, n)).count() as i32;
        if is_left(arena, TOAD) && play.notes[1] > 0 {
            arena.mend_it(VOICES[TOAD]);
            arena.wear_it(VOICES[TOAD], ALONE * play.notes[1] as f32);
        }
    }
    play.notes[2] = (0..4).filter(|&n| is_left(arena, n)).map(|n| 1 << n).sum();
    let asleep = |play: &Play, n: usize| n == TOAD && play.stage == 0;
    for n in 0..4 {
        let bare = is(3) && !asleep(play, n) || play.each[n].what == GASPING;
        (play.acts[n], play.bare[n]) = if bare { (tick, tick + 2) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    // Nobody has to wear the toad out alone.
    let gone = (0..TOAD).filter(|&n| !is_left(arena, n)).count() as i32;
    if gone > play.notes[1] {
        arena.wear_it(VOICES[TOAD], ALONE * (gone - play.notes[1]) as f32);
        play.notes[1] = gone;
        if !is(3) {
            play.stage = arena.stage_of(&CHORD);
        }
    }
    let me = arena.player_soon_at(0);

    let there = |arena: &Arena, stage: usize| -> Vec<usize> {
        (0..4).filter(|&n| is_left(arena, n) && !(n == TOAD && stage == 0)).collect()
    };
    if is(3) {
        if since == 0 {
            there(arena, play.stage).into_iter().for_each(|n| {
                arena.wear_it(VOICES[n], WORN);
                play.each[n] = Default::default();
            });
        }
        if tick.is_multiple_of(9) {
            there(arena, play.stage).into_iter().for_each(|n| arena.take_the_pose(n, SINGS));
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&CHORD);
        }
        return;
    }

    for n in there(arena, play.stage) {
        let at = play.runs[n].at;
        let front = arena.front_of(n);
        let far = (me.0 - at.0).hypot(me.1 - at.1);
        match play.each[n].what {
            RINGING if play.stage == 2 && far < SHY => play.each[n] = Default::default(),
            RINGING if tick >= play.each[n].until => {
                (play.each[n].what, play.each[n].until) = (WRONG, tick + SHOWS);
            }
            WRONG if tick >= play.each[n].until => {
                let (count, note) = NOTES[n];
                let pond = to_the_pond(at);
                for k in 0..count {
                    let way = pond + (k as f32 + 0.5) * TAU / count as f32;
                    // A gap toward the pond.
                    if turn(pond, way).abs() > 0.28 {
                        arena.throw_out(at, way, 30.0, note);
                    }
                }
                (play.each[n].what, play.each[n].until) = (GASPING, tick + GASP);
            }
            GASPING if tick >= play.each[n].until => play.each[n] = Default::default(),
            0 | RINGING if !is(2) => {
                let throat = (at.0 + THROAT[n] * front.cos(), at.1 + THROAT[n] * front.sin());
                let sung = arena.sung_there(throat, (HALF[n], HALF[n]), COLORS[n]) > SUNG;
                let heard = &mut play.runs[n].to.0;
                *heard = if sung { *heard + 1.0 } else { (*heard - 0.1).max(0.0) };
                if *heard >= WORD && (play.stage < 2 || far >= SHY) {
                    *heard = 0.0;
                    (play.each[n].what, play.each[n].until) = (RINGING, tick + RINGS[n]);
                }
            }
            _ => {}
        }
    }
    let awake = there(arena, play.stage);
    if awake.len() > 1 && awake.iter().all(|&n| play.each[n].what == RINGING) {
        play.goes_on_to(ASIDE, tick, THE_CHORD.lasts);
        return;
    }

    if is(1) {
        if since == 0 {
            let far = |n: &usize| (me.0 - play.runs[*n].at.0).hypot(me.1 - play.runs[*n].at.1);
            let who =
                awake.iter().copied().filter(|&n| play.each[n].what == 0).min_by(|a, b| far(a).total_cmp(&far(b)));
            let Some(who) = who else {
                play.until = tick + 1;
                return;
            };
            play.body = who;
            let at = play.runs[who].at;
            let way = (me.1 - at.1).atan2(me.0 - at.0);
            arena.puts_a_body(who, at, way, false);
            play.left = (at.0 + 18.0 * way.cos(), at.1 + 18.0 * way.sin());
            play.aimed = (at.0 + TONGUE_LONG * way.cos(), at.1 + TONGUE_LONG * way.sin());
            arena.call_strike(Zone::Lane { from: play.left, to: play.aimed, half: TONGUE_HALF }, SHOWS);
        }
        if since == SHOWS + 30 {
            play.each[play.body].what = GASPING;
            play.each[play.body].until = tick + GASP;
        }
    }
    if is(2) {
        if since == 0 {
            play.notes[0] += 1;
            for &n in &awake {
                play.each[n] = Default::default();
                play.runs[n].to = stone(m, play, n);
                arena.strike_there(play.runs[n].to, LANDS, CROUCHES);
            }
        }
        if since == CROUCHES - 40 {
            for &n in &awake {
                arena.take_the_pose(n, LEAPS);
            }
        }
        if (CROUCHES - 40..=CROUCHES).contains(&since) {
            let share = (since + 40 - CROUCHES) as f32 / 40.0;
            for &n in &awake {
                let (from, to) = (play.runs[n].at, play.runs[n].to);
                let at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
                arena.puts_a_body(n, at, to_the_pond(to), share < 1.0);
                if share >= 1.0 {
                    play.runs[n].at = to;
                }
            }
            if share >= 1.0 {
                (0..4).for_each(|n| play.runs[n].to = (0.0, 0.0));
            }
        }
    }
    if tick.is_multiple_of(9) && !(is(2) && since >= CROUCHES - 40) {
        for &n in &awake {
            let pose = match play.each[n].what {
                RINGING | WRONG => SWELLS,
                GASPING => GASPS,
                _ => SITS,
            };
            arena.take_the_pose(n, pose);
            let whose = is(1) && n == play.body || play.each[n].what == GASPING;
            if !whose {
                arena.puts_a_body(n, play.runs[n].at, to_the_pond(play.runs[n].at), false);
            }
        }
    }
}
