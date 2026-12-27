// SPDX-License-Identifier: GPL-3.0-or-later
//! The World Serpent, level 35: it lies round the whole world, under the ice, and bites its own
//! tail. Through ice one sees it swim, and where it will come up; through open water, nothing. Each
//! coil that comes up breaks a hole: the ice is one's window, and one's floor.

use super::{Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const MOUTH: &str = "mouth";
const RIDGES: [&str; 3] = ["blue ridge", "green ridge", "red ridge"];
const SHUT: &[&str] = &RIDGES;
const GAPING: &[&str] = &[RIDGES[0], RIDGES[1], RIDGES[2], MOUTH];

/// Its bodies: the head, the three ridges, four coils, the tail; and in what order they swim.
const CHAIN: [usize; 9] = [0, 4, 1, 5, 2, 6, 3, 7, 8];
/// How far apart two of them are.
const APART: f32 = 24.0;
/// Where the point of each is on the drawing of them all, by column and row: the head in the middle.
const fn at(k: usize) -> (usize, usize) {
    let slot = match k {
        0 => 4,
        4 => 0,
        k => k,
    };
    (26 + 54 * (slot % 3), 24 + 48 * (slot / 3))
}

pub(crate) static WORLD_SERPENT: Recipe = Recipe {
    name: "THE WORLD SERPENT",
    epithet: "it lies under all the ice there is",
    blueprint: || {
        let within = |k: usize| {
            let (x, y) = at(k);
            (x - 26, y - 24, x + 28, y + 24)
        };
        let mut pieces = vec![Piece::new(MOUTH, 'r', within(0), Role::Core)];
        for (k, letter) in ['b', 'g', 'r'].into_iter().enumerate() {
            pieces.push(Piece::new(RIDGES[k], letter, within(k + 1), Role::Core).of_body(k + 1));
        }
        const SCALES: [&str; 9] = [
            "head",
            "blue coil",
            "green coil",
            "red coil",
            "first coil",
            "second coil",
            "third coil",
            "fourth coil",
            "tail",
        ];
        for (k, name) in SCALES.into_iter().enumerate() {
            pieces.push(Piece::new(name, '#', within(k), Role::Armor).of_body(k));
        }
        let shape = include_str!("../../../../../art/monsters/boss-world-serpent/shape-open.txt");
        let strength = |letter| if letter == 'r' { 7.0 } else { 9.0 };
        let pivots = (0..9).map(at).map(|(x, y)| (x as f32, y as f32)).collect();
        // Only its head shows as it sleeps.
        let away = &[
            RIDGES[0], RIDGES[1], RIDGES[2], SCALES[1], SCALES[2], SCALES[3], SCALES[4], SCALES[5], SCALES[6],
            SCALES[7], SCALES[8],
        ];
        Blueprint { reads: all_of_it, pivots, away, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-world-serpent/shape.txt")),
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[SWIMS, COILS, SWIMS, COILS] },
        Stage { standing: 2, pace: 1.0, steps: &[SWIMS, COILS, SWIMS, SURFACES, STRIKES, GAPES] },
        Stage { standing: 0, pace: 1.0, steps: &[SWIMS, SURFACES, STRIKES, GAPES, SWIMS, CIRCLES, CLOSES] },
    ],
    drawn: Some(Side::Bottom),
    swims: true,
    room: RoomOf { waters: &[Pool { half: (19.0, 14.0), is_round: false, frozen: true, ..POOL }], ..NO_SHELTER },
    rule: Some(winds),
    ..PLAIN
};

/// Its links side by side, each as it is drawn.
fn all_of_it(head: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((162, 146));
    let ridges = [
        rows_of(include_str!("../../../../../art/monsters/boss-world-serpent/shape-ridge.txt")),
        rows_of(include_str!("../../../../../art/monsters/boss-world-serpent/shape-ridge-green.txt")),
        rows_of(include_str!("../../../../../art/monsters/boss-world-serpent/shape-ridge-red.txt")),
    ];
    let coil = rows_of(include_str!("../../../../../art/monsters/boss-world-serpent/shape-coil.txt"));
    let tail = rows_of(include_str!("../../../../../art/monsters/boss-world-serpent/shape-tail.txt"));
    all.lay(head, (25, 23), at(0));
    for (k, (ridge, across)) in ridges.iter().zip([25, 21, 21]).enumerate() {
        all.lay(ridge, (across, 15), at(k + 1));
    }
    (4..8).for_each(|k| all.lay(&coil, (21, 15), at(k)));
    all.lay(&tail, (16, 23), at(8));
    all.rows()
}

const SWIMS: Step = Step { lasts: 330, moves: Move::Rule(0), does: &[], open: SHUT, warns: false, yields: false };
/// One ridge after the other comes up, where they are, and where they will be.
const COILS: Step = Step { moves: Move::Rule(1), lasts: BETWEEN * 2 + SEEN + STAYS + 20, ..SWIMS };
const BETWEEN: u64 = 200;
/// How long one sees where one comes up, and how long it stays.
const SEEN: u64 = 165;
const STAYS: u64 = 620;
/// Its head comes up before them, strikes, and its mouth stays open.
const SURFACES: Step = Step { moves: Move::Rule(2), lasts: SEEN + 25, warns: true, ..SWIMS };
const STRIKES: Step = Step { moves: Move::Rule(3), lasts: 190, warns: true, ..SWIMS };
const GAPES: Step = Step { moves: Move::Rule(4), lasts: 640, open: GAPING, ..SWIMS };
/// It goes round them, under the ice, then up, its tail in its mouth, and draws in.
const CIRCLES: Step = Step { moves: Move::Rule(5), lasts: 200, warns: true, ..SWIMS };
const CLOSES: Step = Step { moves: Move::Rule(6), lasts: 900, open: GAPING, ..SWIMS };

const SWIMMING: f32 = 1.25;
/// How far before them its head comes up; how far it strikes, how wide on each side.
const BEFORE: f32 = 92.0;
const LUNGE: (f32, f32) = (128.0, 17.0);
const VENOM: Shot = Shot { color: 1, speed: 0.7, radius: 4.5, waits: 40, bounces: 1 };
/// The ring, from how large to how small, and how fast it turns, in radians a tick.
const RING: (f32, f32) = (104.0, 66.0);
const TURNS: f32 = 0.0065;

/// `notes`: the ridges that come up in this step, a bit for each.
fn winds(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    play.body = 0;
    if play.step == usize::MAX {
        return;
    }
    if !arena.is_swimming() {
        arena.dive(&CHAIN);
    }
    let Some(step) = WORLD_SERPENT.step(*play) else { return };
    let since = tick - play.from;
    let is = |other: &Step| step.moves == other.moves;
    if since == 0 && !is(&STRIKES) && !is(&GAPES) && !is(&CLOSES) {
        // Whatever was up goes under again.
        CHAIN.into_iter().for_each(|b| arena.go_under(b));
    }
    if is(&COILS) {
        // Those that stand as it begins: one that breaks on the way does not hurry the next.
        if since == 0 {
            play.notes[0] = (1..4).filter(|&k| arena.stands(RIDGES[k - 1])).map(|k| 1 << k).sum();
        }
        for (n, k) in (1..4).filter(|k| play.notes[0] & (1 << k) != 0).enumerate() {
            let called = BETWEEN * n as u64;
            match since {
                s if s == called => arena.call_a_link(k, arena.player_soon_at([0, 170, 60][n % 3]), SEEN),
                s if s == called + SEEN => arena.come_up(k),
                s if s == called + SEEN + STAYS => arena.go_under(k),
                _ => {}
            }
        }
    } else if is(&SURFACES) {
        if since == 0 {
            let (me, c) = (arena.player_soon_at(0), arena.middle_of_the_lair());
            let far = (c.0 - me.0).hypot(c.1 - me.1).max(1.0);
            let to = (me.0 + BEFORE * (c.0 - me.0) / far, me.1 + BEFORE * (c.1 - me.1) / far);
            arena.call_a_link(0, to, SEEN);
        } else if since == SEEN {
            arena.come_up(0);
        }
    } else if is(&STRIKES) && since == 0 {
        let (at, me) = (arena.point_of(0), arena.player_soon_at(60));
        let far = (me.0 - at.0).hypot(me.1 - at.1).max(1.0);
        let on = |v: f32, d: f32| v + LUNGE.0 * d / far;
        let to = (on(at.0, me.0 - at.0), on(at.1, me.1 - at.1));
        arena.call_strike(Zone::Lane { from: at, to, half: LUNGE.1 }, 175);
        arena.look_at(0, me);
    } else if is(&GAPES) && since == 90 {
        arena.fan_from_a_body(0, (7, 0.24), VENOM, 0);
    }
    if is(&CIRCLES) || is(&CLOSES) {
        if since == 0 && is(&CIRCLES) {
            play.aimed = arena.within_the_walls(arena.player_soon_at(60), RING.0 + 22.0);
            play.swings = 0.0;
            arena.call_a_ring(play.aimed, RING.0, 24.0, CIRCLES.lasts);
        }
        play.swings += TURNS;
        let share = if is(&CLOSES) { since as f32 / CLOSES.lasts as f32 } else { 0.0 };
        let radius = RING.0 + (RING.1 - RING.0) * share;
        if since == 0 && is(&CLOSES) {
            arena.come_up_in_a_ring(&CHAIN, play.aimed, radius);
        }
        arena.lie_in_a_ring(&CHAIN, play.aimed, radius, play.swings, APART);
        if is(&CLOSES) {
            CHAIN.into_iter().for_each(|b| arena.run_over(b, events));
        }
    } else {
        arena.swim_on(&CHAIN, APART, SWIMMING, play.way as f32);
    }
}
