// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rat King, level 32: six rats tied by their tails, in a ball of ice. Each pulls its way: they
//! go where most of them pull. Three that are next to one another gone, the others run it into a
//! wall, and the ball cracks: only heat undoes such a knot.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::structure::Rect;

/// Clockwise from behind, and where each is on the drawing.
const RATS: [(&str, char, Rect); 6] = [
    ("back rat", 'b', (38, 0, 66, 37)),
    ("back right rat", 'r', (69, 26, 104, 57)),
    ("front right rat", 'g', (69, 63, 104, 94)),
    ("front rat", 'g', (38, 84, 66, 119)),
    ("front left rat", 'b', (0, 63, 35, 94)),
    ("back left rat", 'r', (0, 26, 35, 57)),
];
const HEART: &str = "heart";
const TEETH: &[&str] = &[RATS[0].0, RATS[1].0, RATS[2].0, RATS[3].0, RATS[4].0, RATS[5].0];
const ALL_OF_IT: &[&str] = &[RATS[0].0, RATS[1].0, RATS[2].0, RATS[3].0, RATS[4].0, RATS[5].0, HEART];

pub(crate) static RAT_KING: Recipe = Recipe {
    name: "THE RAT KING",
    epithet: "six that pull, each its way",
    blueprint: || {
        let mut pieces: Vec<Piece> =
            RATS.into_iter().map(|(name, letter, within)| Piece::new(name, letter, within, Role::Limb)).collect();
        // Its heart is not shut in by the rats, but by the ball: a body of its own, that goes with
        // them.
        pieces.push(Piece::new(HEART, 'r', (36, 44, 68, 77), Role::Core).of_body(1));
        pieces.push(Piece::new("knot", '#', ALL, Role::Armor));
        let shape = include_str!("../../../../../art/monsters/boss-rat-king/shape-bare.txt");
        let strength = |letter| if letter == 'r' { 6.0 } else { 7.0 };
        Blueprint { pivots: vec![(52.0, 60.0); 2], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[CRAWLS, LEANS, GOES, BITES] }],
    aside: &[STUNNED],
    only_cores: true,
    room: NO_SHELTER,
    rule: Some(pull),
    ..PLAIN
};

const HALF: f32 = 58.0;
/// All of them together: to them, slowly, turning.
const CRAWLS: Step = Step { lasts: 420, moves: Move::Still, does: &[], open: TEETH, warns: false, yields: false };
/// The tails on one side stretch: one sees where it will go.
const LEANS: Step = Step { lasts: 165, moves: Move::Own { half: HALF }, warns: true, ..CRAWLS };
const GOES: Step = Step { lasts: 500, moves: Move::Own { half: HALF }, ..CRAWLS };
/// The two rats nearest to them bite.
const BITES: Step = Step { lasts: 400, moves: Move::Still, does: LASHES, warns: true, ..CRAWLS };
/// A tail comes down where they are, then where they go: no corner is a shelter.
const LASHES: &[Timed] = &[aims(20, 0), lash(21), aims(200, 160), lash(201)];
const fn aims(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Aim { ahead, apart: 0.0 } }
}
const fn lash(at: u64) -> Timed {
    Timed { at, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 160 } }
}
/// Against a wall: the ball of ice is cracked.
const STUNNED: Step = Step { lasts: 600, moves: Move::Still, open: ALL_OF_IT, ..CRAWLS };

/// How fast it crawls, then goes for each rat too many on one side; from how fast a wall stuns it.
const CRAWL: f32 = 0.35;
const A_RAT: f32 = 0.55;
const MOST: f32 = 1.2;
const STUNS: f32 = 0.7;
/// How far past its nose a rat bites, and how wide.
const TEETH_REACH: (f32, f32) = (24.0, 22.0);
/// How many come back after it was stunned.
const COME_BACK: usize = 2;

/// `notes`: how hard they pull one way, in hundredths of a rat.
fn pull(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    play.body = 0;
    if play.step == usize::MAX {
        return;
    }
    let since = tick - play.from;
    match play.step {
        0 => {
            if since == 0 {
                arena.takes_its_mark(play, 0);
            }
            play.runs[0].to = arena.spot_for(0, arena.player_soon_at(0));
            // It only shoves who is in its way.
            arena.slide_together(play, &[0, 1], CRAWL, i64::from(tick.is_multiple_of(9)));
        }
        1 if since == 0 => {
            let at = arena.point_of(0);
            let standing = RATS.iter().filter(|r| arena.stands(r.0));
            let ways = standing.filter_map(|r| arena.way_to_a_part(r.0));
            let (x, y) = ways.fold((0.0, 0.0), |sum: (f32, f32), way| (sum.0 + way.0, sum.1 + way.1));
            arena.takes_its_mark(play, 0);
            // Nobody left to hold it: the ball rolls to them, as fast as it can.
            let alone = RATS.iter().all(|r| !arena.stands(r.0));
            let hard = if alone { MOST / A_RAT } else { x.hypot(y) };
            play.notes[0] = (100.0 * hard) as i32;
            // As many on each side: to them, all together.
            let me = arena.player_soon_at(60);
            let way = if hard > 0.5 && !alone { (x, y) } else { (me.0 - at.0, me.1 - at.1) };
            play.runs[0].to = arena.end_of_a_slide(0, at, way);
        }
        2 => {
            let hard = play.notes[0] as f32 / 100.0;
            let speed = if hard > 0.5 { (A_RAT * hard).min(MOST) } else { 1.5 * CRAWL };
            let there = arena.slide_together(play, &[0, 1], speed, 0);
            arena.run_over(0, events);
            if there && speed >= STUNS {
                play.begins(ASIDE, tick, STUNNED.lasts);
            } else if there {
                play.until = tick + 1;
            }
        }
        3 if since == 0 => {
            let me = arena.player_soon_at(0);
            let mut near: Vec<&'static str> = RATS.iter().map(|r| r.0).filter(|r| arena.stands(r)).collect();
            near.sort_by(|a, b| arena.far_from_a_part(a, me).total_cmp(&arena.far_from_a_part(b, me)));
            for name in near.into_iter().take(2) {
                arena.strike_beyond(name, TEETH_REACH.0, TEETH_REACH.1, 160);
            }
        }
        ASIDE if tick + 1 >= play.until => {
            let gone = RATS.iter().map(|r| r.0).filter(|r| !arena.stands(r)).collect::<Vec<_>>();
            // Not always the same.
            let from = arena.somewhere() as usize;
            for k in 0..COME_BACK.min(gone.len()) {
                arena.regrow(play, gone[(from + k * (gone.len() / 2).max(1)) % gone.len()]);
            }
        }
        _ => {}
    }
}
