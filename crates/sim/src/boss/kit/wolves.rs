// SPDX-License-Identifier: GPL-3.0-or-later
//! Skoll and Hati, level 31: the wolves that run after the sun and after the moon. She freezes a
//! road before her, over the water, and runs along it; red cuts it under her. He only runs on what
//! bears him, and is so hot that ice does not for long. Who falls in is bare until it climbs out.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, rows as rows_of};

/// His body, then hers.
const SKOLL: usize = 0;
const HATI: usize = 1;
const PELTS: [&str; 2] = ["skoll's pelt", "hati's pelt"];
const HEARTS: [&str; 2] = ["skoll's heart", "hati's heart"];
const FURS: &[&str] = &PELTS;
const ALL_OF_THEM: &[&str] = &[PELTS[0], PELTS[1], HEARTS[0], HEARTS[1]];

pub(crate) static WOLVES: Recipe = Recipe {
    name: "SKOLL AND HATI",
    epithet: "one hunts the sun, one the moon",
    blueprint: || {
        let pieces = vec![
            Piece::new(PELTS[SKOLL], 'r', ALL, Role::Limb),
            Piece::new(HEARTS[SKOLL], 'R', ALL, Role::Core),
            Piece::new("skoll", '#', (0, 0, WIDE, LONG), Role::Armor).hanging_on(HEARTS[SKOLL]),
            Piece::new(PELTS[HATI], 'b', ALL, Role::Limb).of_body(HATI),
            Piece::new(HEARTS[HATI], 'B', ALL, Role::Core).of_body(HATI),
            Piece::new("hati", '#', ALL, Role::Armor).of_body(HATI).hanging_on(HEARTS[HATI]),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-skoll-and-hati/shape.txt");
        // The hearts are only bare for a while.
        let strength = |letter: char| if letter.is_ascii_uppercase() { 6.0 } else { 12.0 };
        let point = |k: usize| ((k * (WIDE + BETWEEN)) as f32 + 18.0, 36.0);
        Blueprint { reads: both, pivots: vec![point(SKOLL), point(HATI)], ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-skoll-and-hati/shape.txt")),
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[SHOWS, RUNS, RESTS] },
        Stage { standing: 3, pace: 1.0, steps: &[SHOWS, RUNS, HARDLY] },
        Stage { standing: 0, pace: 1.15, steps: &[SHOWS, RUNS, HARDLY] },
    ],
    aside: &[SINKS, CLIMBS, STALKS],
    // On the far bank.
    back: 110.0,
    room: RoomOf { waters: &[Pool { half: (13.0, 8.0), is_round: false, ..POOL }], ..NO_SHELTER },
    rule: Some(hunt),
    ..PLAIN
};

/// The size of the drawing of one, and how far apart they lie at first.
const WIDE: usize = 36;
const LONG: usize = 67;
const BETWEEN: usize = 44;
/// How much of the pelt is left round the heart it covers, in cells.
const RIM: usize = 2;

/// He, then her, the same but for their colors, the heart of each under its pelt.
fn both(one: &[&str]) -> Vec<String> {
    let heart = rows_of(include_str!("../../../../../art/monsters/boss-skoll-and-hati/shape-heart.txt"));
    let is_fur = |x: usize, y: usize| {
        let near = |v: usize, most: usize| v.saturating_sub(RIM)..=(v + RIM).min(most - 1);
        near(y, LONG).all(|y| near(x, WIDE).all(|x| matches!(one[y].as_bytes()[x], b'b' | b'o')))
    };
    let cell = |x: usize, y: usize| {
        let c = one[y].as_bytes()[x];
        match heart[y].as_bytes()[x] {
            b'b' if is_fur(x, y) => b'B',
            // Its body goes on under the pelt.
            b'#' if c == b'b' => b'#',
            _ => c,
        }
    };
    let row = |y: usize| {
        let hers: String = (0..WIDE).map(|x| cell(x, y) as char).collect();
        let his = hers.replace('b', "r").replace('B', "R");
        his + &".".repeat(BETWEEN) + &hers
    };
    (0..LONG).map(row).collect()
}

const HALF: f32 = 19.0;
const RUNNING: f32 = 1.45;
/// Its ears flat, or her breath on the water: one sees where it will run.
const SHOWS: Step =
    Step { lasts: 235, moves: Move::Eye { ahead: 40, half: HALF }, does: &[], open: FURS, warns: true, yields: false };
const RUNS: Step = Step { lasts: 600, moves: Move::Dash { speed: RUNNING, half: HALF }, warns: false, ..SHOWS };
/// It snaps once more, where they are: no wall is a shelter.
const RESTS: Step = Step { lasts: 330, moves: Move::Still, does: SNAP, warns: false, open: ALL_OF_THEM, ..SHOWS };
const HARDLY: Step = Step { lasts: 240, ..RESTS };
const SNAP: &[Timed] = &[
    Timed::first(Do::Aim { ahead: 0, apart: 0.0 }),
    Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: 155 }),
];
/// In the water: its fur is gone, it struggles, then gets out.
const SINKS: Step = Step { lasts: 560, does: &[], ..RESTS };
const CLIMBS: Step = Step { lasts: 300, open: FURS, ..SINKS };

/// Open water between them: he goes round it.
const STALKS: Step = Step { lasts: 540, open: FURS, does: &[], ..RESTS };
/// Near enough to throw himself on them, by land.
const NEAR: f32 = 120.0;

/// How wide her road is on each side, and how far he runs on ice before it gives way, in cells;
/// how much of it does then.
const ROAD: f32 = 16.0;
const BEARS_HIM: f32 = 26.0;
const HOLE: f32 = 26.0;

/// They hunt in turn. `notes`: who does, one more; how far he has run on ice.
fn hunt(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let alive = |a: &Arena, w: usize| a.stands(HEARTS[w]);
    let since = tick - play.from;
    match play.aside() {
        Some(0) => {
            if tick + 1 >= play.until {
                let at = arena.point_of(play.body);
                arena.takes_its_mark(play, play.body);
                play.runs[play.body].to = arena.nearest_bank(play.body, at);
                play.begins(ASIDE + 1, tick, CLIMBS.lasts);
            }
            return;
        }
        Some(1) => {
            if arena.run_on(play, play.body, 0.9, 4) {
                play.until = tick + 1;
            }
            return;
        }
        Some(_) => {
            let there = arena.follow_the_bank(play, SKOLL, 1.0, 0.0);
            if there || (since > 60 && has_a_way(arena, SKOLL)) || tick + 1 >= play.until {
                let shows = WOLVES.stages[play.stage].steps[0].lasts;
                play.begins(0, tick, shows);
            }
            watch(arena, play, HATI);
            return;
        }
        None if play.step == usize::MAX => return,
        None => {}
    }
    match play.step {
        0 if since == 0 => {
            let other = 1 - play.body;
            if alive(arena, other) {
                play.body = other;
            }
            play.notes[1] = 0;
            play.warns = 1 << play.body;
            if play.body == SKOLL && !has_a_way(arena, SKOLL) {
                (play.step, play.until) = (ASIDE + 2, tick + STALKS.lasts);
                return;
            }
        }
        0 => {
            let run = play.runs[play.body];
            if play.body == HATI {
                let share = (since as f32 / 200.0).min(1.0);
                let to = |k: fn((f32, f32)) -> f32| k(run.at) + share * (k(run.to) - k(run.at));
                arena.turn_the_waters_along(true, run.at, (to(|p| p.0), to(|p| p.1)), ROAD);
            } else if since == 1 {
                // Not into open water.
                let long = (run.to.0 - run.at.0).hypot(run.to.1 - run.at.1).max(0.01);
                let share = ((arena.dry_way(run.at, run.to) - 10.0).max(0.0) / long).min(1.0);
                let to = |k: fn((f32, f32)) -> f32| k(run.at) + share * (k(run.to) - k(run.at));
                play.runs[SKOLL].to = (to(|p| p.0), to(|p| p.1));
            }
        }
        1 => {
            let at = arena.point_of(play.body);
            let under = arena.ice_at(at);
            if play.body == SKOLL && under == Some(true) {
                play.notes[1] += 1;
                if play.notes[1] as f32 * RUNNING * WOLVES.stages[play.stage].pace > BEARS_HIM {
                    arena.turn_the_waters(false, |p| (p.0 - at.0).hypot(p.1 - at.1) < HOLE);
                }
            }
            if arena.is_in_open_water(at) {
                arena.tear_off(PELTS[play.body], events);
                play.stage = arena.stage_of(&WOLVES);
                play.begins(ASIDE, tick, SINKS.lasts);
            }
        }
        _ => {}
    }
    watch(arena, play, 1 - play.body);
}

/// Whether he gets to them by land, or by ice, and is near enough.
fn has_a_way(arena: &Arena, wolf: usize) -> bool {
    let (at, to) = (arena.point_of(wolf), arena.player_soon_at(0));
    let far = (to.0 - at.0).hypot(to.1 - at.1);
    arena.dry_way(at, to) > far - 6.0 && far < 1.5 * NEAR
}

/// The one that does not hunt goes along the bank: he, to cut their way; she, to the other side of
/// the water, that she will come back over.
fn watch(arena: &mut Arena, play: &mut Play, wolf: usize) {
    if arena.stands(HEARTS[wolf]) && wolf != play.body {
        let (speed, ahead) = if wolf == HATI { (1.3, 340.0) } else { (1.0, 200.0) };
        arena.follow_the_bank(play, wolf, speed, ahead);
    }
}
