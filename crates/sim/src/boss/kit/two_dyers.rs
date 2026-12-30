// SPDX-License-Identifier: GPL-3.0-or-later
//! The Two Dyers, level 85: one red, one blue, not one word. Each is very proud of his two trees. Dye one of
//! them in the other's color: he knows at once who did it, marches over, and they quarrel.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::PI;

const RED_SLEEVE: &str = "red sleeve";
const RED_APRON: &str = "his apron";
const BLUE_SLEEVE: &str = "blue sleeve";
const BLUE_APRON: &str = "the other's apron";
const SHARED: &str = "the tub they share";
const OPEN: &[&str] = &[RED_SLEEVE, RED_APRON, BLUE_SLEEVE, BLUE_APRON, SHARED];
/// The two of them, by body; then the tub they share, and one each.
const RED: usize = 0;
const BLUE: usize = 1;
const BOTH: usize = 2;
const TUBS: [usize; 2] = [3, 4];

fn strength(letter: char) -> f32 {
    match letter {
        'r' => 13.0,
        'b' => 28.0,
        'g' => 22.0,
        _ => 22.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-two-dyers/", $file, ".txt"))
    };
}

fn red(at: Rect) -> Vec<Piece> {
    vec![
        Piece::new(RED_SLEEVE, 'r', at, Role::Limb),
        Piece::new(RED_APRON, 'g', at, Role::Limb),
        Piece::new("the red one", '#', at, Role::Armor),
    ]
}

fn blue(at: Rect) -> Vec<Piece> {
    vec![
        Piece::new(BLUE_SLEEVE, 'b', at, Role::Limb),
        Piece::new(BLUE_APRON, 'g', at, Role::Limb),
        Piece::new("the blue one", '#', at, Role::Armor),
    ]
}

macro_rules! dyers {
    ($files:ident $pieces:ident $specks:literal $at:ident $first:literal; $($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, $specks),
                pivots: vec![$at],
                ..Blueprint::new(shape!($file), $pieces(ALL), strength)
            },
            ..PLAIN
        };)*
        /// Its drawings, by name: their places are their numbers.
        const $files: &[&str] = &[$first, $($file),*];
    };
}
const RED_AT: (f32, f32) = (38.0, 38.0);
const BLUE_AT: (f32, f32) = (31.0, 38.0);
dyers! {
    RED_FILES red "rg" RED_AT "shape-red-shouts";
    RED_WALKS "shape-red-walks";
    RED_WALKS_GREEN "shape-red-walks-green";
    RED_WALKS_EMPTY "shape-red-walks-empty";
    RED_WALKS_2 "shape-red-walks-2";
    RED_WALKS_2_GREEN "shape-red-walks-2-green";
    RED_WALKS_2_EMPTY "shape-red-walks-2-empty";
    RED_WARNS "shape-red-warns";
    RED_WARNS_GREEN "shape-red-warns-green";
    RED_WARNS_EMPTY "shape-red-warns-empty";
    RED_THROWS "shape-red-throws";
    RED_THROWS_GREEN "shape-red-throws-green";
    RED_THROWS_EMPTY "shape-red-throws-empty";
    RED_RESTS "shape-red-rests";
    RED_RESTS_GREEN "shape-red-rests-green";
    RED_TIDIES "shape-red-tidies";
    RED_TIDIES_GREEN "shape-red-tidies-green";
    RED_TIDIES_EMPTY "shape-red-tidies-empty";
    RED_POINTS "shape-red-points";
    RED_POINTS_GREEN "shape-red-points-green";
    RED_POINTS_EMPTY "shape-red-points-empty";
    RED_STRETCHES "shape-red-stretches";
    RED_STRETCHES_GREEN "shape-red-stretches-green";
    RED_STRETCHES_EMPTY "shape-red-stretches-empty";
    RED_SHOUTS_GREEN "shape-red-shouts-green";
    RED_SHOUTS_EMPTY "shape-red-shouts-empty";
}
dyers! {
    BLUE_FILES blue "bg" BLUE_AT "shape-blue-shouts";
    BLUE_WALKS "shape-blue-walks";
    BLUE_WALKS_GREEN "shape-blue-walks-green";
    BLUE_WALKS_EMPTY "shape-blue-walks-empty";
    BLUE_WALKS_2 "shape-blue-walks-2";
    BLUE_WALKS_2_GREEN "shape-blue-walks-2-green";
    BLUE_WALKS_2_EMPTY "shape-blue-walks-2-empty";
    BLUE_WARNS "shape-blue-warns";
    BLUE_WARNS_GREEN "shape-blue-warns-green";
    BLUE_WARNS_EMPTY "shape-blue-warns-empty";
    BLUE_THROWS "shape-blue-throws";
    BLUE_THROWS_GREEN "shape-blue-throws-green";
    BLUE_THROWS_EMPTY "shape-blue-throws-empty";
    BLUE_RESTS "shape-blue-rests";
    BLUE_RESTS_GREEN "shape-blue-rests-green";
    BLUE_TIDIES "shape-blue-tidies";
    BLUE_TIDIES_GREEN "shape-blue-tidies-green";
    BLUE_TIDIES_EMPTY "shape-blue-tidies-empty";
    BLUE_POINTS "shape-blue-points";
    BLUE_POINTS_GREEN "shape-blue-points-green";
    BLUE_POINTS_EMPTY "shape-blue-points-empty";
    BLUE_STRETCHES "shape-blue-stretches";
    BLUE_STRETCHES_GREEN "shape-blue-stretches-green";
    BLUE_STRETCHES_EMPTY "shape-blue-stretches-empty";
    BLUE_SHOUTS_GREEN "shape-blue-shouts-green";
    BLUE_SHOUTS_EMPTY "shape-blue-shouts-empty";
}

/// The number of a drawing of one of them: what he does, and how much of his is gone.
fn pose(who: usize, does: &str, gone: usize) -> usize {
    let (files, name) = if who == RED { (RED_FILES, "red") } else { (BLUE_FILES, "blue") };
    let wanted = |suffix: &str| format!("shape-{name}-{does}{suffix}");
    let file = wanted(["", "-green", "-empty"][gone.min(2)]);
    files.iter().position(|f| *f == file).expect("he is drawn so")
}

const SIZE: (usize, usize) = (143, 111);
const AT: [(usize, usize); 5] = [(38, 38), (106, 38), (71, 94), (20, 94), (122, 94)];

pub(crate) static TWO_DYERS: Recipe = Recipe {
    name: "THE TWO DYERS",
    epithet: "one red, one blue, not one word",
    blueprint: || {
        let mut pieces = red((0, 0, 75, 75));
        pieces.extend(blue((75, 0, 143, 75)).into_iter().map(|p| p.of_body(BLUE)));
        pieces.push(Piece::new(SHARED, 'G', (50, 77, 92, SIZE.1), Role::Core).of_body(BOTH));
        pieces.push(Piece::new("its staves", '#', (50, 77, 92, SIZE.1), Role::Armor).of_body(BOTH));
        pieces.push(Piece::new("red tub", '#', (0, 77, 40, SIZE.1), Role::Armor).of_body(TUBS[0]));
        pieces.push(Piece::new("blue tub", '#', (102, 77, 142, SIZE.1), Role::Armor).of_body(TUBS[1]));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&with_specks(rows, "rg"), (38, 38), AT[0]);
                all.lay(&rows_of(shape!("shape-blue-shouts")), (31, 38), AT[1]);
                let shared: Vec<String> =
                    rows_of(shape!("shape-tub-shared-bare")).iter().map(|r| r.replace('g', "G")).collect();
                all.lay(&shared, (21, 17), AT[2]);
                all.lay(&rows_of(shape!("shape-tub-red")), (20, 17), AT[3]);
                all.lay(&rows_of(shape!("shape-tub-blue")), (20, 17), AT[4]);
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            away: &[SHARED, "its staves"],
            ..Blueprint::new(shape!("shape-red-shouts"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (0, &RED_WALKS),
        (0, &RED_WALKS_GREEN),
        (0, &RED_WALKS_EMPTY),
        (0, &RED_WALKS_2),
        (0, &RED_WALKS_2_GREEN),
        (0, &RED_WALKS_2_EMPTY),
        (0, &RED_WARNS),
        (0, &RED_WARNS_GREEN),
        (0, &RED_WARNS_EMPTY),
        (0, &RED_THROWS),
        (0, &RED_THROWS_GREEN),
        (0, &RED_THROWS_EMPTY),
        (0, &RED_RESTS),
        (0, &RED_RESTS_GREEN),
        (0, &RED_TIDIES),
        (0, &RED_TIDIES_GREEN),
        (0, &RED_TIDIES_EMPTY),
        (0, &RED_POINTS),
        (0, &RED_POINTS_GREEN),
        (0, &RED_POINTS_EMPTY),
        (0, &RED_STRETCHES),
        (0, &RED_STRETCHES_GREEN),
        (0, &RED_STRETCHES_EMPTY),
        (0, &RED_SHOUTS_GREEN),
        (0, &RED_SHOUTS_EMPTY),
        (1, &BLUE_WALKS),
        (1, &BLUE_WALKS_GREEN),
        (1, &BLUE_WALKS_EMPTY),
        (1, &BLUE_WALKS_2),
        (1, &BLUE_WALKS_2_GREEN),
        (1, &BLUE_WALKS_2_EMPTY),
        (1, &BLUE_WARNS),
        (1, &BLUE_WARNS_GREEN),
        (1, &BLUE_WARNS_EMPTY),
        (1, &BLUE_THROWS),
        (1, &BLUE_THROWS_GREEN),
        (1, &BLUE_THROWS_EMPTY),
        (1, &BLUE_RESTS),
        (1, &BLUE_RESTS_GREEN),
        (1, &BLUE_TIDIES),
        (1, &BLUE_TIDIES_GREEN),
        (1, &BLUE_TIDIES_EMPTY),
        (1, &BLUE_POINTS),
        (1, &BLUE_POINTS_GREEN),
        (1, &BLUE_POINTS_EMPTY),
        (1, &BLUE_STRETCHES),
        (1, &BLUE_STRETCHES_GREEN),
        (1, &BLUE_STRETCHES_EMPTY),
        (1, &BLUE_SHOUTS_GREEN),
        (1, &BLUE_SHOUTS_EMPTY),
    ],
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[STROLL, BUCKET, STROLL, PADDLE, STROLL, CLOTH] },
        Stage { standing: 2, pace: 1.0, steps: &[STROLL, PADDLE, STROLL, CLOTH, STROLL, BUCKET] },
        Stage { standing: 0, pace: 1.0, steps: &[STROLL, BUCKET, STROLL, CLOTH, STROLL, PADDLE] },
    ],
    aside: &[QUARREL, WRINGS, LEANS, MARCH, TUB_OPENS],
    keeps_aside: true,
    helpless: 1.3,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        larger: true,
        laid: &[
            strip(Laid::Loose(SHOT_LEVELS[2]), (-28, -17), (-20, -9)),
            strip(Laid::Loose(SHOT_LEVELS[2]), (-28, 9), (-20, 17)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (20, -17), (28, -9)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (20, 9), (28, 17)),
            // The one they share, in the end.
            strip(Laid::Loose(SHOT_LEVELS[1]), (-4, -21), (4, -13)),
        ],
        ..NO_SHELTER
    },
    rule: Some(are_not_on_speaking_terms),
    besides: Some(|play, tick| Besides::Garden(dye(play, tick))),
    ..PLAIN
};

const STROLL: Step = Step { lasts: 330, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const BUCKET: Step = Step { lasts: SHOWS + 20, moves: Move::Rule(1), warns: true, ..STROLL };
const PADDLE: Step = Step { lasts: SHOWS + 40, moves: Move::Rule(2), warns: true, ..STROLL };
/// One goes up, one goes down, without a look.
const CLOTH: Step = Step { lasts: GATHERS + 3 * APART + SHOWS + 40, moves: Move::Rule(3), warns: true, ..STROLL };
/// Nose to nose.
const QUARREL: Step = Step { lasts: 900, moves: Move::Rule(4), ..STROLL };
const WRINGS: Step = Step { lasts: 330, moves: Move::Rule(5), ..STROLL };
const LEANS: Step = Step { lasts: 330, moves: Move::Rule(6), ..STROLL };
/// He knows at once who did it.
const MARCH: Step = Step { lasts: 420, moves: Move::Rule(7), ..STROLL };
const TUB_OPENS: Step = Step { lasts: 300, moves: Move::Rule(8), ..STROLL };

const SHOWS: u64 = 171;
const GATHERS: u64 = 110;
const APART: u64 = 45;
const WALKS: f32 = 0.45;
const MARCHES: f32 = 0.95;
const SPLASH: f32 = 46.0;
const DYE: f32 = 22.0;
/// The free end of the cloth.
const FREE: f32 = 54.0;
/// How far apart they stand as they shout, by whether their tub is between them.
const NOSES: [f32; 2] = [46.0, 82.0];
/// Where each is at home, from the middle of the room; his tub, behind him; the one they share.
const HOME: [(f32, f32); 2] = [(-86.0, 0.0), (86.0, 0.0)];
const TUB: [(f32, f32); 2] = [(-150.0, 0.0), (150.0, 0.0)];
const NEAR: (f32, i32) = (54.0, 540);

/// `runs[0..2]`: where they are, and go; `runs[2]`: the cloth, from end to end; `left`: the last puddle, there
/// until `each[0].until`; `aimed`: where they quarrel.
fn dye(play: &Play, tick: u64) -> Option<GardenSight> {
    if play.runs[0].at == (0.0, 0.0) {
        return None;
    }
    let step = TWO_DYERS.step(*play).map(|s| s.moves);
    let since = tick.saturating_sub(play.from);
    let cloth = (step == Some(Move::Rule(3)) && since >= GATHERS).then_some((play.runs[2].at, play.runs[2].to));
    let puddle = (tick < play.each[0].until).then_some(play.left);
    let quarrel = (play.aside() == Some(0)).then_some(play.aimed);
    Some(GardenSight::Dye { cloth, puddle, quarrel })
}

/// `swings`, `prey.0`: the ways they face; `notes[1]`, `notes[2]`: for how long somebody has been near each;
/// `notes[3]`: the end of the cloth that is free, -1 on the left.
fn are_not_on_speaking_terms(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let gone = [arena.first_left(&[RED_SLEEVE, RED_APRON]), arena.first_left(&[BLUE_SLEEVE, BLUE_APRON])];
    let peace = gone == [2, 2];
    let step = TWO_DYERS.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (me, m) = (arena.player_soon_at(0), arena.middle_of_the_lair());
    let (wide, high) = arena.size_of_the_lair();
    let on = |(x, y): (f32, f32)| (m.0 + x, m.1 + y);
    if play.runs[0].at == (0.0, 0.0) {
        for who in [RED, BLUE] {
            play.runs[who].at = arena.point_of(who);
            play.runs[who].to = play.runs[who].at;
        }
        (play.swings, play.prey.0) = (PI, 0.0);
        for (n, &tub) in TUBS.iter().enumerate() {
            arena.puts_a_body(tub, on(TUB[n]), arena.front_of(tub), false);
        }
    }
    // Their own trees, or in the end the one of both.
    (0..4).for_each(|n| arena.peck_bare(n, peace));
    arena.peck_bare(4, !peace);
    let shouting = is(4);
    let bare = [shouting || is(5), shouting || is(5), shouting || is(6), shouting || is(6), shouting || is(8)];
    for (n, bare) in bare.into_iter().enumerate() {
        (play.acts[n], play.bare[n]) = if bare { (tick, tick + 2) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    let to_me = |at: (f32, f32)| (me.1 - at.1).atan2(me.0 - at.0);
    let face = |play: &mut Play, who: usize, wants: f32, most: f32| {
        let way = if who == RED { &mut play.swings } else { &mut play.prey.0 };
        *way += turn(*way, wants).clamp(-most, most);
    };
    let way_of = |play: &Play, who: usize| if who == RED { play.swings } else { play.prey.0 };
    let draws = |arena: &mut Arena, play: &Play, who: usize, does: &str| {
        arena.take_the_pose(who, pose(who, does, gone[who]));
        arena.puts_a_body(who, play.runs[who].at, way_of(play, who), false);
    };
    // Once both have nothing left on them, their tub is there, between them.
    if peace && !arena.has_a_body(BOTH) {
        arena.puts_a_body(BOTH, on((0.0, 0.0)), PI / 2.0, false);
    }

    if is(4) {
        if tick.is_multiple_of(3) {
            for who in [RED, BLUE] {
                draws(arena, play, who, "shouts");
            }
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&TWO_DYERS);
            for (n, tree) in arena.lair_trees().iter().enumerate() {
                arena.paint_a_tree(n, tree.first);
            }
        }
        return;
    }
    if is(7) {
        let mut there = true;
        for who in [RED, BLUE] {
            let (at, left) = play.runs[who].on_by(MARCHES);
            play.runs[who].at = at;
            there &= left <= MARCHES;
            let other = play.runs[1 - who].at;
            face(play, who, (other.1 - at.1).atan2(other.0 - at.0), 0.06);
        }
        if tick.is_multiple_of(3) {
            for who in [RED, BLUE] {
                let points = since < 60;
                draws(
                    arena,
                    play,
                    who,
                    if points {
                        "points"
                    } else if (since / 18).is_multiple_of(2) {
                        "walks"
                    } else {
                        "walks-2"
                    },
                );
            }
        }
        if there || tick + 1 >= play.until {
            for who in [RED, BLUE] {
                play.runs[who].at = play.runs[who].to;
            }
            (play.swings, play.prey.0) = (0.0, PI);
            for who in [RED, BLUE] {
                draws(arena, play, who, "shouts");
            }
            play.goes_on_to(ASIDE, tick, QUARREL.lasts);
        }
        return;
    }

    // A tree in the wrong color.
    let trees = arena.lair_trees();
    if let Some((n, tree)) = trees.iter().enumerate().find(|(_, t)| t.is_taught && t.color != t.first) {
        let is_the_others = if n == 4 {
            tree.color == SHOT_LEVELS[0] || tree.color == SHOT_LEVELS[2]
        } else {
            tree.color == SHOT_LEVELS[if n < 2 { 0 } else { 2 }]
        };
        if is_the_others {
            arena.call_off_the_strikes();
            // In the open, both sides of each free.
            let y = (me.1 - m.1).clamp(-30.0, 30.0) * if peace { 0.0 } else { 1.0 };
            play.aimed = on((0.0, y));
            let half = NOSES[usize::from(peace)] / 2.0;
            play.runs[RED].to = (play.aimed.0 - half, play.aimed.1);
            play.runs[BLUE].to = (play.aimed.0 + half, play.aimed.1);
            play.begins(ASIDE + 3, tick + 1, MARCH.lasts);
            return;
        }
        // Neither of them did that: two buckets at once.
        arena.paint_a_tree(n, tree.first);
        arena.strike_the_player(SPLASH, 30, SHOWS);
        arena.strike_the_player(SPLASH, 90, SHOWS + 40);
    }

    // Nobody stays at the elbow of either.
    for who in [RED, BLUE] {
        let at = play.runs[who].at;
        let near = (me.0 - at.0).hypot(me.1 - at.1) < NEAR.0;
        play.notes[1 + who] = if near { play.notes[1 + who] + 1 } else { (play.notes[1 + who] - 1).max(0) };
        if play.notes[1 + who] == NEAR.1 {
            play.notes[1 + who] = 0;
            arena.strike_there(at, 46.0, SHOWS);
        }
    }

    let acting = if is(1) {
        Some(RED)
    } else if is(2) {
        Some(BLUE)
    } else {
        None
    };
    if is(1) && since == 0 {
        let at = arena.player_soon_at(50);
        play.left = at;
        arena.strike_there(at, SPLASH, SHOWS);
    }
    if is(1) && since == SHOWS {
        play.each[0].until = tick + 540;
    }
    if is(2) && since == 0 {
        let c = play.runs[BLUE].at;
        let to = arena.on_to_the_wall(c, arena.player_soon_at(45));
        arena.call_strike(Zone::Lane { from: c, to, half: DYE }, SHOWS);
    }
    if is(3) {
        if since == 0 {
            // Its free end is the farther from the ship.
            play.notes[3] = if me.0 > m.0 { -1 } else { 1 };
        }
        let side = play.notes[3] as f32;
        let ends = [m.0 - side * (0.5 * wide - 4.0), m.0 + side * (0.5 * wide - FREE)];
        let row = |n: u64| m.1 - 0.5 * high + (n as f32 + 0.5) * high / 4.0;
        if since >= GATHERS && (since - GATHERS).is_multiple_of(APART) && since <= GATHERS + 3 * APART {
            let y = row((since - GATHERS) / APART);
            arena.call_strike(Zone::Lane { from: (ends[0], y), to: (ends[1], y), half: high / 8.0 + 1.0 }, SHOWS);
        }
        // Where it is now, as it comes down the room.
        let down = (since as f32 - (GATHERS + SHOWS) as f32) / (3 * APART) as f32;
        let y = row(0) + down.clamp(0.0, 1.0) * (row(3) - row(0));
        (play.runs[2].at, play.runs[2].to) = ((ends[0], y), (ends[1], y));
    }

    for who in [RED, BLUE] {
        let rests = is(5) && who == RED || is(6) && who == BLUE;
        let c = play.runs[who].at;
        if since == 0 && !rests && acting != Some(who) {
            // About their own side of the room, a little toward the ship.
            let home = on(HOME[who]);
            let side = if who == RED { -1.0 } else { 1.0 };
            let x = (0.4 * (me.0 - home.0)).clamp(-26.0, 26.0) + home.0;
            play.runs[who].to =
                (if is(3) { home.0 + side * 10.0 } else { x }, home.1 + (0.5 * (me.1 - home.1)).clamp(-40.0, 40.0));
        }
        let moves = !rests && acting != Some(who);
        let (at, left) = play.runs[who].on_by(if moves { WALKS } else { 0.0 });
        play.runs[who].at = at;
        face(play, who, to_me(c), if rests { 0.005 } else { 0.02 });
        if tick.is_multiple_of(3) {
            let steps = left > 3.0 && moves;
            let does = match () {
                _ if rests && gone[who] < 2 => "rests",
                _ if acting == Some(who) => {
                    if since >= SHOWS - 6 {
                        "throws"
                    } else {
                        "warns"
                    }
                }
                _ if is(3) => "stretches",
                _ if steps && since / 24 % 2 == 1 => "walks-2",
                _ if steps => "walks",
                _ if is(0) && since > 200 => "tidies",
                _ => "walks",
            };
            draws(arena, play, who, does);
        }
    }
    if is(1) || is(2) || is(3) {
        if tick + 1 >= play.until {
            let next = match () {
                _ if peace => Some((ASIDE + 4, TUB_OPENS.lasts)),
                _ if is(1) && gone[RED] < 2 => Some((ASIDE + 1, WRINGS.lasts)),
                _ if is(2) && gone[BLUE] < 2 => Some((ASIDE + 2, LEANS.lasts)),
                _ => None,
            };
            if let Some((step, lasts)) = next {
                play.goes_on_to(step, tick, lasts);
            }
        }
    } else if (is(5) || is(6) || is(8)) && tick + 1 >= play.until {
        play.stage = arena.stage_of(&TWO_DYERS);
    }
}
