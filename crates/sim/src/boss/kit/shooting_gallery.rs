// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shooting Gallery, level 61, along a wall: tin ducks on a chain, that lie flat as soon as one
//! fires at them, and get up a while after one stopped. They watch the ship, not the late one: what
//! that one fires finds them up, and the duck it hits falls back into the chain, that jams.

use super::{Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::tuning::LATE_BY;

const DUCKS: [&str; 5] = ["blue duck", "green duck", "red duck", "second green duck", "second blue duck"];
const KEY: &str = "key";
const TARGETS: &[&str] = &[DUCKS[0], DUCKS[1], DUCKS[2], DUCKS[3], DUCKS[4], KEY];
const TIN: [&str; 6] = ["tin 1", "tin 2", "tin 3", "tin 4", "tin 5", "stem"];
const LETTERS: [char; 6] = ['b', 'g', 'r', 'g', 'b', 'r'];
/// The key, by its body.
const THE_KEY: usize = 6;

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 18.0,
        'g' => 32.0,
        _ => 7.5,
    }
}

fn target(k: usize, within: crate::structure::Rect, on: usize) -> [Piece; 2] {
    [
        Piece::new(TARGETS[k], LETTERS[k], within, Role::Core).of_body(on),
        Piece::new(TIN[k], '#', within, Role::Armor).hanging_on(TARGETS[k]).of_body(on),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-shooting-gallery/", $file, ".txt"))
    };
}

/// Where the point of a duck, and of the key, are in their drawings.
const DUCK: (usize, usize) = (22, 23);
const STEM: (usize, usize) = (14, 17);

/// The other drawings of a duck, or of the key: laid flat, then back, or on edge.
macro_rules! poses {
    ($($name:ident $k:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                pivots: vec![if $k == 5 { (14.0, 17.0) } else { (22.0, 23.0) }],
                ..Blueprint::new(shape!($file), target($k, ALL, 0).into(), strength)
            },
            ..PLAIN
        };)*
    };
}
poses! {
    BLUE_FLAT 0 "shape-duck-blue-flat";
    BLUE_BACK 0 "shape-duck-blue-back";
    GREEN_FLAT 1 "shape-duck-green-flat";
    GREEN_BACK 1 "shape-duck-green-back";
    RED_FLAT 2 "shape-duck-red-flat";
    RED_BACK 2 "shape-duck-red-back";
    GREEN_2_FLAT 3 "shape-duck-green-flat";
    GREEN_2_BACK 3 "shape-duck-green-back";
    BLUE_2_FLAT 4 "shape-duck-blue-flat";
    BLUE_2_BACK 4 "shape-duck-blue-back";
    KEY_FLAT 5 "shape-key-flat";
    KEY_EDGE 5 "shape-key-edge";
}
const FLAT: usize = 1;
const BACK: usize = 2;

/// Nobody is out at first.
const AWAY: &[&str] =
    &[DUCKS[0], TIN[0], DUCKS[1], TIN[1], DUCKS[2], TIN[2], DUCKS[3], TIN[3], DUCKS[4], TIN[4], KEY, TIN[5]];

/// The drawing of all of it: the stall, and before it, well apart, a duck of each and the key; where
/// the point of each is on it.
const SIZE: (usize, usize) = (246, 152);
const AT: [(usize, usize); 7] = [(123, 24), (43, 80), (83, 80), (123, 80), (163, 80), (203, 80), (123, 130)];
/// How deep the stall is behind the ducks: what is in front of that, in its drawing, is painted.
const TROUGH: usize = 9;
/// The posts at its ends: a duck goes under one, or comes out of it.
const POSTS: (usize, usize) = (41, 205);

pub(crate) static SHOOTING_GALLERY: Recipe = Recipe {
    name: "THE SHOOTING GALLERY",
    epithet: "they only watch one of you",
    blueprint: || {
        let around = |(x, y): (usize, usize), p: (usize, usize), (w, h): (usize, usize)| {
            (x - p.0, y - p.1, x - p.0 + w, y - p.1 + h)
        };
        let mut pieces = Vec::new();
        for (k, at) in AT[1..6].iter().enumerate() {
            pieces.extend(target(k, around(*at, DUCK, (44, 42)), k + 1));
        }
        pieces.extend(target(5, around(AT[THE_KEY], STEM, (28, 29)), THE_KEY));
        pieces.push(Piece::new("stall", '#', (0, 0, 246, 48), Role::Armor));
        Blueprint {
            in_order: true,
            reads: |stall| {
                // The ducks go along the trough: only its back and its posts are there.
                let of_wood = |(y, row): (usize, &&str)| -> String {
                    let kept = |x: usize| y < TROUGH || x < POSTS.0 || x >= POSTS.1;
                    row.chars().enumerate().map(|(x, c)| if kept(x) { c } else { '.' }).collect()
                };
                let stall: Vec<String> = stall.iter().enumerate().map(of_wood).collect();
                let stall: Vec<&str> = stall.iter().map(String::as_str).collect();
                let mut all = Canvas::new(SIZE);
                all.lay(&stall, AT[0], AT[0]);
                let ducks = [
                    shape!("shape-duck-blue"),
                    shape!("shape-duck-green"),
                    shape!("shape-duck-red"),
                    shape!("shape-duck-green"),
                    shape!("shape-duck-blue"),
                ];
                ducks.iter().zip(&AT[1..6]).for_each(|(d, at)| all.lay(&rows_of(d), DUCK, *at));
                all.lay(&rows_of(shape!("shape-key")), STEM, AT[THE_KEY]);
                all.rows()
            },
            away: AWAY,
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (1, &BLUE_FLAT),
        (1, &BLUE_BACK),
        (2, &GREEN_FLAT),
        (2, &GREEN_BACK),
        (3, &RED_FLAT),
        (3, &RED_BACK),
        (4, &GREEN_2_FLAT),
        (4, &GREEN_2_BACK),
        (5, &BLUE_2_FLAT),
        (5, &BLUE_2_BACK),
        (THE_KEY, &KEY_FLAT),
        (THE_KEY, &KEY_EDGE),
    ],
    stages: &[
        Stage { standing: 5, pace: 1.0, steps: &[CORKS, LOOKS, GUN, RESTS] },
        Stage { standing: 2, pace: 1.0, steps: &[CORKS, LOOKS, GUN, RESTS, LEAVE, RESTS] },
        Stage { standing: 0, pace: 1.0, steps: &[CORKS, LOOKS, GUN, RESTS] },
    ],
    along_a_wall: true,
    in_turn: TARGETS,
    room: RoomOf { fair: true, ..NO_SHELTER },
    rule: Some(minds_the_counter),
    ..PLAIN
};

/// Five barrels come up, then their corks pop out, hang there, and fly.
const CORKS: Step = Step { lasts: 170, moves: Move::Rule(0), does: &[], open: TARGETS, warns: true, yields: false };
/// They look at the smoke, and mind nothing else.
const LOOKS: Step = Step { lasts: 370, moves: Move::Rule(1), warns: false, ..CORKS };
/// The gun on its chain stops swinging, then fires down a lane.
const GUN: Step = Step { lasts: 170, moves: Move::Rule(2), ..CORKS };
const RESTS: Step = Step { lasts: 380, moves: Move::Still, warns: false, ..CORKS };
/// A row of ducklings leaves by the hatches, and crosses the room.
const LEAVE: Step = Step { lasts: 210, moves: Move::Rule(3), ..CORKS };

const CORK: Shot = Shot { color: 1, speed: 0.9, radius: 4.0, waits: 50, bounces: 0 };
const DUCKLING: Shot = Shot { color: 0, speed: 0.8, radius: 7.0, waits: 198, bounces: 0 };
/// How long each act shows; half the width of the lane of the gun.
const SHOWS: u64 = 162;
/// The corks are out sooner: they hang a while.
const POPS: u64 = 112;
const LANE: f32 = 17.0;

/// How long the chain takes to come round, in ticks: as long as the late one is late, so that what one
/// fired at is there again for it. How far apart the ducks are on it, how long it is, and how far from
/// the middle one still sees them. Every so many ticks, they are put a little farther.
const ROUND: i32 = LATE_BY as i32;
const EVERY: u64 = 4;
const APART: i32 = 40;
const LOOP: i32 = 200;
const SEEN: i32 = 60;
/// How far before the point of the stall that of a duck is.
const BEFORE: f32 = 17.0;
/// For how long after the last shot at them they lie flat; how long they look at the smoke, how long
/// the chain is jammed.
const FEARS: u64 = 180;
const GULLIBLE: u64 = 340;
const JAMS: i32 = 680;
/// What a hit has to take off a duck, in thousandths of it, for it to fall back.
const TOPPLES: i32 = 25;

/// `notes`: for how many ticks the chain went, of a round; the tick it is no longer jammed at; how worn they all were as they
/// got up; who fell back, from 1. `each[0]`: `from`, the last tick one fired at them.
fn minds_the_counter(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let (stall, front) = (arena.as_in_its_frame(arena.point_of(0)), arena.front_of(0));
    // Whoever fires toward the wall they are along.
    let p = arena.player_soon_at(0);
    let (_, y) = arena.as_in_its_frame((p.0 + 10.0 * arena.player().aim().0, p.1 + 10.0 * arena.player().aim().1));
    if !events.fired.is_empty() && y < arena.as_in_its_frame(p).1 - 2.0 {
        play.each[0].from = tick;
    }
    let step = SHOOTING_GALLERY.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let jammed = (tick as i32) < play.notes[1];
    let looks = is(1) && since < GULLIBLE;
    let lies = !jammed && !looks && play.each[0].from > 0 && tick < play.each[0].from + FEARS;
    let left: Vec<usize> = (1..=5).filter(|&b| arena.is_a_body_left(b)).collect();

    // Hit by who they do not watch, one falls back into the chain.
    let worn = |arena: &Arena| -> i32 { TARGETS.iter().map(|name| (1000.0 * arena.wear_of(name)) as i32).sum() };
    let now = worn(arena);
    if jammed || lies || looks {
        play.notes[2] = now;
    } else if now > play.notes[2] + TOPPLES {
        play.notes[1] = tick as i32 + JAMS;
        play.notes[2] = now;
        // The one that is the most worn.
        let most =
            left.iter().max_by(|&&a, &&b| arena.wear_of(TARGETS[a - 1]).total_cmp(&arena.wear_of(TARGETS[b - 1])));
        play.notes[3] = most.map_or(0, |&b| b as i32);
    }
    if !jammed {
        play.notes[3] = 0;
    }

    if !jammed {
        play.notes[0] = (play.notes[0] + 1) % ROUND;
    }
    if tick.is_multiple_of(EVERY) {
        for b in 1..=5usize {
            let went = play.notes[0] * LOOP / ROUND;
            let x = (went + APART * (b as i32 - 1)).rem_euclid(LOOP) - LOOP / 2;
            let there = left.contains(&b) && x.abs() <= SEEN;
            if there {
                let pose = if play.notes[3] == b as i32 { BACK } else { usize::from(lies) * FLAT };
                arena.take_the_pose(b, pose);
                arena.puts_a_body(b, arena.in_its_frame((x as f32, stall.1 + BEFORE)), front, false);
            } else if arena.has_a_body(b) {
                arena.send_away(b);
            }
            (play.acts[b - 1], play.bare[b - 1]) = if there && !lies { (tick, tick + EVERY + 1) } else { (0, 0) };
        }
        // The key, once nobody hides it: it turns, and shows its edge half of the time.
        if left.is_empty() && arena.is_a_body_left(THE_KEY) {
            let edge = !jammed && !looks && (tick / 270) % 2 == 1;
            arena.take_the_pose(
                THE_KEY,
                if lies {
                    FLAT
                } else if edge {
                    BACK
                } else {
                    0
                },
            );
            arena.puts_a_body(THE_KEY, arena.in_its_frame((0.0, stall.1 + BEFORE)), front, false);
            (play.acts[5], play.bare[5]) = if lies || edge { (0, 0) } else { (tick, tick + EVERY + 1) };
        }
    }

    if since == 0 && is(2) {
        // From the end of the counter that is the nearer to where they will be.
        let me = arena.player_soon_at(80);
        let side = if arena.as_in_its_frame(me).0 < 0.0 { -1.0 } else { 1.0 };
        let from = arena.in_its_frame((side * 100.0, stall.1 + 26.0));
        arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, me), half: LANE }, SHOWS);
    }
    if since == POPS && is(0) {
        // One from each barrel, the middle one at them.
        let me = arena.as_in_its_frame(arena.player_soon_at(40));
        for k in -2..=2 {
            let from = (30.0 * k as f32, stall.1 + 40.0);
            let toward = (me.1 - from.1).max(20.0).atan2(me.0) - 0.16 * k as f32;
            let to = (from.0 + 50.0 * toward.cos(), from.1 + 50.0 * toward.sin());
            arena.throw_there(arena.in_its_frame(from), arena.in_its_frame(to), CORK);
        }
    }
    if since == 0 && is(3) {
        // Wall to wall, but for two that are missing: not where one is.
        let (wide, _) = arena.size_of_the_lair();
        let me = arena.as_in_its_frame(arena.player_soon_at(0)).0;
        let count = (wide / 26.0) as i32;
        let gap = if me < 0.0 { count * 2 / 3 } else { count / 3 } + (tick / 7 % 3) as i32 - 1;
        for k in (0..count).filter(|k| (k - gap).abs() > 0 && *k != gap + 1) {
            let from = (-wide / 2.0 + 13.0 + 26.0 * k as f32, stall.1 + 44.0);
            arena.throw_there(arena.in_its_frame(from), arena.in_its_frame((from.0, from.1 + 50.0)), DUCKLING);
        }
    }
}
