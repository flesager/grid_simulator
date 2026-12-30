// SPDX-License-Identifier: GPL-3.0-or-later
//! Vertumnus, level 90: he was never the same twice. It is the season that two trees of three wear, and he
//! wears its face. Turn the year without him, two trees running: he is caught between two faces.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks};
use crate::structure::Rect;
use crate::tuning::{SHOT_LEVELS, YELLOW};
use std::f32::consts::PI;

/// His masks, one for each season he can wear: winter, spring, autumn.
const MASKS: [&str; 3] = ["winter", "spring", "autumn"];
const BUTTONHOLE: &str = "buttonhole";
const OPEN: &[&str] = &[MASKS[0], MASKS[1], MASKS[2], BUTTONHOLE];
const FACE: usize = 0;
const HIMSELF: usize = 1;

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 24.0,
        'g' => 19.0,
        'r' => 12.0,
        _ => 18.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-vertumnus/", $file, ".txt"))
    };
}

fn face(at: Rect) -> Vec<Piece> {
    vec![
        Piece::new(MASKS[0], 'b', at, Role::Limb),
        Piece::new(MASKS[1], 'g', at, Role::Limb),
        Piece::new(MASKS[2], 'r', at, Role::Limb),
        Piece::new("what grows", '#', at, Role::Armor),
    ]
}

fn himself(at: Rect) -> Vec<Piece> {
    vec![Piece::new(BUTTONHOLE, 'G', at, Role::Core), Piece::new("his coat", 'H', at, Role::Armor)]
}

/// Drawn with letters of his own: his box is over that of the face.
fn as_himself(rows: &[&str]) -> Vec<String> {
    let rows: Vec<String> = rows.iter().map(|r| r.replace('g', "G").replace(['#', 'o'], "H")).collect();
    if rows.iter().any(|r| r.contains('G')) {
        return rows;
    }
    // A speck where it would be.
    let speck = |(y, row): (usize, String)| -> String {
        let is_it = |x: usize, c: char| (38..44).contains(&y) && (34..42).contains(&x) && c != '.';
        row.chars().enumerate().map(|(x, c)| if is_it(x, c) { 'G' } else { c }).collect()
    };
    rows.into_iter().enumerate().map(speck).collect()
}

macro_rules! faces {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, "bgr"),
                pivots: vec![FACE_AT],
                ..Blueprint::new(shape!($file), face(ALL), strength)
            },
            ..PLAIN
        };)*
        /// The drawings of his face, by name: their places are their numbers, those of `POSES`, one further.
        const FACES: &[&str] = &["shape-caught", $($file),*];
        const COUNT: usize = FACES.len() - 1;
        const FACE_POSES: [(usize, &Recipe); COUNT] = [$((FACE, &$name)),*];
    };
}
macro_rules! him {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: as_himself,
                pivots: vec![CHEST],
                ..Blueprint::new(shape!($file), himself(ALL), strength)
            },
            ..PLAIN
        };)*
    };
}
const FACE_AT: (f32, f32) = (66.0, 54.0);
const CHEST: (f32, f32) = (38.0, 30.0);
faces! {
    WINTER "shape-winter";
    WINTER_NO_SPRING "shape-winter-no-spring";
    WINTER_ACTS "shape-winter-acts";
    WINTER_ACTS_NO_SPRING "shape-winter-acts-no-spring";
    WINTER_TURNS "shape-winter-turns";
    WINTER_TURNS_NO_SPRING "shape-winter-turns-no-spring";
    WINTER_SLIPS "shape-winter-slips";
    WINTER_SLIPS_NO_SPRING "shape-winter-slips-no-spring";
    SPRING "shape-spring";
    SPRING_NO_WINTER "shape-spring-no-winter";
    SPRING_ACTS "shape-spring-acts";
    SPRING_ACTS_NO_WINTER "shape-spring-acts-no-winter";
    SPRING_TURNS "shape-spring-turns";
    SPRING_TURNS_NO_WINTER "shape-spring-turns-no-winter";
    SPRING_SLIPS "shape-spring-slips";
    SPRING_SLIPS_NO_WINTER "shape-spring-slips-no-winter";
    AUTUMN "shape-autumn";
    AUTUMN_NO_WINTER "shape-autumn-no-winter";
    AUTUMN_NO_SPRING "shape-autumn-no-spring";
    AUTUMN_ALONE "shape-autumn-alone";
    AUTUMN_ACTS "shape-autumn-acts";
    AUTUMN_ACTS_NO_WINTER "shape-autumn-acts-no-winter";
    AUTUMN_ACTS_NO_SPRING "shape-autumn-acts-no-spring";
    AUTUMN_ACTS_ALONE "shape-autumn-acts-alone";
    AUTUMN_TURNS "shape-autumn-turns";
    AUTUMN_TURNS_NO_WINTER "shape-autumn-turns-no-winter";
    AUTUMN_TURNS_NO_SPRING "shape-autumn-turns-no-spring";
    AUTUMN_TURNS_ALONE "shape-autumn-turns-alone";
    AUTUMN_SLIPS "shape-autumn-slips";
    AUTUMN_SLIPS_NO_WINTER "shape-autumn-slips-no-winter";
    AUTUMN_SLIPS_NO_SPRING "shape-autumn-slips-no-spring";
    AUTUMN_SLIPS_ALONE "shape-autumn-slips-alone";
    CAUGHT_NO_WINTER "shape-caught-no-winter";
    CAUGHT_NO_SPRING "shape-caught-no-spring";
    CAUGHT_ALONE "shape-caught-alone";
    SUMMER "shape-summer";
    SUMMER_NO_WINTER "shape-summer-no-winter";
    SUMMER_NO_SPRING "shape-summer-no-spring";
    SUMMER_ALONE "shape-summer-alone";
}
him! {
    HIM_WALKS "shape-himself-walks";
    HIM_WALKS_2 "shape-himself-walks-2";
    HIM_TRIMS "shape-himself-trims";
    HIM_TRIMS_2 "shape-himself-trims-2";
    HIM_STRAIGHTENS "shape-himself-straightens";
}
const POSES: [(usize, &Recipe); COUNT + 5] = {
    const HIM: [(usize, &Recipe); 5] = [
        (HIMSELF, &HIM_WALKS),
        (HIMSELF, &HIM_WALKS_2),
        (HIMSELF, &HIM_TRIMS),
        (HIMSELF, &HIM_TRIMS_2),
        (HIMSELF, &HIM_STRAIGHTENS),
    ];
    let mut all = [HIM[0]; COUNT + 5];
    let mut k = 0;
    while k < all.len() {
        all[k] = if k < COUNT { FACE_POSES[k] } else { HIM[k - COUNT] };
        k += 1;
    }
    all
};
/// His drawings on foot, by number: the first is in the wrong coat.
const WRONG: usize = 0;
const ON_FOOT: [usize; 2] = [1, 2];
const TRIMMING: [usize; 2] = [3, 4];
const STRAIGHTENING: usize = 5;

/// The number of a drawing of his face, by what it is about and which masks are gone.
fn face_of(what: &str, gone: [bool; 2]) -> usize {
    // The season he wears, gone or not, is not told: he puts another one on at once.
    let suffix = match (what, gone) {
        (w, [_, true]) if w.starts_with("winter") => "-no-spring",
        (w, [true, _]) if w.starts_with("spring") => "-no-winter",
        (w, _) if w.starts_with("winter") || w.starts_with("spring") => "",
        (_, [false, false]) => "",
        (_, [true, false]) => "-no-winter",
        (_, [false, true]) => "-no-spring",
        _ => "-alone",
    };
    let file = format!("shape-{what}{suffix}");
    FACES.iter().position(|f| *f == file).expect("he is drawn so")
}

const SIZE: (usize, usize) = (132, 164);
const HIM_AT: (usize, usize) = (66, 138);

pub(crate) static VERTUMNUS: Recipe = Recipe {
    name: "VERTUMNUS",
    epithet: "he was never the same twice",
    blueprint: || {
        let mut pieces = face((0, 0, SIZE.0, 106));
        pieces.extend(himself((0, 106, SIZE.0, SIZE.1)).into_iter().map(|p| p.of_body(HIMSELF)));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&with_specks(rows, "bgr"), (66, 54), (66, 54));
                all.lay(&as_himself(&rows_of(shape!("shape-himself-wrong"))), (38, 30), HIM_AT);
                all.rows()
            },
            pivots: vec![FACE_AT, (HIM_AT.0 as f32, HIM_AT.1 as f32)],
            away: &[BUTTONHOLE, "his coat"],
            ..Blueprint::new(shape!("shape-caught"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WEARS, ACTS, WEARS, PLUMS, TURNS] },
        Stage { standing: 2, pace: 1.0, steps: &[WEARS, ACTS, WEARS, PLUMS, ACTS] },
        Stage { standing: 0, pace: 1.0, steps: &[WALKS, TRIMS] },
    ],
    aside: &[CAUGHT, SLIPS, NO_MASK],
    keeps_aside: true,
    helpless: 1.0,
    goes_on: true,
    along_a_wall: true,
    in_turn: OPEN,
    room: RoomOf {
        larger: true,
        laid: &[
            strip(Laid::Loose(SHOT_LEVELS[0]), (-28, -5), (-19, 4)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (19, -5), (28, 4)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (-5, 12), (4, 21)),
            // Summer: nobody ever asks for it.
            strip(Laid::Clipped(YELLOW), (19, 12), (27, 20)),
        ],
        ..NO_SHELTER
    },
    rule: Some(turns_the_year),
    besides: Some(|play, tick| Besides::Garden(year(play, tick))),
    ..PLAIN
};

const WEARS: Step = Step { lasts: 440, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// What his season does.
const ACTS: Step = Step { lasts: SHOWS + 180, moves: Move::Rule(1), warns: true, ..WEARS };
const PLUMS: Step = Step { lasts: 240, moves: Move::Rule(2), warns: true, ..WEARS };
/// He turns the year himself.
const TURNS: Step = Step { lasts: 230, moves: Move::Rule(3), ..WEARS };
/// Between two faces.
const CAUGHT: Step = Step { lasts: 900, moves: Move::Rule(4), ..WEARS };
/// The mask of the season slipped.
const SLIPS: Step = Step { lasts: 420, moves: Move::Rule(5), ..WEARS };
/// Nobody ever asked for it.
const NO_MASK: Step = Step { lasts: 1440, moves: Move::Rule(6), ..WEARS };
/// On foot, from tree to tree.
const WALKS: Step = Step { lasts: 540, moves: Move::Rule(7), ..WEARS };
const TRIMS: Step = Step { lasts: SHOWS + 10, moves: Move::Rule(8), warns: true, ..WEARS };

const SHOWS: u64 = 171;
/// How many of the trees make the year: the loose ones, told first.
const YEAR: usize = 3;
/// How long a tree stays as one taught it, once he only has autumn left.
const PUTS_BACK: u64 = 1080;
const PACE: f32 = 0.5;
const KNIFE: f32 = 46.0;
const LEAF: Shot = Shot { color: 2, speed: 0.8, radius: 5.0, waits: 0, bounces: 0 };
const PLUM: Shot = Shot { color: 0, speed: 0.7, radius: 4.5, waits: 0, bounces: 0 };
const NEAR: (f32, i32) = (84.0, 480);

/// `notes[0]`: the season he wears.
fn year(play: &Play, tick: u64) -> Option<GardenSight> {
    if play.runs[0].at == (0.0, 0.0) {
        return None;
    }
    let turns = VERTUMNUS.step(*play).is_some_and(|s| s.moves == Move::Rule(3));
    let near = if turns { (tick.saturating_sub(play.from) as f32 / 90.0).min(1.0) } else { 0.0 };
    let season = (play.stage < 2).then_some(play.notes[0] as usize);
    Some(GardenSight::Year { season, at: play.runs[0].at, turns: near })
}

/// `runs[0]`: his face; `runs[1]`: himself, once he is on foot, and where he goes; `notes[1]`: for how long
/// somebody has been near him; `notes[2]`: the tree he walks to; `notes[3]`: how often it was spring; `each`: the
/// tick each tree was found taught.
fn turns_the_year(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let has = |arena: &Arena, n: usize| arena.first_left(&[MASKS[n]]) == 0;
    let gone = [!has(arena, 0), !has(arena, 1)];
    let no_face = gone == [true, true] && !has(arena, 2);
    let step = VERTUMNUS.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        play.runs[0].at = arena.point_of(FACE);
        play.swings = arena.front_of(FACE);
        play.notes = [0, 0, 0, 0];
        // As it was when one left: the first season he has.
        play.notes[0] = (0..3).find(|&n| has(arena, n)).unwrap_or(2) as i32;
        arena.take_the_pose(FACE, face_of(MASKS[play.notes[0] as usize], gone));
    }
    let season = play.notes[0].clamp(0, 2) as usize;
    let caught = is(4) || is(6);
    for n in 0..4 {
        let bare = match n {
            3 => no_face && (caught || is(5)),
            _ => caught || is(5) && n == season,
        };
        (play.acts[n], play.bare[n]) = if bare { (tick, tick + 2) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let (sin, cos) = play.swings.sin_cos();
    let wants = SHOT_LEVELS[if no_face { 2 } else { season }];
    let next_season =
        |arena: &Arena, from: usize| (1..=3).map(|by| (from + by) % 3).find(|&n| has(arena, n)).unwrap_or(from);

    if caught {
        if no_face {
            arena.take_the_pose(HIMSELF, WRONG);
        } else {
            let what = if is(6) { "summer" } else { "caught" };
            arena.take_the_pose(FACE, face_of(what, gone));
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&VERTUMNUS);
            // The season one made, if he has it.
            let made = arena.lair_trees().iter().take(YEAR).find(|t| t.is_taught).map(|t| t.color);
            let made = made.and_then(|c| SHOT_LEVELS.iter().position(|&l| l == c)).filter(|&n| has(arena, n));
            play.notes[0] = made.unwrap_or_else(|| next_season(arena, season)) as i32;
            let color = SHOT_LEVELS[if no_face { 2 } else { play.notes[0] as usize }];
            (0..YEAR).for_each(|n| arena.paint_a_tree(n, color));
        }
        return;
    }
    // Two trees of three in another color: the year turned without him.
    let trees = arena.lair_trees();
    let taught = trees.iter().take(YEAR).filter(|t| t.is_taught && t.color != wants);
    let summer = taught.clone().filter(|t| t.color == YELLOW).count() == 2;
    if taught.count() >= 2 && !is(3) {
        arena.call_off_the_strikes();
        let (step, lasts) = if summer { (ASIDE + 2, NO_MASK.lasts) } else { (ASIDE, CAUGHT.lasts) };
        play.begins(step, tick + 1, lasts);
        return;
    }
    for (n, tree) in trees.iter().enumerate().take(YEAR) {
        if !tree.is_taught {
            play.each[n].from = 0;
            if tree.color != wants && !is(3) {
                arena.paint_a_tree(n, wants);
            }
        } else if play.each[n].from == 0 {
            play.each[n].from = tick;
        } else if play.stage == 1 && tick > play.each[n].from + PUTS_BACK {
            arena.paint_a_tree(n, wants);
        }
    }

    if no_face {
        walks_about(arena, play, tick, me);
        return;
    }
    // Somebody in his beard.
    let near = (me.0 - c.0).hypot(me.1 - c.1) < NEAR.0;
    play.notes[1] = if near { play.notes[1] + 1 } else { (play.notes[1] - 1).max(0) };
    if play.notes[1] == NEAR.1 {
        play.notes[1] = 0;
        arena.strike_there(c, NEAR.0, SHOWS);
    }
    let name = MASKS[season];
    if tick.is_multiple_of(9) {
        let what = match () {
            _ if is(1) || is(2) => format!("{name}-acts"),
            _ if is(3) => format!("{name}-turns"),
            _ if is(5) => format!("{name}-slips"),
            _ => name.to_owned(),
        };
        arena.take_the_pose(FACE, face_of(&what, gone));
    }
    if is(5) {
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&VERTUMNUS);
            // A season whose mask is broken is over: the year goes on by itself.
            if !has(arena, season) && !no_face {
                let next = next_season(arena, season);
                (0..YEAR).for_each(|n| arena.paint_a_tree(n, SHOT_LEVELS[next]));
                play.notes[0] = next as i32;
            }
        }
        return;
    }
    if is(3) {
        // The trees go first, and his face half a second later.
        if since == 90 {
            let next = next_season(arena, season);
            (0..YEAR).for_each(|n| arena.paint_a_tree(n, SHOT_LEVELS[next]));
        }
        if since == 180 {
            play.notes[0] = next_season(arena, season) as i32;
        }
        return;
    }
    if is(2) && since == 162 {
        for n in 0..9 {
            let way = play.swings + (n as f32 - 4.0) * 0.3;
            arena.throw_out(c, way, 66.0, Shot { color: season, ..PLUM });
        }
    }
    if is(1) {
        match season {
            0 if since.is_multiple_of(81) && since <= 162 => arena.strike_the_player(32.0, 50, SHOWS),
            1 if since == 0 => {
                // Four lanes, and ways between them; the next time, where the ways were.
                play.notes[3] += 1;
                let off = if play.notes[3] % 2 == 0 { 0.0 } else { 0.17 };
                for n in 0..4 {
                    let way = play.swings + (n as f32 - 1.5) * 0.48 + off;
                    let from = (c.0 + 40.0 * way.cos(), c.1 + 40.0 * way.sin());
                    let to = arena.on_to_the_wall(from, (from.0 + 10.0 * way.cos(), from.1 + 10.0 * way.sin()));
                    arena.call_strike(Zone::Lane { from, to, half: 15.0 }, SHOWS);
                }
            }
            2 if since == 0 => {
                let (wide, high) = arena.size_of_the_lair();
                let m = arena.middle_of_the_lair();
                // From one side to the other, over all of the room.
                let side = if me.0 > m.0 { 1.0 } else { -1.0 };
                let (from, to) = ((m.0 - side * 0.5 * wide, m.1), (m.0 + side * 0.5 * wide, m.1));
                arena.blow_later(Zone::Lane { from, to, half: 0.5 * high }, 0.4, (SHOWS, 170));
            }
            2 if since >= SHOWS && (since - SHOWS).is_multiple_of(36) => {
                let from = (c.0 + 60.0 * cos, c.1 + 60.0 * sin);
                let to = (me.1 - from.1).atan2(me.0 - from.0);
                for by in [-0.42, 0.0, 0.42] {
                    let on = (from.0 + 60.0 * (to + by).cos(), from.1 + 60.0 * (to + by).sin());
                    arena.throw_there(from, on, LEAF);
                }
            }
            _ => {}
        }
        if tick + 1 >= play.until {
            play.goes_on_to(ASIDE + 1, tick, SLIPS.lasts);
        }
    }
}

/// No face left: a shy man with a hat, from one tree to the next.
fn walks_about(arena: &mut Arena, play: &mut Play, tick: u64, me: (f32, f32)) {
    let step = VERTUMNUS.step(*play);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    if !arena.has_a_body(HIMSELF) {
        // He gets up, where the face was.
        arena.send_away(FACE);
        let at = (play.runs[0].at.0 + 30.0 * play.swings.cos(), play.runs[0].at.1 + 30.0 * play.swings.sin());
        play.runs[1].at = at;
        play.prey.0 = play.swings;
        arena.take_the_pose(HIMSELF, ON_FOOT[0]);
        arena.puts_a_body(HIMSELF, at, play.swings, false);
    }
    let c = play.runs[1].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    if is(5) {
        play.prey.0 += turn(play.prey.0, to_me).clamp(-0.005, 0.005);
        if tick.is_multiple_of(3) {
            arena.take_the_pose(HIMSELF, STRAIGHTENING);
            arena.puts_a_body(HIMSELF, c, play.prey.0, false);
        }
        return;
    }
    if is(8) {
        if since == 0 {
            arena.strike_there(c, KNIFE, SHOWS);
        }
        if since == 162 {
            // And what he pruned.
            for n in 0..6 {
                let way = to_me + (n as f32 + 0.5) * PI / 3.0;
                arena.throw_out(c, way, 34.0, Shot { speed: 0.6, ..LEAF });
            }
        }
        if tick.is_multiple_of(3) {
            arena.take_the_pose(HIMSELF, TRIMMING[(since / 20 % 2) as usize]);
            arena.puts_a_body(HIMSELF, c, play.prey.0, false);
        }
        if tick + 1 >= play.until {
            play.prey.0 = to_me;
            arena.take_the_pose(HIMSELF, STRAIGHTENING);
            arena.puts_a_body(HIMSELF, c, to_me, false);
            play.goes_on_to(ASIDE + 1, tick, SLIPS.lasts);
        }
        return;
    }
    if since == 0 {
        play.notes[2] = (play.notes[2] + 1) % YEAR as i32;
        // Beside it, not among its leaves: he would like to be.
        play.runs[1].to = arena.out_of_a_tree(arena.lair_trees()[play.notes[2] as usize].at, 64.0);
    }
    let (at, left) = play.runs[1].on_by(PACE);
    play.runs[1].at = at;
    let way = if left > 4.0 { (play.runs[1].to.1 - at.1).atan2(play.runs[1].to.0 - at.0) } else { to_me };
    play.prey.0 += turn(play.prey.0, way).clamp(-0.04, 0.04);
    if tick.is_multiple_of(3) {
        arena.take_the_pose(HIMSELF, ON_FOOT[(since / 27 % 2) as usize]);
        arena.puts_a_body(HIMSELF, at, play.prey.0, false);
    }
    if left <= PACE && since > 120 {
        play.until = tick + 1;
    }
}
