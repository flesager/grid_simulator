// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snow Queen, level 40, after Andersen: her guard of living snowflakes, in one rank, each
//! shield over the next; then her, behind the splinters of the troll's mirror; then her heart, that
//! no fire reaches from the bank: the lake she sits behind, frozen, is a lens.

use super::{Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;
use std::f32::consts::FRAC_PI_2;
use std::ops::Range;

const CLASP: &str = "clasp";
const HEART: &str = "heart";
const FLAKES: [&str; 8] = [
    "first flake",
    "second flake",
    "third flake",
    "fourth flake",
    "fifth flake",
    "sixth flake",
    "seventh flake",
    "eighth flake",
];
const SHIELDS: [&str; 8] =
    ["shield 1", "shield 2", "shield 3", "shield 4", "shield 5", "shield 6", "shield 7", "shield 8"];
const SPLINTERS: [&str; 4] = ["splinter 1", "splinter 2", "splinter 3", "splinter 4"];

/// Her bodies: she gliding, her guard, the splinters, she seated.
const GLIDING: usize = 0;
const GUARD: Range<usize> = 1..9;
const MIRRORS: Range<usize> = 9..13;
const SEATED: usize = 13;

/// The drawing of all of them, and where the point of each is on it: she is in the middle.
const SIZE: (usize, usize) = (260, 190);
const fn at(body: usize) -> (usize, usize) {
    match body {
        0 => (130, 95),
        1..9 => (18 + 32 * (body - 1), 152),
        9..13 => (210, 12 + 14 * (body - 9)),
        _ => (50, 32),
    }
}
/// What of it each body is in: left, top, right, bottom, from its point.
const fn within(body: usize, (left, top, right, bottom): (usize, usize, usize, usize)) -> crate::structure::Rect {
    let (x, y) = at(body);
    (x - left, y - top, x + right, y + bottom)
}

pub(crate) static SNOW_QUEEN: Recipe = Recipe {
    name: "THE SNOW QUEEN",
    epithet: "and her guard of living snow",
    blueprint: || {
        let mut pieces = vec![
            Piece::new(CLASP, 'G', within(GLIDING, (31, 34, 31, 34)), Role::Core),
            Piece::new("queen", '#', within(GLIDING, (31, 34, 31, 34)), Role::Armor),
        ];
        for k in 0..8 {
            let within = within(k + 1, (16, 20, 16, 17));
            pieces.push(Piece::new(FLAKES[k], ['b', 'g', 'r'][k % 3], within, Role::Core).of_body(k + 1));
            let shield = Piece::new(SHIELDS[k], '#', within, Role::Armor).of_body(k + 1);
            pieces.push(shield.hanging_on(FLAKES[k]));
        }
        for (k, name) in SPLINTERS.into_iter().enumerate() {
            let within = within(k + 9, (20, 5, 20, 5));
            pieces.push(Piece::new(name, 'm', within, Role::Armor).of_body(k + 9));
        }
        pieces.push(Piece::new(HEART, 'R', within(SEATED, (37, 27, 37, 38)), Role::Core).of_body(SEATED));
        pieces.push(Piece::new("furs", '#', ALL, Role::Armor).of_body(SEATED));
        let shape = include_str!("../../../../../art/monsters/boss-snow-queen/shape.txt");
        let strength = |letter| match letter {
            'b' | 'g' => 5.0,
            'r' => 4.5,
            // Her clasp, then her heart.
            'G' => 14.0,
            _ => 5.0,
        };
        let away = &[SPLINTERS[0], SPLINTERS[1], SPLINTERS[2], SPLINTERS[3], HEART, "furs"];
        let pivots = (0..14).map(at).map(|(x, y)| (x as f32, y as f32)).collect();
        Blueprint { reads: all_of_them, pivots, away, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-snow-queen/shape.txt")),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[MARCHES, THRUSTS] },
        Stage { standing: 2, pace: 1.0, steps: &[GLIDES, SHARDS, GLIDES, KISSES] },
        Stage { standing: 0, pace: 1.0, steps: &[SITS, KISSES_FROM_THERE, SITS] },
    ],
    in_turn: &FLAKES,
    drawn: Some(Side::Bottom),
    room: RoomOf { waters: &[Pool { half: (LAKE, LAKE), ..POOL }], ..NO_SHELTER },
    rule: Some(reigns),
    ..PLAIN
};

fn all_of_them(queen: &[&str]) -> Vec<String> {
    let mut all = Canvas::new(SIZE);
    // Hers are other parts than those of her guard.
    let hers = |rows: &[&str]| -> Vec<String> { rows.iter().map(|r| r.replace('g', "G").replace('r', "R")).collect() };
    all.lay(&hers(queen), (30, 33), at(GLIDING));
    let hedgehog = rows_of(include_str!("../../../../../art/monsters/boss-snow-queen/shape-hedgehog.txt"));
    let snakes = rows_of(include_str!("../../../../../art/monsters/boss-snow-queen/shape-snakes.txt"));
    let bear = rows_of(include_str!("../../../../../art/monsters/boss-snow-queen/shape-bear.txt"));
    let kinds = [(&hedgehog, (15, 16)), (&snakes, (15, 19)), (&bear, (15, 17))];
    GUARD.for_each(|b| all.lay(kinds[(b - 1) % 3].0, kinds[(b - 1) % 3].1, at(b)));
    let splinter = rows_of(include_str!("../../../../../art/monsters/boss-snow-queen/shape-splinter.txt"));
    MIRRORS.for_each(|b| all.lay(&splinter, (19, 4), at(b)));
    let seated = rows_of(include_str!("../../../../../art/monsters/boss-snow-queen/shape-seated.txt"));
    all.lay(&hers(&seated), (36, 26), at(SEATED));
    all.rows()
}

/// How far the lake goes, in blocks.
const LAKE: f32 = 8.0;

const MARCHES: Step = Step { lasts: 420, moves: Move::Still, does: &[], open: &FLAKES, warns: false, yields: false };
const THRUSTS: Step = Step { lasts: 260, warns: true, ..MARCHES };
const GLIDES: Step = Step { lasts: 400, moves: Move::Prowl { speed: 0.6, far: 105.0 }, open: &[CLASP], ..MARCHES };
const SHARD: Shot = Shot { color: 0, speed: 0.75, radius: 4.0, waits: 50, bounces: 1 };
const SHARDS: Step = Step {
    lasts: 330,
    moves: Move::Prowl { speed: 0.0, far: 105.0 },
    does: &[Timed { at: 150, every: 0, does: super::Do::Fan { count: 5, spread: 0.26, shot: SHARD, ahead: 60 } }],
    warns: true,
    ..GLIDES
};
/// Her breath: a lane, that freezes the water it goes over.
const KISSES: Step = Step { lasts: 340, moves: Move::Rule(0), warns: true, ..GLIDES };
const SITS: Step = Step { lasts: 520, moves: Move::Still, open: &[HEART, CLASP], ..MARCHES };
const KISSES_FROM_THERE: Step = Step { lasts: 340, moves: Move::Rule(0), warns: true, ..SITS };

/// How fast the rank marches, and wheels, in radians a tick; how far it thrusts.
const MARCHING: f32 = 0.33;
const WHEELS: f32 = 0.0045;
const PIKES: f32 = 30.0;
/// The splinters: how far from her, how fast round her.
const ROUND_HER: (f32, f32) = (56.0, 0.009);
/// Where she sits, from the middle of the lake, and how fast she goes round it: faster than one
/// flies, or one would have her heart without the lake.
const THRONE: f32 = 8.0 * 6.0 + 40.0;
const TURNS: f32 = 0.02;
/// Her heart closes again that fast, in a share of its strength a tick, the lake frozen; and that
/// many times faster as more of it is open, from the first of these shares to the second: open water mends her, and
/// no plain red gets ahead of it.
const CLOSES: f32 = 0.0009;
const OPEN_WATER: f32 = 2.0;
const MENDS_HER: (f32, f32) = (0.45, 0.65);
const BREATH: f32 = 17.0;

/// How long the rank halts once it struck someone (2 s).
const HALTS: i32 = 360;

/// `notes`: whether her guard was met, whether the splinters are there, whether she sits; until when
/// the rank halts.
fn reigns(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    if play.step == usize::MAX {
        return;
    }
    let Some(step) = SNOW_QUEEN.step(*play) else { return };
    let since = tick - play.from;
    match play.stage {
        0 => {
            if play.notes[0] == 0 {
                play.notes[0] = 1;
                play.warns = GUARD.map(|b| 1 << b).sum();
                let c = arena.middle_of_the_lair();
                (play.aimed, play.swings) = ((c.0, c.1 + 57.0), FRAC_PI_2);
                play.left.0 = FRAC_PI_2;
            }
            // Each is covered by the next: only the last on the right is bare.
            let rank = arena.rank(GUARD);
            for k in 0..8 {
                let bare = rank.last() == Some(&(k + 1));
                (play.acts[k], play.bare[k]) = if bare { (1, u64::MAX) } else { (0, 0) };
            }
            if step.warns && since == 0 {
                play.left.1 = 1.0;
                arena.thrust(play, GUARD, PIKES, 175);
            }
            // Having struck one, it halts: the time to go round it.
            if !step.warns && tick as i32 >= play.notes[3] {
                // Its first pass is slow: one sees who is bare.
                let speed = if play.left.1 == 0.0 { 0.5 * MARCHING } else { MARCHING };
                arena.march(play, GUARD, speed, WHEELS);
                let was_hit = events.hit;
                rank.into_iter().for_each(|b| arena.run_over(b, events));
                if events.hit && !was_hit {
                    play.notes[3] = tick as i32 + HALTS;
                }
            }
        }
        1 => {
            play.body = GLIDING;
            if play.notes[1] == 0 {
                play.notes[1] = 1;
                play.warns = 1 << GLIDING;
                MIRRORS.for_each(|b| arena.show_a_body(b, GLIDING, 0));
            }
            let angle = tick as f32 * ROUND_HER.1;
            if tick.is_multiple_of(3) {
                arena.go_round_a_body(MIRRORS, GLIDING, ROUND_HER.0, angle);
            }
            arena.run_over(GLIDING, events);
        }
        _ => {
            if play.notes[2] == 0 {
                play.notes[2] = 1;
                play.warns = 1 << SEATED;
                MIRRORS.for_each(|b| arena.send_away(b));
                arena.show_a_body(SEATED, GLIDING, 0);
                arena.send_away(GLIDING);
                let (c, p) = (arena.middle_of_the_lair(), arena.point_of(SEATED));
                play.swings = (p.1 - c.1).atan2(p.0 - c.0);
            }
            play.body = SEATED;
            let open = (arena.share_of_open_water() - MENDS_HER.0) / (MENDS_HER.1 - MENDS_HER.0);
            let faster = 1.0 + (OPEN_WATER - 1.0) * open.clamp(0.0, 1.0);
            arena.close_again(HEART, CLOSES * faster, CLOSES / 12.0);
            if !step.warns {
                arena.sit_across(play, SEATED, THRONE, TURNS);
                // Shards rain on them.
                if since == 60 || since == 330 {
                    arena.strike_the_player(22.0, if since == 60 { 0 } else { 120 }, 165);
                }
            }
        }
    }
    // Her kiss.
    if step.moves == KISSES.moves {
        let at = arena.point_of(play.body);
        if since == 0 {
            play.prey = arena.on_to_the_wall(at, arena.player_soon_at(40));
            arena.call_strike(Zone::Lane { from: at, to: play.prey, half: BREATH }, 185);
        } else if since == 185 {
            arena.turn_the_waters_along(true, at, play.prey, BREATH + 8.0);
        }
    }
}
