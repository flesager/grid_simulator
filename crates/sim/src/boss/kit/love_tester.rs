// SPDX-License-Identifier: GPL-3.0-or-later
//! The Love Tester, level 66, along a wall: two brass hands held out, a flame in one, a snowflake in
//! the other, and no place that sees both. Warmed and cooled at once, it swoons, its heart bare: it
//! takes two, or one and who does again what one did.

use super::{ASIDE, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::tuning::RECEIVER_MEMORY;

const HEART: &str = "heart";
/// The palms, by body: the left one hot, then cold; the right one cold, then hot.
const PALMS: [&str; 4] = ["left flame", "left flake", "right flake", "right flame"];
const HANDS: [&str; 4] = ["left hand", "left hand, cold", "right hand", "right hand, hot"];
const LETTERS: [char; 4] = ['r', 'b', 'b', 'r'];
const BARE: &[&str] = &[HEART, PALMS[0], PALMS[1], PALMS[2], PALMS[3]];

fn strength(letter: char) -> f32 {
    // Nothing wears a palm: it only tells what reaches it.
    if letter == 'g' { 96.0 } else { 4.0 }
}

fn hand(k: usize, within: crate::structure::Rect, on: usize) -> [Piece; 2] {
    [
        Piece::new(PALMS[k], LETTERS[k], within, Role::Limb).of_body(on),
        Piece::new(HANDS[k], '#', within, Role::Armor).hanging_on(PALMS[k]).of_body(on),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-love-tester/", $file, ".txt"))
    };
}

/// The point of a hand in its drawing.
const HAND: (usize, usize) = (23, 26);
/// What is behind the hands, on both sides of the machine, from this row down: they are there.
const WINGS: (usize, usize, usize) = (36, 126, 19);

/// The machine, without what its hands stand before.
fn machine(rows: &[&str]) -> Vec<String> {
    let row = |(y, row): (usize, &&str)| -> String {
        let kept = |x: usize| y < WINGS.2 || (WINGS.0..WINGS.1).contains(&x);
        row.chars().enumerate().map(|(x, c)| if kept(x) { c } else { '.' }).collect()
    };
    rows.iter().enumerate().map(row).collect()
}

/// A hand that shows no palm keeps a speck of it, that nothing reaches: the same parts in all.
macro_rules! fist {
    ($($name:ident $letter:literal;)*) => {
        $(fn $name(rows: &[&str]) -> Vec<String> {
            let speck = |x: usize, y: usize, c: char| if (22..24).contains(&x) && y == 5 && c != '.' { $letter } else { c };
            let mut all: Vec<String> = rows
                .iter()
                .enumerate()
                .map(|(y, row)| row.chars().enumerate().map(|(x, c)| speck(x, y, c)).collect())
                .collect();
            if !all.iter().any(|r| r.contains($letter)) {
                // Wherever it is solid.
                let y = all.iter().position(|r| r.contains("#")).expect("a hand");
                all[y] = all[y].replacen('#', &$letter.to_string(), 1);
            }
            all
        })*
    };
}
fist! {
    hot_fist 'r';
    cold_fist 'b';
}

macro_rules! machines {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: machine,
                pivots: vec![(81.0, 33.0)],
                ..Blueprint::new(
                    shape!($file),
                    vec![Piece::new(HEART, 'g', ALL, Role::Core), Piece::new("machine", '#', ALL, Role::Armor)],
                    strength,
                )
            },
            ..PLAIN
        };)*
    };
}
machines! {
    HALF "shape-half";
    COLD "shape-cold";
    HOT "shape-hot";
    HOPELESS "shape-hopeless";
    CRACK "shape-crack";
    SWOONS "shape-swoons";
    SULKS "shape-sulks";
    PEEPS "shape-peeps";
}

macro_rules! hands {
    ($($name:ident $k:literal $reads:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: $reads,
                pivots: vec![(23.0, 26.0)],
                ..Blueprint::new(shape!($file), hand($k, ALL, 0).into(), strength)
            },
            ..PLAIN
        };)*
    };
}
hands! {
    LEFT_HOT_SHUT 0 hot_fist "shape-hand-shut";
    LEFT_HOT_SLAPS 0 hot_fist "shape-hand-slaps";
    LEFT_COLD_SHUT 1 cold_fist "shape-hand-shut";
    LEFT_COLD_SLAPS 1 cold_fist "shape-hand-slaps";
    RIGHT_COLD_SHUT 2 cold_fist "shape-hand-shut-right";
    RIGHT_COLD_SLAPS 2 cold_fist "shape-hand-slaps-right";
    RIGHT_HOT_SHUT 3 hot_fist "shape-hand-shut-right";
    RIGHT_HOT_SLAPS 3 hot_fist "shape-hand-slaps-right";
}
const SHUT: usize = 1;
const SLAPS: usize = 2;

const SIZE: (usize, usize) = (162, 160);
const AT: [(usize, usize); 5] = [(81, 33), (23, 116), (69, 116), (92 + 23, 116), (139, 116)];

pub(crate) static LOVE_TESTER: Recipe = Recipe {
    name: "THE LOVE TESTER",
    epithet: "one hand each, please",
    blueprint: || {
        let mut pieces = Vec::new();
        for (k, at) in AT[1..].iter().enumerate() {
            let corner = (at.0 - HAND.0, at.1 - HAND.1);
            pieces.extend(hand(k, (corner.0, corner.1, corner.0 + 46, corner.1 + 44), k + 1));
        }
        pieces.push(Piece::new(HEART, 'g', ALL, Role::Core));
        pieces.push(Piece::new("machine", '#', ALL, Role::Armor));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                let machine = machine(rows);
                all.lay(&machine.iter().map(String::as_str).collect::<Vec<_>>(), AT[0], AT[0]);
                let hands = [
                    shape!("shape-hand-flame"),
                    shape!("shape-hand-flake"),
                    shape!("shape-hand-flake-right"),
                    shape!("shape-hand-flame-right"),
                ];
                hands.iter().zip(&AT[1..]).for_each(|(h, at)| all.lay(&rows_of(h), HAND, *at));
                all.rows()
            },
            away: AWAY,
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape-swoons"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (0, &REST),
        (0, &HALF),
        (0, &COLD),
        (0, &HOT),
        (0, &HOPELESS),
        (0, &CRACK),
        (0, &SWOONS),
        (0, &SULKS),
        (0, &PEEPS),
        (1, &LEFT_HOT_SHUT),
        (1, &LEFT_HOT_SLAPS),
        (2, &LEFT_COLD_SHUT),
        (2, &LEFT_COLD_SLAPS),
        (3, &RIGHT_COLD_SHUT),
        (3, &RIGHT_COLD_SLAPS),
        (4, &RIGHT_HOT_SHUT),
        (4, &RIGHT_HOT_SLAPS),
    ],
    stages: &[Stage {
        standing: 0,
        pace: 1.0,
        steps: &[SAYS_COLD, RESTS, SAYS_HOT, RESTS, KISSES, RESTS, SAYS_HOPELESS, RESTS],
    }],
    aside: &[SWOON],
    keeps_aside: true,
    goes_on: true,
    only_cores: true,
    along_a_wall: true,
    in_turn: BARE,
    room: RoomOf {
        fair: true,
        // A screen before each hand.
        storm: &[strip(Laid::Post, (-8, -7), (-7, 2)), strip(Laid::Post, (7, -7), (8, 2))],
        ..NO_SHELTER
    },
    rule: Some(tells),
    ..PLAIN
};
/// All of it there at first is as large as it swoons: its heart is as strong as it is large there.
const AWAY: &[&str] = &[PALMS[0], HANDS[0], PALMS[1], HANDS[1], PALMS[2], HANDS[2], PALMS[3], HANDS[3]];
machines! {
    REST "shape";
}

const SAYS_COLD: Step = Step { lasts: 180, moves: Move::Rule(0), does: &[], open: BARE, warns: true, yields: false };
const SAYS_HOT: Step = Step { lasts: 330, moves: Move::Rule(1), ..SAYS_COLD };
const KISSES: Step = Step { lasts: 120, moves: Move::Rule(2), warns: false, ..SAYS_COLD };
/// Both hands down, then it sulks, then it peeps between its fingers.
const SAYS_HOPELESS: Step = Step { lasts: 870, moves: Move::Rule(3), ..SAYS_COLD };
const RESTS: Step = Step { lasts: 370, moves: Move::Still, warns: false, ..SAYS_COLD };
const SWOON: Step = Step { lasts: 900, moves: Move::Rule(4), warns: false, ..SAYS_COLD };

const FLAKE: Shot = Shot { color: 0, speed: 0.7, radius: 4.0, waits: 0, bounces: 0 };
const KISS: Shot = Shot { color: 1, speed: 0.42, radius: 10.0, waits: 60, bounces: 1 };
const SHOWS: u64 = 162;
const LANE: f32 = 18.0;
/// When the second lane is called; how far round a hand it slaps, when, until when it sulks, and peeps.
const AGAIN: u64 = 144;
const SLAP: (f32, u64) = (40.0, 180);
const SULKS_UNTIL: u64 = 440;
const PEEPS_UNTIL: u64 = 860;
/// Where the point of a hand is, from that of the machine.
const REACH: (f32, f32) = (66.0, 12.0);
/// What it takes to warm a palm, or to cool one, as a share of what would break it.
const FILLS: [f32; 2] = [0.001, 0.0006];
/// How little of it a palm may lose before it is off again.
const STAYS: f32 = 0.92;
/// A hand is only held out to who is on its side, so far from the middle: nobody holds both alone.
const BESIDE: f32 = 12.0;
/// One palm alone for so long opens the glass a crack, for so long; then not again for a while.
const TEASED: i32 = 270;
const AJAR: u64 = 220;
const NOT_AGAIN: u64 = 700;
/// Its hands swap once it lost that much; shy after that much, a hand shuts so long after one began
/// on it, for so long.
const SWAPS: f32 = 0.5;
const SHY: f32 = 0.75;
/// For how long after it swooned its hands stay shut.
const COY: u64 = 600;
const SHUTS_AFTER: u64 = 540;
const SHUT_FOR: u64 = 720;

/// `notes`: for how many ticks one palm alone was on; whether its hands are swapped. `each`: the two
/// palms, the left one first, `from` the last tick it was on, `until` that it is shut for;
/// then the crack, `from` and `until`; then, by palm, since when it is on. `prey`: how full of it each is.
fn tells(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = LOVE_TESTER.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (at, front) = (arena.as_in_its_frame(arena.point_of(0)), arena.front_of(0));
    let worn = arena.wear_of(HEART);
    let swoons = play.aside().is_some();
    let sulks = is(3) && (SLAP.1 + 40..SULKS_UNTIL).contains(&since);
    let peeps = is(3) && (SULKS_UNTIL..PEEPS_UNTIL).contains(&since);
    let slaps = is(3) && since < SLAP.1 + 40;

    // What reached each palm.
    let swapped = play.notes[1] == 1;
    let there = if swapped { [1, 3] } else { [0, 2] };
    let late = arena.late().filter(|(_, out)| !out).map(|(m, _)| m.at);
    let both = [Some(arena.player_soon_at(0)), late].map(|p| p.map(|p| arena.as_in_its_frame(p).0));
    let held_out = [-1.0, 1.0].map(|side| both.iter().flatten().any(|x| x * side > BESIDE));
    let mut felt = [play.prey.0, play.prey.1];
    for (side, k) in there.into_iter().enumerate() {
        // As half a mask does: it fills with what reaches it, and forgets.
        felt[side] = (felt[side] * RECEIVER_MEMORY + arena.wear_of(PALMS[k]) / FILLS[usize::from(k % 3 > 0)]).min(1.05);
        arena.mend_it(PALMS[k]);
        let was = play.each[side].from > 0 && tick < play.each[side].from + 2;
        if felt[side] >= if was { STAYS } else { 1.0 } && tick >= play.each[side].until && held_out[side] {
            if !was {
                play.each[3 + side].from = tick;
            }
            play.each[side].from = tick;
            // Shy: not for long.
            if worn > SHY && tick > play.each[3 + side].from + SHUTS_AFTER {
                play.each[side].until = tick + SHUT_FOR;
            }
        }
    }
    play.prey = (felt[0], felt[1]);
    let on = |side: usize| play.each[side].from > 0 && tick < play.each[side].from + 2;
    let on = [on(0), on(1)];
    if on == [true, true] && !swoons && !sulks && !peeps && !slaps {
        play.begins(ASIDE, tick, SWOON.lasts);
        // It holds nobody's hand for a while after.
        for side in 0..2 {
            play.each[side] = super::Does { what: 0, from: 0, until: tick + SWOON.lasts + COY };
        }
        play.prey = (0.0, 0.0);
        return;
    }
    // One alone.
    play.notes[0] = if on[0] != on[1] { play.notes[0] + 1 } else { 0 };
    if play.notes[0] == TEASED && tick > play.each[2].until + NOT_AGAIN && !swoons {
        (play.each[2].from, play.each[2].until) = (tick, tick + AJAR);
    }
    let ajar = tick < play.each[2].until;
    // Its hands swap as it comes to.
    if worn > SWAPS && swoons && tick + 1 >= play.until {
        play.notes[1] ^= 1;
    }

    if tick.is_multiple_of(4) {
        let pose = match () {
            _ if swoons => 7,
            _ if sulks => 8,
            _ if peeps => 9,
            _ if ajar => 6,
            _ if slaps => 5,
            _ if is(0) => 3,
            _ if is(1) => 4,
            _ if on[0] || on[1] => 2,
            _ => 1,
        };
        arena.take_the_pose(0, pose);
        for (k, side) in [(0, -1.0), (1, -1.0), (2, 1.0), (3, 1.0)] {
            let n = usize::from(side > 0.0);
            if there[n] != k || sulks || peeps {
                if arena.has_a_body(k + 1) {
                    arena.send_away(k + 1);
                }
                (play.acts[k + 1], play.bare[k + 1]) = (0, 0);
                continue;
            }
            let shut = swoons || tick < play.each[n].until || !held_out[n];
            arena.take_the_pose(
                k + 1,
                if slaps {
                    SLAPS
                } else if shut {
                    SHUT
                } else {
                    0
                },
            );
            // One that is on trembles.
            let shakes = if on[n] && tick % 16 < 8 { 1.0 } else { 0.0 };
            let spot = arena.in_its_frame((at.0 + side * REACH.0, at.1 + REACH.1 + shakes));
            arena.puts_a_body(k + 1, spot, front, false);
            (play.acts[k + 1], play.bare[k + 1]) = if slaps || shut { (0, 0) } else { (tick, tick + 5) };
        }
        (play.acts[0], play.bare[0]) = if swoons || peeps || ajar { (tick, tick + 5) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    let from = arena.in_its_frame((at.0, at.1 + 38.0));
    if is(0) && since == SHOWS {
        arena.fan_from_a_body(0, (9, 0.26), FLAKE, 30);
    }
    if is(1) && (since == 0 || since == AGAIN) {
        let to = arena.on_to_the_wall(from, arena.player_soon_at(90));
        arena.call_strike(Zone::Lane { from, to, half: LANE }, SHOWS + 9);
    }
    if is(2) && since == 0 {
        arena.throw_there(from, arena.player_soon_at(0), KISS);
    }
    if is(3) && since == 0 {
        for side in [-1.0, 1.0] {
            arena.strike_there(arena.in_its_frame((at.0 + side * REACH.0, at.1 + REACH.1 + 20.0)), SLAP.0, SLAP.1);
        }
    }
}
