// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shadow Hands, level 64: two gloves before a lamp, that make beasts of shadow, and a shadow
//! bites. Not the hand: the lamp. One second of blue, and there is no light, no shadow, no late one
//! either; the hands grope about, their cuffs undone, until they strike a match, or one lights it again.

use super::{Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, speck};
use crate::footprint::Side;
use std::f32::consts::FRAC_PI_2;

const LEFT_SEAM: &str = "seam of the left glove";
const RIGHT_SEAM: &str = "seam of the right glove";
/// The second seam of each: only the last one shows its own.
const LEFT_BACK: &str = "back of the left glove";
const RIGHT_BACK: &str = "back of the right glove";
const OPEN: &[&str] = &[LEFT_SEAM, RIGHT_SEAM, LEFT_BACK, RIGHT_BACK];
const SEAMS: [&str; 2] = [LEFT_SEAM, RIGHT_SEAM];
const BACKS: [&str; 2] = [LEFT_BACK, RIGHT_BACK];
const LETTERS: [char; 2] = ['b', 'r'];
const LAMP: usize = 0;

/// The second seam is a speck where strengths are taken from: as strong as if it were whole.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 26.0,
        'g' => 56.0 * 235.0 / 9.0,
        _ => 10.5,
    }
}

fn glove(k: usize, within: crate::structure::Rect, on: usize) -> Vec<Piece> {
    vec![
        Piece::new(SEAMS[k], LETTERS[k], within, Role::Limb).of_body(on),
        // Gone with its glove, if that is the first to go.
        Piece::new(BACKS[k], 'g', within, Role::Core).hanging_on(SEAMS[k]).of_body(on),
        Piece::new(["left glove", "right glove"][k], '#', within, Role::Armor).hanging_on(SEAMS[k]).of_body(on),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-shadow-hands/", $file, ".txt"))
    };
}

/// With a speck of what a drawing does not show, so that the parts are the same.
fn left(rows: &[&str]) -> Vec<String> {
    with_specks(rows, LETTERS[0])
}

fn right(rows: &[&str]) -> Vec<String> {
    with_specks(rows, LETTERS[1])
}

fn with_specks(rows: &[&str], letter: char) -> Vec<String> {
    let mut all: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    speck(&mut all, letter);
    speck(&mut all, 'g');
    all
}

macro_rules! gloves {
    ($($name:ident $k:literal $reads:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: $reads,
                pivots: vec![(40.0, 30.0)],
                ..Blueprint::new(shape!($file), glove($k, ALL, 0), strength)
            },
            ..PLAIN
        };)*
    };
}
gloves! {
    LEFT_BIRD 0 left "shape-left-bird";
    LEFT_JAW 0 left "shape-left-jaw";
    LEFT_GROPES 0 left "shape-left-grope";
    LEFT_SHUT 0 left "shape";
    LEFT_GREEN 0 left "shape-left-green";
    LEFT_GREEN_DOG 0 left "shape-left-green-dog";
    LEFT_GREEN_BIRD 0 left "shape-left-green-bird";
    LEFT_GREEN_GROPES 0 left "shape-left-green-grope";
    LEFT_GREEN_LAMP 0 left "shape-left-green-lamp";
    LEFT_GREEN_BARE 0 left "shape-left-green-lamp-bare";
    RIGHT_BIRD 1 right "shape-right-bird";
    RIGHT_JAW 1 right "shape-right-jaw";
    RIGHT_GROPES 1 right "shape-right-grope";
    RIGHT_SHUT 1 right "shape-right";
    RIGHT_GREEN 1 right "shape-right-green";
    RIGHT_GREEN_DOG 1 right "shape-right-green-dog";
    RIGHT_GREEN_BIRD 1 right "shape-right-green-bird";
    RIGHT_GREEN_GROPES 1 right "shape-right-green-grope";
    RIGHT_GREEN_LAMP 1 right "shape-right-green-lamp";
    RIGHT_GREEN_BARE 1 right "shape-right-green-lamp-bare";
}
macro_rules! lamps {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                pivots: vec![(15.0, 15.0)],
                ..Blueprint::new(shape!($file), vec![Piece::new("lamp", '#', ALL, Role::Armor)], strength)
            },
            ..PLAIN
        };)*
    };
}
lamps! {
    LAMP_LIT "shape-lamp";
    LAMP_OUT "shape-lamp-out";
}
/// The drawings of a glove, by number; those with the green seam come five later.
const DOG: usize = 0;
const BIRD: usize = 1;
const JAW: usize = 2;
const GROPES: usize = 3;
const SHUT: usize = 4;
/// Of the last glove: shut, a dog, a bird, groping, the lamp in its fist, the same with its cuff undone.
const LAST: [usize; 6] = [5, 6, 7, 8, 9, 10];

const SIZE: (usize, usize) = (170, 120);
const AT: [(usize, usize); 3] = [(85, 16), (42, 76), (127, 76)];

pub(crate) static SHADOW_HANDS: Recipe = Recipe {
    name: "THE SHADOW HANDS",
    epithet: "not the hand",
    blueprint: || {
        let around = |(x, y): (usize, usize)| (x - 40, y - 30, x + 40, y + 42);
        let mut pieces = vec![Piece::new("lamp", '#', (60, 0, 110, 32), Role::Armor)];
        (0..2).for_each(|k| pieces.extend(glove(k, around(AT[k + 1]), k + 1)));
        Blueprint {
            in_order: true,
            reads: |lamp| {
                let mut all = Canvas::new(SIZE);
                all.lay(lamp, (15, 15), AT[LAMP]);
                all.lay(&left(&rows_of(shape!("shape-left-dog"))), (40, 30), AT[1]);
                all.lay(&right(&rows_of(shape!("shape-right-dog"))), (40, 30), AT[2]);
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape-lamp-shut"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-right-dog")),
    poses: &[
        (LAMP, &LAMP_LIT),
        (LAMP, &LAMP_OUT),
        (1, &LEFT_BIRD),
        (1, &LEFT_JAW),
        (1, &LEFT_GROPES),
        (1, &LEFT_SHUT),
        (1, &LEFT_GREEN),
        (1, &LEFT_GREEN_DOG),
        (1, &LEFT_GREEN_BIRD),
        (1, &LEFT_GREEN_GROPES),
        (1, &LEFT_GREEN_LAMP),
        (1, &LEFT_GREEN_BARE),
        (2, &RIGHT_BIRD),
        (2, &RIGHT_JAW),
        (2, &RIGHT_GROPES),
        (2, &RIGHT_SHUT),
        (2, &RIGHT_GREEN),
        (2, &RIGHT_GREEN_DOG),
        (2, &RIGHT_GREEN_BIRD),
        (2, &RIGHT_GREEN_GROPES),
        (2, &RIGHT_GREEN_LAMP),
        (2, &RIGHT_GREEN_BARE),
    ],
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[HANGS, DOG_COMES, HANGS, BIRD_COMES, HANGS, JAWS_COME] }],
    only_cores: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf { fair: true, ..NO_SHELTER },
    rule: Some(makes_shadows),
    ..PLAIN
};

const HANGS: Step = Step { lasts: 250, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const DOG_COMES: Step = Step { lasts: 330, moves: Move::Rule(1), warns: true, ..HANGS };
const BIRD_COMES: Step = Step { lasts: 400, moves: Move::Rule(2), warns: true, ..HANGS };
const JAWS_COME: Step = Step { lasts: 380, moves: Move::Rule(3), warns: true, ..HANGS };

const SHOWS: u64 = 171;
const JAWS_SHOW: u64 = 216;
const DOG_WIDE: f32 = 17.0;
const BIRD_WIDE: f32 = 30.0;
const BETWEEN_BIRDS: u64 = 108;
/// How wide the gap of the jaws is, where the thumbs are.
const GAP: f32 = 50.0;
/// Where the lamp is, and where the hands hang, from the middle of the room.
const LAMP_AT: (f32, f32) = (0.0, -70.0);
const HANDS_AT: [(f32, f32); 2] = [(-72.0, -26.0), (72.0, -26.0)];
/// How fast a hand goes, and gropes.
const GOES: f32 = 1.0;
const FEELS: f32 = 0.25;
/// What blows the lamp out, or lights it, in ticks of its wave near it; how much of it is forgotten.
const BLOWN: f32 = 38.0;
const LIT: f32 = 45.0;
const FORGETS: f32 = 0.994;
/// How long it stays out, if nobody lights it.
const DARK: u64 = 780;
/// How long it burns then, whatever reaches it: long enough for a shadow to come.
const BURNS: u64 = 540;
/// How worn the last seam is when it takes the lamp in its fist; how far before it that is.
const TAKES_THE_LAMP: f32 = 0.5;
const FIST: f32 = 26.0;

/// `prey`: how nearly blown out the lamp is, how nearly lit. `each[0].until`: that it is out for.
/// `notes[0]`: the hand that plays, from 1. `runs`: where each hand is.
fn makes_shadows(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = SHADOW_HANDS.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let there: Vec<usize> = (0..2).filter(|&k| arena.stands(SEAMS[k])).collect();
    let last = there.len() == 1;
    if play.runs[1].at == (0.0, 0.0) {
        for k in 0..2 {
            arena.takes_its_mark(play, k + 1);
        }
    }
    if step.is_none() || there.is_empty() {
        arena.light_the_fair(true);
        return;
    }
    let held = last && arena.wear_of(BACKS[there[0]]) > TAKES_THE_LAMP;
    let me = arena.player_soon_at(0);
    let lamp = if held {
        let (at, front) = (play.runs[there[0] + 1].at, arena.front_of(there[0] + 1));
        (at.0 + FIST * front.cos(), at.1 + FIST * front.sin())
    } else {
        arena.in_its_frame(LAMP_AT)
    };

    // Blue blows it out, red lights it.
    let is_out = tick < play.each[0].until;
    let near = |a: &Arena, color: std::ops::RangeInclusive<f32>| f32::from(u8::from(a.feels_there(lamp, 14.0, color)));
    play.prey.0 = (play.prey.0 + near(arena, 12.0..=19.0)) * FORGETS;
    play.prey.1 = (play.prey.1 + near(arena, 50.0..=80.0)) * FORGETS;
    if !is_out && play.prey.0 > BLOWN && tick > play.each[0].until + BURNS {
        play.each[0].until = tick + DARK;
        play.prey = (0.0, 0.0);
        arena.call_off_the_strikes();
    } else if is_out && play.prey.1 > LIT {
        play.each[0].until = tick;
        play.prey = (0.0, 0.0);
    }
    let is_out = tick < play.each[0].until;
    arena.light_the_fair(!is_out);

    // Who plays this time: by turns.
    if since == 0 && (is(1) || is(2)) {
        let next = (play.notes[0] as usize) % there.len();
        play.notes[0] = there[next] as i32 + 1;
    }
    let plays = |k: usize| !is_out && ((is(3) && !last) || ((is(1) || is(2)) && play.notes[0] == k as i32 + 1));
    let shows = if is(3) {
        JAWS_SHOW + 90
    } else if is(2) {
        SHOWS + 2 * BETWEEN_BIRDS
    } else {
        SHOWS + 100
    };

    let mut put = Vec::new();
    for &k in &there {
        let playing = plays(k) && since < shows;
        let pose = match () {
            _ if is_out => GROPES,
            _ if playing && is(1) => DOG,
            _ if playing && is(2) => BIRD,
            _ if playing => JAW,
            _ => SHUT,
        };
        let pose = match pose {
            _ if !last => pose,
            _ if held && !is_out => LAST[4 + usize::from(playing)],
            DOG => LAST[1],
            BIRD => LAST[2],
            GROPES => LAST[3],
            _ => LAST[0],
        };
        if tick.is_multiple_of(3) || since == 0 {
            arena.take_the_pose(k + 1, pose);
        }
        let bare = is_out || playing;
        let part = k + if last { 2 } else { 0 };
        for n in [k, k + 2] {
            (play.acts[n], play.bare[n]) = if n == part && bare { (tick, tick + 2) } else { (0, 0) };
        }
        // Where it goes, and what it faces.
        let at = play.runs[k + 1].at;
        let home = arena.in_its_frame(HANDS_AT[k]);
        let (to, speed) = match () {
            // Feeling about, away from the lamp that was.
            _ if is_out => (arena.spot_for(k + 1, arena.in_its_frame((HANDS_AT[k].0 * 0.8, 30.0))), FEELS),
            _ if held => {
                let far = (me.0 - at.0).hypot(me.1 - at.1).max(1.0);
                let near = (far - 92.0) / far;
                (arena.spot_for(k + 1, (at.0 + near * (me.0 - at.0), at.1 + near * (me.1 - at.1))), 0.5)
            }
            _ => (home, GOES),
        };
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let far = dx.hypot(dy);
        if far > 2.0 && !playing {
            let by = speed.min(far) / far;
            play.runs[k + 1].at = (at.0 + by * dx, at.1 + by * dy);
        }
        let down = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
        let front = arena.front_of(k + 1);
        let wants = match () {
            _ if is_out => front,
            _ if playing && is(3) => FRAC_PI_2 * down,
            _ => (me.1 - at.1).atan2(me.0 - at.0),
        };
        let off = crate::boss::drawing::turn(front, wants);
        // It has settled by the time its shadow does.
        let front = if playing && since > 60 { front } else { front + off.clamp(-0.06, 0.06) };
        put.push((k + 1, play.runs[k + 1].at, front));
    }
    if tick.is_multiple_of(3) {
        // The lamp turns its open side to who plays, or to the ship.
        if arena.has_a_body(LAMP) {
            if held {
                arena.send_away(LAMP);
            } else {
                let to = there.iter().find(|&&k| plays(k)).map_or(me, |&k| play.runs[k + 1].at);
                arena.take_the_pose(
                    LAMP,
                    if is_out {
                        2
                    } else if is(0) {
                        0
                    } else {
                        1
                    },
                );
                put.push((LAMP, lamp, (to.1 - lamp.1).atan2(to.0 - lamp.0)));
            }
        }
        arena.put_all(&put);
    }
    if is_out {
        return;
    }

    // The shadows.
    let k = (play.notes[0] - 1).max(0) as usize;
    if is(1) && since == 60 {
        let from = play.runs[k + 1].at;
        let ahead = arena.player_soon_at(30);
        arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, ahead), half: DOG_WIDE }, SHOWS);
    }
    if is(2) && since >= 30 && (since - 30).is_multiple_of(BETWEEN_BIRDS) && since < 30 + 3 * BETWEEN_BIRDS {
        arena.strike_the_player(BIRD_WIDE, 60, SHOWS);
    }
    if is(3) && since == 0 {
        if last {
            // One alone has only half a mouth: a dog, once more.
            let from = play.runs[there[0] + 1].at;
            arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, me), half: DOG_WIDE }, JAWS_SHOW);
            return;
        }
        let (wide, high) = arena.size_of_the_lair();
        let x = arena.as_in_its_frame(me).0;
        // The thumbs are not where one is, nor far.
        let gap = (x + if x > 0.0 { -62.0 } else { 62.0 }).clamp(-wide / 2.0 + GAP, wide / 2.0 - GAP);
        for (x0, x1) in [(-wide / 2.0, gap - GAP / 2.0), (gap + GAP / 2.0, wide / 2.0)] {
            let middle = (x0 + x1) / 2.0;
            let on = |y: f32| arena.in_its_frame((middle, y));
            let (from, to) = (on(-high / 2.0), on(high / 2.0));
            arena.call_strike(Zone::Lane { from, to, half: (x1 - x0) / 2.0 }, JAWS_SHOW);
        }
    }
}
