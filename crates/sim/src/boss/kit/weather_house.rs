// SPDX-License-Identifier: GPL-3.0-or-later
//! The Weather House, level 56, along a wall: two little figures on one beam. Over a wet yard he comes
//! out with his umbrella, over a dry one she does with her parasol; and what hurts one of them, fired
//! over the yard, sends that one back in.

use super::{Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};

const COAT: &str = "his coat";
const DRESS: &str = "her dress";
const FIGURES: &[&str] = &[COAT, DRESS];
const HE: usize = 1;
const SHE: usize = 2;
const CUCKOO: usize = 3;

fn strength(letter: char) -> f32 {
    if letter == 'b' { 62.0 } else { 24.0 }
}

fn figure(body: usize, within: crate::structure::Rect, on: usize) -> [Piece; 2] {
    let (name, letter, rest) = if body == HE { (COAT, 'r', "umbrella") } else { (DRESS, 'b', "parasol") };
    [
        Piece::new(name, letter, within, Role::Core).of_body(on),
        Piece::new(rest, '#', within, Role::Armor).hanging_on(name).of_body(on),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-weather-house/", $file, ".txt"))
    };
}

/// Indoors: two bits of what they wear are all one sees.
static HE_IN: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(18.0, 23.0)],
        ..Blueprint::new(shape!("shape-he-in"), figure(HE, ALL, 0).into(), strength)
    },
    ..PLAIN
};
static SHE_IN: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(15.0, 21.0)],
        ..Blueprint::new(shape!("shape-she-in"), figure(SHE, ALL, 0).into(), strength)
    },
    ..PLAIN
};

/// How large the drawing of all of it is; where the point of the house, of each figure, both out, and
/// of the bird are on it.
const SIZE: (usize, usize) = (168, 100);
const AT: [(usize, usize); 4] = [(84, 31), (24, 74), (144, 74), (84, 82)];

pub(crate) static WEATHER_HOUSE: Recipe = Recipe {
    name: "THE WEATHER HOUSE",
    epithet: "it rains, he comes out",
    blueprint: || {
        let mut pieces = vec![Piece::new("cuckoo", '#', (70, 66, 98, 100), Role::Armor).of_body(CUCKOO)];
        pieces.extend(figure(HE, (0, 51, 43, 100), HE));
        pieces.extend(figure(SHE, (128, 53, 168, 100), SHE));
        pieces.push(Piece::new("house", '#', ALL, Role::Armor));
        Blueprint {
            in_order: true,
            reads: |house| {
                let mut all = Canvas::new(SIZE);
                all.lay(house, AT[0], AT[0]);
                all.lay(&rows_of(shape!("shape-he")), (18, 23), AT[HE]);
                all.lay(&rows_of(shape!("shape-she")), (15, 21), AT[SHE]);
                all.lay(&rows_of(shape!("shape-cuckoo")), (13, 15), AT[CUCKOO]);
                all.rows()
            },
            away: &["cuckoo"],
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[(HE, &HE_IN), (SHE, &SHE_IN)],
    stages: &[
        Stage { standing: 2, pace: 1.0, steps: &[ACTS, RESTS, ACTS, RESTS, CHANGES] },
        Stage { standing: 0, pace: 1.0, steps: &[ACTS, RESTS, ACTS, RESTS, CHANGES] },
    ],
    along_a_wall: true,
    in_turn: FIGURES,
    room: RoomOf { storm: &[strip(Laid::Dry, (-12, -3), (12, 5))], ..NO_SHELTER },
    besides: Some(|play, _| {
        // The side the bird flies on, while it does.
        let side = if play.notes[2].abs() == 1 { -1.0 } else { 1.0 };
        Besides::Beam(play.notes[0] as f32 / SLIDES as f32, (play.each[0].what > 0).then_some((side, DOWN.0)))
    }),
    rule: Some(looks_at_the_sky),
    ..PLAIN
};

/// How far the beam slides, in cells; how far in front of the house one stands indoors, and how far
/// beside its middle.
const SLIDES: i32 = 26;
const DOOR: (f32, f32) = (60.0, 14.0);
/// How wet the yard has to be for him to come out; how dry, for her.
const WET: f32 = 0.65;
const DRY: f32 = 0.12;

const ACTS: Step = Step { lasts: 170, moves: Move::Rule(0), does: &[], open: FIGURES, warns: true, yields: false };
const RESTS: Step = Step { lasts: 400, moves: Move::Still, warns: false, ..ACTS };
/// The weather changes by itself.
const CHANGES: Step = Step { lasts: 420, moves: Move::Rule(1), warns: false, ..ACTS };
const DROP: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 30, bounces: 0 };
/// Her lane of sun: how wide on each side, and how long it shows.
const SUN: f32 = 17.0;
const SHOWS: u64 = 162;
/// The bird: how fast, how far from the middle of the room it flies down, and how long one sees it
/// before.
const FLIES: f32 = 1.1;
const DOWN: (f32, f32) = (22.0, 20.0);
const PEEPS: u64 = 180;

/// The share of the yard that is wet.
fn wetness(arena: &Arena) -> f32 {
    let (wet, all) = arena.hollow_ground().fold((0, 0), |(w, n), g| (w + u32::from(g.1), n + 1));
    wet as f32 / all.max(1) as f32
}

/// `notes`: how far the beam slid, his way above 0; the way the weather turns by itself; whose weather
/// it was last, above 0 for him, 1 or 2 for the side the bird flies on; who acts, 1 or -1. `each`: the
/// bird, since it peeped, and whether it flies next time.
fn looks_at_the_sky(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = WEATHER_HOUSE.step(*play).filter(|_| play.from <= tick);
    let (he, she) = (arena.stands(COAT), arena.stands(DRESS));
    // The beam: it hardly moves until the yard is one or the other.
    let wet = wetness(arena);
    let wants = match wet {
        w if w > WET && he && step.is_some() => SLIDES,
        w if w < DRY && she && step.is_some() => -SLIDES,
        _ => 0,
    };
    if tick.is_multiple_of(4) && play.notes[0] != wants {
        play.notes[0] += (wants - play.notes[0]).signum();
        let house = arena.as_in_its_frame(arena.point_of(0));
        let front = arena.front_of(0);
        for (body, side, out) in [(HE, -1.0, play.notes[0].max(0)), (SHE, 1.0, (-play.notes[0]).max(0))] {
            if arena.is_a_body_left(body) {
                arena.take_the_pose(body, usize::from(out < SLIDES / 2));
                let at = arena.in_its_frame((side * DOOR.0, house.1 + DOOR.1 + out as f32));
                arena.puts_a_body(body, at, front, false);
            }
        }
    }
    // Bare for as long as they are out.
    for (k, out) in [play.notes[0], -play.notes[0]].into_iter().enumerate() {
        (play.acts[k], play.bare[k]) = if out > SLIDES / 2 { (tick, tick + 2) } else { (0, 0) };
    }
    let Some(step) = step else { return };
    let since = tick - play.from;
    match step.moves {
        Move::Rule(0) if since == 0 && play.notes[0].abs() == SLIDES => {
            if play.notes[0] > 0 {
                play.notes[3] = 1;
            } else {
                play.notes[3] = -1;
                let (at, me) = (arena.point_of(SHE), arena.player_soon_at(90));
                let to = arena.on_to_the_wall(at, me);
                arena.call_strike(crate::arena::Zone::Lane { from: at, to, half: SUN }, SHOWS);
                play.aimed = to;
                play.left = at;
            }
        }
        Move::Rule(0) if since == SHOWS => {
            match play.notes[3] {
                1 if he => arena.fan_from_a_body(HE, (7, 0.3), DROP, 60),
                -1 => {
                    let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
                    let long = (x1 - x0).hypot(y1 - y0).max(1.0);
                    let aside = |p: (f32, f32)| ((p.0 - x0) * (y1 - y0) - (p.1 - y0) * (x1 - x0)).abs() / long;
                    arena.wet_the_ground(false, |p| aside(p) < SUN);
                }
                _ => {}
            }
            play.notes[3] = 0;
        }
        Move::Rule(1) => {
            if since == 0 {
                // With one left, it calls its own.
                play.notes[1] = if she && (!he || wet > (WET + DRY) / 2.0) { -1 } else { 1 };
            }
            // Here and there, more and more of it.
            let share = since as f32 / 360.0;
            let toss = |p: (f32, f32)| (p.0 * 0.137 + p.1 * 0.311).sin() * 43758.547;
            arena.wet_the_ground(play.notes[1] > 0, |p| toss(p).rem_euclid(1.0) < share);
        }
        _ => {}
    }
    // Sorry about it.
    let bird = play.each[0];
    if bird.what == 0 && wants != 0 && wants.signum() != play.notes[2].signum() {
        // The first weather of the fight is no change.
        let first = play.notes[2] == 0;
        let side = if arena.as_in_its_frame(arena.player_soon_at(0)).0 < 0.0 { 1 } else { 2 };
        play.notes[2] = wants.signum() * side;
        // One time out of two: it has to catch its breath.
        play.each[1].what ^= 1;
        if !first && play.each[1].what == 0 {
            play.each[0] = super::Does { what: 1, from: tick, until: 0 };
        }
    }
    let bird = play.each[0];
    if bird.what == 0 {
        return;
    }
    let (wide, high) = arena.size_of_the_lair();
    let x = if play.notes[2].abs() == 1 { -wide / 2.0 + DOWN.0 } else { wide / 2.0 - DOWN.0 };
    let (top, bottom) = (-high / 2.0 + DOWN.1, high / 2.0 - DOWN.1);
    let gone = (tick - bird.from).saturating_sub(PEEPS) as f32 * FLIES;
    let long = bottom - top;
    if tick == bird.from || (tick - bird.from).is_multiple_of(3) {
        let front = arena.front_of(0);
        let (y, way) =
            if gone < long { (top + gone, front) } else { (bottom - (gone - long), front + std::f32::consts::PI) };
        if gone > 2.0 * long {
            arena.send_away(CUCKOO);
            play.each[0].what = 0;
            return;
        }
        arena.puts_a_body(CUCKOO, arena.in_its_frame((x, y)), way, false);
        if gone > 0.0 {
            arena.run_over(CUCKOO, events);
        }
    }
}
