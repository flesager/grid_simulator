// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ship of Theseus, level 95: two hulls, and six planks between them. One broken loose is not broken: it
//! flies over to the other ship, and is nailed on there. In the air it belongs to neither: hit it then.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, on};
use crate::arena::{Arena, Events, Plank, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Canvas, Piece, rows as rows_of, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Six planks, blue, red and green, one to the front and one to the back of each hull; then what is left.
const PLANKS: [&str; 6] =
    ["blue plank", "other blue plank", "red plank", "other red plank", "green plank", "other green plank"];
const KEELSON: &str = "keelson";
/// Their places on a hull, from its point, front downward.
const PLACES: [(f32, f32); 6] = [(-28.0, 12.0), (-28.0, -12.0), (1.0, 14.0), (1.0, -14.0), (30.0, 13.0), (30.0, -13.0)];
const LETTERS: [char; 6] = ['b', 'b', 'r', 'r', 'g', 'g'];
const COLORS: [usize; 6] = [0, 0, 2, 2, 1, 1];

const SHIPS: [(usize, usize); 2] = [(65, 37), (65, 112)];
const SIZE: (usize, usize) = (130, 150);
/// Specks for the planks, in the hull of the first.
const SPECKS: [Rect; 6] =
    [(2, 26, 26, 34), (2, 40, 26, 50), (104, 26, 128, 34), (104, 40, 128, 50), (2, 32, 26, 42), (104, 32, 128, 42)];
const KEEL: Rect = (30, 24, 100, 50);

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-ship-of-theseus/", $file, ".txt"))
    };
}

/// Without her oars, that are no body.
fn hull(rows: &[&str]) -> Vec<String> {
    let is_oar = |y: usize| !(13..=61).contains(&y);
    rows.iter().enumerate().map(|(y, r)| if is_oar(y) { ".".repeat(r.len()) } else { r.replace('r', "o") }).collect()
}

fn first(rows: &[&str]) -> Vec<String> {
    let rows = hull(rows);
    let parts: Vec<(char, Rect)> = (0..6).map(|k| (LETTERS[k], SPECKS[k])).collect();
    with_specks_in(&rows.iter().map(String::as_str).collect::<Vec<_>>(), &parts)
}

fn planks() -> Vec<Piece> {
    (0..6).map(|k| Piece::new(PLANKS[k], LETTERS[k], SPECKS[k], Role::Limb)).collect()
}

pub(crate) static SHIP_OF_THESEUS: Recipe = Recipe {
    name: "THE SHIP OF THESEUS",
    epithet: "which one is it?",
    blueprint: || {
        let mut pieces = planks();
        pieces.push(Piece::new(KEELSON, 'r', KEEL, Role::Core));
        pieces.push(Piece::new("hull", '#', (0, 0, SIZE.0, 74), Role::Armor));
        pieces.push(Piece::new("other hull", '#', (0, 74, SIZE.0, SIZE.1), Role::Armor).of_body(1));
        Blueprint {
            in_order: true,
            reads: |_| {
                let mut all = Canvas::new(SIZE);
                let mut one = first(&rows_of(shape!("shape-first-keelson")));
                // Her keelson, in its color from the start: shut until no plank is left.
                let bare = rows_of(shape!("shape-first-keelson"));
                #[allow(clippy::needless_range_loop)]
                for y in KEEL.1..KEEL.3 {
                    let row: String = one[y]
                        .chars()
                        .zip(bare[y].chars())
                        .enumerate()
                        .map(|(x, (c, b))| if (KEEL.0..KEEL.2).contains(&x) && b == 'r' { 'r' } else { c })
                        .collect();
                    one[y] = row;
                }
                all.lay(&one, SHIPS[0], SHIPS[0]);
                all.lay(&hull(&rows_of(shape!("shape-second"))), SHIPS[0], SHIPS[1]);
                all.rows()
            },
            pivots: SHIPS.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape-first-keelson"), pieces, |_| 58.0)
        }
    },
    medal: Some(shape!("shape")),
    stages: &[
        Stage { standing: 5, pace: 1.0, steps: &[SAILS, BROADSIDE, SAILS, CROSSES] },
        Stage { standing: 2, pace: 1.0, steps: &[SAILS, BROADSIDE, SAILS, CROSSES] },
        Stage { standing: 0, pace: 1.0, steps: &[SAILS, BROADSIDE] },
    ],
    aside: &[LIE_STILL],
    keeps_aside: true,
    goes_on: true,
    drawn: Some(Side::Bottom),
    in_turn: &[KEELSON],
    room: RoomOf { larger: true, ..NO_SHELTER },
    rule: Some(change_planks),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const BARE: &[&str] = &[KEELSON];
const SAILS: Step = Step { lasts: 400, moves: Move::Rule(0), does: &[], open: BARE, warns: false, yields: false };
const BROADSIDE: Step = Step { lasts: 330, moves: Move::Rule(1), warns: true, ..SAILS };
const CROSSES: Step = Step { lasts: TURNS + 200, moves: Move::Rule(2), warns: true, ..SAILS };
const LIE_STILL: Step = Step { lasts: 432, moves: Move::Rule(3), ..SAILS };

/// The step where they do, in both of the first stages.
const CHANGES_SIDES: usize = 3;
const TURNS: u64 = 180;
const SHOWS: u64 = 171;
const SAIL: f32 = 0.4;
const LANE: f32 = 26.0;
/// How far from the walls the keels are, and from the middle as they cross.
const OFF: f32 = 46.0;
const APART: f32 = 62.0;
/// How high its color has to be at a plank, squared; for how many ticks, the first time, once nailed on again,
/// and again; and in the air.
const SUNG: f32 = 0.0012;
const HOLDS: [f32; 3] = [400.0, 350.0, 300.0];
const IN_THE_AIR: f32 = 34.0;
const FLIGHT: u64 = 230;
const RAIL_GUN: u64 = 220;
const AIMS: u32 = 144;
const BALL: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 0, bounces: 0 };
const NAIL: Shot = Shot { color: 2, speed: 0.7, radius: 3.0, waits: 0, bounces: 0 };

/// What a plank does: it holds on to one hull or the other, flies, or is gone.
const HOLDS_ON: [u8; 2] = [0, 1];
const FLIES_TO: [u8; 2] = [2, 3];
const LOST: u8 = 4;

/// For how long each was sung to, and how many times it was nailed on: where runs are.
fn worn(play: &mut Play, n: usize) -> &mut (f32, f32) {
    &mut play.runs[n].to
}

fn away(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The two ships: where, and the way the front of each is.
fn ships(play: &Play) -> [((f32, f32), f32); 2] {
    [(play.left, play.swings), (play.aimed, play.prey.0)]
}

fn plank(play: &Play, n: usize, tick: u64) -> Option<((f32, f32), Option<f32>)> {
    let ships = ships(play);
    let there = |s: usize| on(ships[s].0, ships[s].1, PLACES[n]);
    match play.each[n].what {
        w if w == HOLDS_ON[0] || w == HOLDS_ON[1] => Some((there(w as usize), None)),
        w if w == FLIES_TO[0] || w == FLIES_TO[1] => {
            let share = (tick.saturating_sub(play.each[n].from) as f32 / FLIGHT as f32).min(1.0);
            let (from, to) = (play.runs[n].at, there((w - 2) as usize));
            Some(((from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1)), Some(share)))
        }
        _ => None,
    }
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    if play.left == (0.0, 0.0) {
        return None;
    }
    let look = |n: usize| {
        let (at, flies) = plank(play, n, tick)?;
        let ship = if play.each[n].what == HOLDS_ON[1] { 1 } else { 0 };
        let way = ships(play)[ship].1 + flies.map_or(0.0, |share| share * TAU);
        let times = play.runs[n].to.1 as usize;
        let hurt = (play.runs[n].to.0 / if flies.is_some() { IN_THE_AIR } else { HOLDS[times.min(2)] }).min(1.0);
        Some(Plank { at, way, color: SHOT_LEVELS[COLORS[n]], times, hurt, flies: flies.is_some() })
    };
    Some(SilenceSight::Ships {
        ships: ships(play),
        planks: (0..6).filter_map(look).collect(),
        are_bare: play.stage == 2,
    })
}

/// `left`, `aimed`: where the keels are; `swings`, `prey.0`: the ways their fronts are; `each`: what each plank does;
/// `runs[n].at`: where it took off; `runs[n].to`: for how long it was sung to, and how many times it was nailed on;
/// `way`: which way the first one sails; `notes[0]`: whether they changed sides.
fn change_planks(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = SHIP_OF_THESEUS.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
    // One by each long wall; they face the room.
    let wall = |ship: usize, crossed: bool| m.1 + (0.5 * high - OFF) * if (ship == 0) == crossed { 1.0 } else { -1.0 };
    let put = |arena: &mut Arena, play: &Play, turned: f32| {
        let [(a, front), (b, other)] = ships(play);
        arena.put_all(&[(0, a, front + turned), (1, b, other + turned)]);
    };
    if play.left == (0.0, 0.0) {
        play.left = (m.0 - 40.0, wall(0, false));
        play.aimed = (m.0 + 40.0, wall(1, false));
        (play.swings, play.prey.0) = (FRAC_PI_2, -FRAC_PI_2);
        put(arena, play, 0.0);
        // Whoever fled finds her without the planks she lost.
        for (n, plank) in PLANKS.into_iter().enumerate() {
            if arena.first_left(&[plank]) == 0 {
                arena.mend_it(plank);
            } else {
                play.each[n].what = LOST;
            }
        }
    }
    let is_left = |play: &Play| (0..6).any(|n| play.each[n].what != LOST);
    let bare = !is_left(play);
    (play.acts[0], play.bare[0]) = if bare { (tick, tick + 2) } else { (0, 0) };
    if step.is_none() {
        return;
    }
    // The planks.
    for n in 0..6 {
        let Some((at, flies)) = plank(play, n, tick) else { continue };
        let sung = arena.sung_there(at, (8.0, 8.0), SHOT_LEVELS[COLORS[n]]) > SUNG;
        if sung {
            worn(play, n).0 += 1.0;
        }
        let (hurt, times) = *worn(play, n);
        if let Some(share) = flies {
            if hurt >= IN_THE_AIR {
                play.each[n].what = LOST;
                arena.wear_it(PLANKS[n], 1.0);
            } else if share >= 1.0 {
                play.each[n].what -= 2;
                worn(play, n).0 = 0.0;
                // Nailed on: some fly about.
                for k in 0..6 {
                    arena.throw_out(at, (k as f32 + 0.5) * TAU / 6.0, 14.0, NAIL);
                }
            }
        } else if hurt >= HOLDS[(times as usize).min(2)] {
            *worn(play, n) = (0.0, times + 1.0);
            if times >= 2.0 {
                play.each[n].what = LOST;
                arena.wear_it(PLANKS[n], 1.0);
            } else {
                arena.wear_it(PLANKS[n], 0.3);
                play.runs[n].at = at;
                (play.each[n].what, play.each[n].from) = (3 - play.each[n].what, tick);
            }
        }
    }
    play.stage = arena.stage_of(&SHIP_OF_THESEUS);
    if bare {
        // Whichever one fires at, it was the same ship.
        if ships(play).iter().any(|(at, _)| arena.sung_there(*at, (15.0, 26.0), SHOT_LEVELS[2]) > SUNG) {
            arena.wear_it(KEELSON, 1.0 / 600.0);
        }
    }

    let me = arena.player_soon_at(0);
    if is(2) {
        if since == 0 {
            // Past each other: the one that is on the left stays there.
            let side = if play.left.0 <= play.aimed.0 { -1.0 } else { 1.0 };
            play.notes[1] = side as i32;
            for x in [m.0 - APART, m.0 + APART] {
                let lane = Zone::Lane { from: (x, m.1 - 0.5 * high), to: (x, m.1 + 0.5 * high), half: LANE };
                arena.call_strike(lane, TURNS);
            }
        }
        let side = play.notes[1] as f32;
        let crossed = play.notes[0] == 1;
        if since < TURNS {
            let left = (TURNS - since) as f32;
            play.left.0 += (m.0 + side * APART - play.left.0) / left;
            play.aimed.0 += (m.0 - side * APART - play.aimed.0) / left;
        } else {
            let share = ((since - TURNS) as f32 / 180.0).min(1.0);
            let goes = |ship: usize| wall(ship, crossed) + share * (wall(ship, !crossed) - wall(ship, crossed));
            (play.left.1, play.aimed.1) = (goes(0), goes(1));
        }
        if tick.is_multiple_of(3) {
            // Bow first.
            let turned = FRAC_PI_2 * (since as f32 / TURNS as f32).min(1.0);
            put(arena, play, turned);
        }
        if tick + 1 >= play.until {
            play.notes[0] = 1 - play.notes[0];
            // The planks that looked at the wall look at the room now.
            put(arena, play, 0.0);
            play.goes_on_to(ASIDE, tick, LIE_STILL.lasts);
        }
        return;
    }
    if is(3) {
        return;
    }
    if play.stage < 2 {
        let far = 0.5 * wide - 74.0;
        if (play.left.0 - m.0).abs() > far && (play.left.0 - m.0) * play.way as f32 > 0.0 {
            play.way = -play.way;
        }
        play.left.0 = (play.left.0 + play.way as f32 * SAIL).clamp(m.0 - far - 2.0, m.0 + far + 2.0);
        play.aimed.0 = (play.aimed.0 - play.way as f32 * SAIL).clamp(m.0 - far - 2.0, m.0 + far + 2.0);
        if tick.is_multiple_of(3) {
            put(arena, play, 0.0);
        }
    }
    // None of those that are left looks at the room: no use waiting for it, they change sides.
    let looks_at_the_room = |n: usize| (PLACES[n].1 > 0.0) != (play.notes[0] == 1);
    if is(0) && since > 60 && play.stage < 2 {
        let left = |n: &usize| play.each[*n].what != LOST;
        if (0..6).filter(left).all(|n| HOLDS_ON.contains(&play.each[n].what) && !looks_at_the_room(n)) {
            play.goes_on_to(CHANGES_SIDES, tick, CROSSES.lasts);
            return;
        }
    }
    // The gun at the rail of the nearer one: for whoever keeps out of the way of the broadsides.
    if is(0) && since == RAIL_GUN {
        let near = ships(play).map(|(at, _)| at).into_iter().min_by(|a, b| away(*a, me).total_cmp(&away(*b, me)));
        let at = near.expect("two ships");
        // Past her own hull, that is longer than it is wide.
        let way = (me.1 - at.1).atan2(me.0 - at.0);
        arena.throw_out(at, way, 34.0 + 38.0 * way.cos().abs(), Shot { waits: AIMS, ..BALL });
    }
    if is(1) && since == SHOWS {
        for (s, (at, _)) in ships(play).into_iter().enumerate() {
            if s == 1 && play.stage == 0 {
                continue;
            }
            // Toward the room; a gap where a plank is missing.
            let way = if at.1 < m.1 { FRAC_PI_2 } else { -FRAC_PI_2 };
            let has = |n: usize| play.each[n].what == HOLDS_ON[s];
            let missing = [has(0) || has(1), has(2) || has(3), has(4) || has(5)].into_iter().position(|h| !h);
            let gap = missing.map_or(4, |k| [0, 2, 4][k]);
            for k in (0..5).filter(|&k| k != gap) {
                let from = (at.0 + (k as f32 - 2.0) * 26.0, at.1);
                let aim = way + 0.25 * ((me.0 - from.0) / wide) * if way > 0.0 { -1.0 } else { 1.0 };
                arena.throw_out(from, aim, 32.0, BALL);
            }
        }
    }
}
