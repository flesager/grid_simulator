// SPDX-License-Identifier: GPL-3.0-or-later
//! Narcissus, level 70, the last of the fair: a statue that only looks at himself in his pool. Called, he
//! turns to whoever called last; he sings, and wants to be answered by two voices at once, one on each
//! side; and what gets up from the pool in the end is his own late one, that has his heart.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::{HALF_FORGETS, LATE_BY, RECEIVER_MEMORY};
use std::f32::consts::{PI, TAU};

const CLASP: &str = "clasp of his cloak";
const RED_EAR: &str = "red ear";
const BLUE_EAR: &str = "blue ear";
const HEART: &str = "heart";
const OPEN: &[&str] = &[CLASP, RED_EAR, BLUE_EAR, HEART];
const HE: usize = 0;
const THE_OTHER: usize = 1;
/// Where each part of him is, in all his drawings.
const CLASP_AT: Rect = (28, 19, 49, 38);
const RED_AT: Rect = (4, 24, 28, 58);
const BLUE_AT: Rect = (49, 30, 70, 53);

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 32.0,
        'g' => 60.0,
        _ => 12.0,
    }
}

fn his(within: impl Fn(Rect) -> Rect) -> Vec<Piece> {
    vec![
        Piece::new(CLASP, 'b', within(CLASP_AT), Role::Limb),
        Piece::new(RED_EAR, 'r', within(RED_AT), Role::Limb),
        Piece::new(BLUE_EAR, 'b', within(BLUE_AT), Role::Limb),
    ]
}

fn marble(within: Rect) -> Vec<Piece> {
    vec![Piece::new("marble", '#', within, Role::Armor), Piece::new("his mirror", 'm', within, Role::Armor)]
}

fn of_the_other(within: Rect, on: usize) -> Vec<Piece> {
    vec![
        Piece::new(HEART, 'g', within, Role::Core).of_body(on),
        Piece::new("its arms", '#', within, Role::Armor).of_body(on),
        Piece::new("its mirror", 'm', within, Role::Armor).of_body(on),
    ]
}

/// The three parts of him in every drawing: a speck, where one does not show; and one of a mirror.
fn him(rows: &[&str]) -> Vec<String> {
    let mut all: Vec<Vec<u8>> = rows.iter().map(|r| r.as_bytes().to_vec()).collect();
    let mut put = |letter: u8, (x0, y0, x1, y1): Rect| {
        if (y0..y1).any(|y| (x0..x1).any(|x| all[y][x] == letter)) {
            return;
        }
        let solid = |&(x, y): &(usize, usize)| (y..y + 3).all(|y| (x..x + 3).all(|x| matches!(all[y][x], b'#' | b'o')));
        let places = (y0..y1 - 3).flat_map(|y| (x0..x1 - 3).map(move |x| (x, y)));
        let (x, y) = places.into_iter().find(solid).unwrap_or(((x0 + x1) / 2 - 1, (y0 + y1) / 2 - 1));
        all[y..y + 3].iter_mut().for_each(|row| row[x..x + 3].fill(letter));
    };
    put(b'b', CLASP_AT);
    put(b'r', RED_AT);
    put(b'b', BLUE_AT);
    put(b'm', (30, 60, 46, 78));
    all.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-narcissus/", $file, ".txt"))
    };
}
macro_rules! his_poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: him,
                pivots: vec![(38.0, 42.0)],
                ..Blueprint::new(shape!($file), his(|r| r).into_iter().chain(marble(ALL)).collect(), strength)
            },
            ..PLAIN
        };)*
    };
}
his_poses! {
    BENT "shape";
    CALLED "shape-called";
    DEAF "shape-deaf";
    SINGS "shape-sings";
    SINGS_RED "shape-sings-red";
    SINGS_BLUE "shape-sings-blue";
    HEART_RED "shape-heart-red";
    HEART_BLUE "shape-heart-blue";
    LOOKS "shape-looks";
    WEEPS "shape-weeps";
    STILL "shape-still";
}
static MIRROR_DOWN: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(38.0, 42.0)],
        ..Blueprint::new(shape!("shape-other-down-body"), of_the_other(ALL, 0), strength)
    },
    ..PLAIN
};
const BOTH_HANDS: usize = 0;
const IS_BENT: usize = 1;
const IS_CALLED: usize = 2;
const IS_DEAF: usize = 3;
const HE_SINGS: usize = 4;
const HAND_ON_HEART: usize = 7;
const LAST_LOOK: usize = 9;
const HE_WEEPS: usize = 10;
const IS_STILL: usize = 11;

const POINT: (usize, usize) = (38, 42);
const SIZE: (usize, usize) = (160, 90);
const AT: [(usize, usize); 2] = [POINT, (120, 42)];

pub(crate) static NARCISSUS: Recipe = Recipe {
    name: "NARCISSUS",
    epithet: "he never answered anyone",
    blueprint: || {
        let mut pieces = his(|r| r);
        pieces.extend(marble((0, 0, 78, 90)));
        pieces.extend(of_the_other((78, 0, 160, 90), THE_OTHER));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&him(rows), POINT, AT[HE]);
                all.lay(&rows_of(shape!("shape-other-body")), POINT, AT[THE_OTHER]);
                all.rows()
            },
            away: &[HEART, "its arms", "its mirror"],
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape-heart"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-sings")),
    poses: &[
        (HE, &BENT),
        (HE, &CALLED),
        (HE, &DEAF),
        (HE, &SINGS),
        (HE, &SINGS_RED),
        (HE, &SINGS_BLUE),
        (HE, &HEART_RED),
        (HE, &HEART_BLUE),
        (HE, &LOOKS),
        (HE, &WEEPS),
        (HE, &STILL),
        (THE_OTHER, &MIRROR_DOWN),
    ],
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[STROLLS, THROWS, STROLLS, PLANTS, STROLLS, CRIES] }],
    aside: &[STAYS_OPEN, IS_ANSWERED],
    keeps_aside: true,
    only_cores: true,
    back: ORBIT,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf { fair: true, larger: true, hole: Some(POOL), ..NO_SHELTER },
    rule: Some(looks_at_himself),
    besides: Some(|play, _| Besides::Pool {
        weeps: NARCISSUS.step(*play).is_some_and(|s| s.moves == CRIES.moves),
        image: play.each[2].from == 0,
        lowers: play.notes[1] > 0,
    }),
    ..PLAIN
};

/// He goes round his pool; or sings, in the second stage.
const STROLLS: Step = Step { lasts: 700, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const THROWS: Step = Step { lasts: 300, moves: Move::Rule(1), warns: true, ..STROLLS };
const PLANTS: Step = Step { lasts: 330, moves: Move::Rule(2), warns: true, ..STROLLS };
const CRIES: Step = Step { lasts: 230, moves: Move::Rule(3), warns: true, ..STROLLS };
/// Called by somebody else than who hit his clasp.
const STAYS_OPEN: Step = Step { lasts: 810, moves: Move::Rule(4), ..STROLLS };
/// By two voices at once.
const IS_ANSWERED: Step = Step { lasts: 900, moves: Move::Rule(5), ..STROLLS };

/// The pool; how far from its middle he goes round it, and how fast, in cells a tick.
const POOL: f32 = 42.0;
const ORBIT: f32 = 76.0;
const WALK: f32 = 0.5;
const SHOWS: u64 = 171;
const MIRROR: f32 = 13.0;
const BACK_AGAIN: u64 = 110;
const FLOWER: f32 = 28.0;
const TEAR: Shot = Shot { color: 0, speed: 0.7, radius: 4.0, waits: 40, bounces: 1 };
/// How long he looks at who called; how long his cloak flutters once he turned back; how long after a
/// call of the late one his clasp may be hit.
const LISTENS: u64 = 780;
const FLUTTERS: u64 = 330;
const ALL_EARS: u64 = 110;
const SLIPS_AT: i32 = 20;
/// How long a song lasts, of those of a stroll; what it takes to fill an ear.
const SONG: std::ops::Range<u64> = 60..660;
const FILLS: [f32; 2] = [0.0011, 0.0011];
/// In the last stage: he walks so long, then admires himself so long, over and over.
const WALKS: u64 = 780;
const ADMIRES: u64 = 420;
/// For how long after it stopped the other one lowers its mirror.
const LOWERS: std::ops::Range<u64> = 150..420;

/// How far round he went, in radians, so many ticks after the last stage began.
fn round_by(t: u64) -> f32 {
    let whole = WALKS + ADMIRES;
    (t / whole * WALKS + (t % whole).min(WALKS)) as f32 * WALK / ORBIT
}

/// `prey`: how full each ear is, the red one first. `each[0]`: `from`, the last call, `what` 1 by the
/// ship, 2 by the late one; `each[1].from`: when he will look at himself again,
/// `until` the last call of the late one; `each[2].from`: the
/// tick the last stage began. `left`: how worn each ear was a tick ago. `aimed`: where the last call came from; `swings`: his place round the
/// pool, in radians; `notes`: how worn his clasp was; whether the other one lowers its mirror.
fn looks_at_himself(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = NARCISSUS.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let c = arena.middle_of_the_lair();
    let (clasp, red, blue) = (arena.stands(CLASP), arena.stands(RED_EAR), arena.stands(BLUE_EAR));
    let stage = if clasp {
        0
    } else if red || blue {
        1
    } else {
        2
    };
    let me = arena.player_soon_at(0);
    if step.is_none() {
        let at = arena.point_of(HE);
        play.swings = (at.1 - c.1).atan2(at.0 - c.0);
        arena.take_the_pose(HE, IS_BENT);
        return;
    }
    if stage == 2 {
        return the_other_gets_up(arena, play, tick, since, c);
    }

    // Whoever called last, of the two.
    let mut called = None;
    if let Some(shot) = events.fired.last() {
        called = Some((1, shot.at));
    } else if let Some(shot) = events.fired_late.last() {
        called = Some((2, shot.at));
    }
    if let Some((who, at)) = called.filter(|_| stage == 0 && !is(4)) {
        play.each[0] = super::Does { what: who, from: tick, until: 0 };
        play.aimed = (at.0 as f32, at.1 as f32);
        play.each[1].from = tick + LISTENS;
    }
    let listens = stage == 0 && play.each[0].from > 0 && tick < play.each[0].from + LISTENS;
    let flutters =
        stage == 0 && play.each[1].from > 0 && (play.each[1].from..play.each[1].from + FLUTTERS).contains(&tick);
    let sings = stage == 1 && is(0) && SONG.contains(&since);

    // His clasp, hit by one while he listens to the other.
    let worn = (1000.0 * arena.wear_of(CLASP)) as i32;
    if stage == 0 && !is(4) {
        let fooled = play.each[0].from > 0 && play.each[1].until > 0 && tick < play.each[1].until + ALL_EARS;
        if play.each[0].what == 2 {
            play.each[1].until = play.each[0].from;
        }
        if fooled && worn > play.notes[0] + SLIPS_AT {
            play.notes[0] = worn;
            play.begins(ASIDE, tick, STAYS_OPEN.lasts);
            return;
        }
        if !fooled {
            play.notes[0] = worn;
        }
    }

    // His ears, two halves of a mask.
    if sings {
        let mut felt = [play.prey.0, play.prey.1];
        for (k, name) in [RED_EAR, BLUE_EAR].into_iter().enumerate() {
            let now = arena.wear_of(name) - [play.left.0, play.left.1][k];
            felt[k] = (felt[k] * RECEIVER_MEMORY + now.max(0.0) / FILLS[k]).min(1.05);
        }
        // One voice alone hardly wounds him.
        play.left = (arena.wear_of(RED_EAR), arena.wear_of(BLUE_EAR));
        play.prey = (felt[0], felt[1]);
        let on = [felt[0] > HALF_FORGETS || !red, felt[1] > HALF_FORGETS || !blue];
        if on == [true, true] {
            play.prey = (0.0, 0.0);
            play.begins(ASIDE + 1, tick, IS_ANSWERED.lasts);
            return;
        }
    } else {
        play.prey = (0.0, 0.0);
        play.left = (arena.wear_of(RED_EAR), arena.wear_of(BLUE_EAR));
    }

    let bare = [
        stage == 0 && (listens || flutters || is(4)),
        stage == 1 && red && (sings || is(5)),
        stage == 1 && blue && (sings || is(5)),
        false,
    ];
    for (k, bare) in bare.into_iter().enumerate() {
        (play.acts[k], play.bare[k]) = if bare { (tick, tick + 2) } else { (0, 0) };
    }

    // Where he is, and what he looks at.
    let strolls = is(0) && !listens && !sings && !flutters;
    if strolls {
        // Against who goes round him.
        let ship = (me.1 - c.1).atan2(me.0 - c.0);
        let way = if turn(play.swings, ship) > 0.0 { -1.0 } else { 1.0 };
        play.swings += way * WALK / ORBIT;
    }
    if tick.is_multiple_of(3) {
        let pose = match () {
            _ if is(4) || listens || flutters => IS_CALLED,
            _ if is(5) => {
                if red && blue {
                    BOTH_HANDS
                } else if red {
                    HAND_ON_HEART
                } else {
                    HAND_ON_HEART + 1
                }
            }
            _ if sings => {
                HE_SINGS
                    + if red && blue {
                        0
                    } else if red {
                        1
                    } else {
                        2
                    }
            }
            _ if is(1) => LAST_LOOK,
            _ if is(3) => HE_WEEPS,
            _ if stage == 1 => IS_DEAF,
            _ => IS_BENT,
        };
        arena.take_the_pose(HE, pose);
        let at = (c.0 + ORBIT * play.swings.cos(), c.1 + ORBIT * play.swings.sin());
        let wants = match () {
            _ if listens => (play.aimed.1 - at.1).atan2(play.aimed.0 - at.0),
            _ if is(4) || is(5) || sings && since > SONG.start + 40 => arena.front_of(HE),
            _ if is(1) => (me.1 - at.1).atan2(me.0 - at.0),
            _ => play.swings + PI,
        };
        let front = arena.front_of(HE);
        let front = front + turn(front, wants).clamp(-0.12, 0.12);
        arena.put_all(&[(HE, at, front)]);
    }
    does(arena, play, since, c, stage);
}

/// What he throws, plants and weeps; and in the last stage once more, so many ticks later.
fn does(arena: &mut Arena, play: &mut Play, since: u64, c: (f32, f32), stage: usize) {
    let Some(step) = NARCISSUS.step(*play) else { return };
    let twice: &[u64] = if stage == 2 { &[0, LATE_BY as u64] } else { &[0] };
    let him = arena.point_of(HE);
    match step.moves {
        Move::Rule(1) if since == 0 => {
            let to = arena.on_to_the_wall(him, arena.player_soon_at(50));
            for later in twice {
                for back in [0, BACK_AGAIN] {
                    arena.call_strike(Zone::Lane { from: him, to, half: MIRROR }, SHOWS + back + later);
                }
            }
        }
        Move::Rule(2) if since.is_multiple_of(80) && since < 240 => {
            let at = arena.player_soon_at(60);
            for later in twice {
                arena.strike_there(at, FLOWER, SHOWS + later);
            }
        }
        Move::Rule(3) if since == SHOWS => {
            // All round the pool, but behind him.
            let behind = (him.1 - c.1).atan2(him.0 - c.0);
            for k in 0..12 {
                let angle = k as f32 * TAU / 12.0;
                if turn(behind, angle).abs() > 0.45 {
                    let (sin, cos) = angle.sin_cos();
                    let on = |far: f32| (c.0 + far * cos, c.1 + far * sin);
                    arena.throw_there(on(POOL + 4.0), on(POOL + 40.0), TEAR);
                }
            }
        }
        _ => {}
    }
}

/// He is only marble now; what got up from the pool goes where he went, and stops where he stopped.
fn the_other_gets_up(arena: &mut Arena, play: &mut Play, tick: u64, since: u64, c: (f32, f32)) {
    if play.aside().is_some() {
        play.until = tick;
    }
    if play.each[2].from == 0 {
        play.each[2].from = tick;
    }
    let gone = tick - play.each[2].from;
    let at = |t: u64| {
        let angle = play.swings + round_by(t);
        ((c.0 + ORBIT * angle.cos(), c.1 + ORBIT * angle.sin()), angle)
    };
    let late = gone.checked_sub(LATE_BY as u64);
    let stopped = late.map(|t| t % (WALKS + ADMIRES)).and_then(|t| t.checked_sub(WALKS));
    let lowers = stopped.is_some_and(|t| LOWERS.contains(&t));
    play.notes[1] = i32::from(lowers);
    if tick.is_multiple_of(3) {
        let (his, angle) = at(gone);
        arena.take_the_pose(HE, IS_STILL);
        arena.put_all(&[(HE, his, angle + PI)]);
        if let Some(t) = late {
            let (its, _) = at(t);
            let (to, front) = (arena.nearer_of_two(its), arena.front_of(THE_OTHER));
            let there = arena.has_a_body(THE_OTHER);
            let wants = (to.1 - its.1).atan2(to.0 - its.0);
            let front = if there { front + turn(front, wants).clamp(-0.09, 0.09) } else { wants };
            if there {
                arena.take_the_pose(THE_OTHER, usize::from(lowers));
            }
            arena.puts_a_body(THE_OTHER, its, front, false);
        }
    }
    for k in 0..4 {
        (play.acts[k], play.bare[k]) = if k == 3 && late.is_some() { (tick, tick + 2) } else { (0, 0) };
    }
    does(arena, play, since, c, 2);
}
