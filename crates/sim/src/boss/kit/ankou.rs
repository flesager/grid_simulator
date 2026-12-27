// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ankou, level 30, the workman of death of Brittany. His cart is heard, then its ruts show,
//! then it comes. While the one who leads is there, they bend through the player; while the one
//! who loads is there, it comes by any wall. Then its wheels are bare; then he steps down. His
//! lantern is red: in its light, blue is green. Whoever fell here last rides on his cart.

use super::{Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Way};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, rows as rows_of};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;

const LEADER: &str = "the one who leads";
const LOADER: &str = "the one who loads";
const WHEELS: [&str; 2] = ["left wheel", "right wheel"];
const LIGHT: &str = "light";

/// Where each is drawn: side by side, a column between two; the cart from this column on.
const LEADER_WIDE: usize = 24;
const CART_AT: usize = LEADER_WIDE + 2;
const LOADER_AT: usize = CART_AT + 82 + 2;
const MAN_AT: usize = LOADER_AT + 29 + 2;
const HIGH: usize = 110;
/// Where those who walk by the cart are, from its top left corner.
const BESIDE: [(isize, usize); 2] = [(-14, 65), (73, 65)];
/// The point the cart turns round, in its own drawing.
const MIDDLE: (f32, f32) = (41.0, 58.0);

pub(crate) static ANKOU: Recipe = Recipe {
    name: "THE ANKOU",
    epithet: "you hear his cart before you see it",
    blueprint: || {
        let cart = |x0: usize, y0, x1: usize, y1| (CART_AT + x0, y0, CART_AT + x1, y1);
        let pieces = vec![
            Piece::new(WHEELS[0], 'g', cart(0, 48, 18, 105), Role::Limb),
            Piece::new(WHEELS[1], 'g', cart(64, 48, 82, 105), Role::Limb),
            Piece::new(LEADER, 'b', (0, 0, LEADER_WIDE, HIGH), Role::Limb).of_body(1),
            Piece::new(LOADER, 'r', (LOADER_AT, 0, LOADER_AT + 29, HIGH), Role::Limb).of_body(2),
            Piece::new(LIGHT, 'b', (MAN_AT, 0, MAN_AT + 59, HIGH), Role::Core).of_body(3),
            Piece::new("man", '#', (MAN_AT, 0, MAN_AT + 59, HIGH), Role::Armor).of_body(3),
            Piece::new("cart", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-ankou/shape.txt");
        let strength = |letter| match letter {
            'b' => 5.0,
            'r' => 4.5,
            _ => 6.5,
        };
        // Those beside the cart turn round the point it does: moved there, they are at its side.
        let middle = (CART_AT as f32 + MIDDLE.0, MIDDLE.1);
        let beside = |k: usize, at: usize| (at as f32 + MIDDLE.0 - BESIDE[k].0 as f32, middle.1);
        let pivots = vec![middle, beside(0, 0), beside(1, LOADER_AT), (MAN_AT as f32 + 29.0, 46.0)];
        Blueprint { reads: side_by_side, pivots, away: &[LIGHT, "man"], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[CREAKS, DRIVES, STOPS] },
        Stage { standing: 2, pace: 1.1, steps: &[CREAKS_AGAIN, DRIVES_ON, STOPS_BARE] },
        // On foot.
        Stage { standing: 0, pace: 1.0, steps: &[WALKS, WHETS, THROWS, OPENS] },
    ],
    flees: true,
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, light: &[SHOT_LEVELS[2]], ..NO_SHELTER },
    rule: Some(works),
    ..PLAIN
};

/// All of them on one drawing, the cart as it is read.
fn side_by_side(cart: &[&str]) -> Vec<String> {
    let mut rows = vec![vec![b'.'; MAN_AT + 59]; HIGH];
    let leader = rows_of(include_str!("../../../../../art/monsters/boss-ankou/shape-leader.txt"));
    let loader = rows_of(include_str!("../../../../../art/monsters/boss-ankou/shape-loader.txt"));
    let man = rows_of(include_str!("../../../../../art/monsters/boss-ankou/shape-foot.txt"));
    let all: [(&[&str], usize, usize); 4] =
        [(cart, CART_AT, 0), (&leader, 0, BESIDE[0].1), (&loader, LOADER_AT, BESIDE[1].1), (&man, MAN_AT, 0)];
    for (drawn, left, top) in all {
        for (y, line) in drawn.iter().enumerate() {
            rows[top + y][left..left + line.len()].copy_from_slice(line.as_bytes());
        }
    }
    rows.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
}

const WALKERS: &[&str] = &[LEADER, LOADER];
/// Nothing to see but the mist, then the ruts, all the way.
const CREAKS: Step = Step { lasts: 230, moves: Move::Still, does: &[], open: WALKERS, warns: false, yields: false };
/// As long as its ruts are.
const DRIVES: Step = Step { lasts: 900, moves: Move::Drive { speed: 0.9 }, ..CREAKS };
/// By the other wall, he whets his scythe.
const STOPS: Step = Step { lasts: 420, moves: Move::Still, ..CREAKS };
const CREAKS_AGAIN: Step = Step { open: &WHEELS, ..CREAKS };
const DRIVES_ON: Step = Step { open: &WHEELS, ..DRIVES };
const STOPS_BARE: Step = Step { open: &WHEELS, ..STOPS };

const WALKS: Step =
    Step { lasts: 330, moves: Move::Walk { speed: 0.42 }, does: &[], open: &[], warns: false, yields: false };
const WHETS: Step = Step { lasts: 130, moves: Move::Still, warns: true, ..WALKS };
const THROWS: Step = Step { lasts: 176, moves: Move::Still, ..WALKS };
/// His coat stays open.
const OPENS: Step = Step { lasts: 460, moves: Move::Still, open: &[LIGHT], ..WALKS };

/// Sparks from his whetstone.
const SPARK: Shot = Shot { color: 0, speed: 0.7, radius: 3.5, waits: 40, bounces: 0 };
/// When the ruts show, in ticks since it began to creak.
const RUTS_SHOW: u64 = 45;
/// The ground his scythe strikes, all round, between two circles; and how long it is shown.
const NEAR: f32 = 78.0;
const FAR: f32 = 130.0;
const SHOWN: u64 = 162;

/// `notes`: how many times the cart came.
fn works(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    if play.step == usize::MAX {
        return;
    }
    let since = tick - play.from;
    if play.stage == 2 {
        if !arena.is_the_man_there() {
            arena.send_the_cart_away();
            arena.bring_the_man();
        }
        match play.step {
            1 if since == 90 => sparks(arena, 5),
            2 if since == 0 => arena.swing_the_scythe(NEAR, FAR, SHOWN),
            _ => {}
        }
        return;
    }
    match play.step {
        0 if since == 0 => arena.send_the_cart_away(),
        0 if since == RUTS_SHOW => {
            play.notes[0] += 1;
            let way = Way { anywhere: arena.stands(LOADER), bends: arena.stands(LEADER) || play.stage == 1 };
            arena.lay_the_ruts(way, arena.somewhere().wrapping_add(play.notes[0] as u64));
        }
        1 if since == 0 => {
            arena.bring_the_cart();
            let speed = if let Move::Drive { speed } = DRIVES.moves { speed } else { 1.0 };
            play.until = tick + (arena.ruts_are_long() / speed) as u64;
        }
        2 if since == 60 || since == 240 => sparks(arena, 5),
        2 if since == 110 => arena.swing_the_scythe(78.0, 122.0, SHOWN),
        _ => {}
    }
}

/// At the player, blue or red; or as those of who fell here last did.
fn sparks(arena: &mut Arena, count: usize) {
    let color = arena.who_fell_here().unwrap_or(if arena.somewhere().is_multiple_of(2) { 0 } else { 2 });
    arena.fan_from_the_boss(count, 0.24, Shot { color, ..SPARK });
}
