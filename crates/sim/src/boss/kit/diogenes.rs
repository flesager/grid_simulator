// SPDX-License-Identifier: GPL-3.0-or-later
//! Diogenes, level 73: he lives in a jar, and looks for a man with a lit lamp. His jar is only there by its
//! light; to roll it he needs both hands, and sets the lamp down. Take it, and go: he stands there in his
//! blanket, and comes after his lamp, grumbling.

use super::{ASIDE, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::WOOD_LIGHT;

const SATCHEL: &str = "satchel";
const BLANKET: &str = "blanket";
const BOWL: &str = "bowl";
const OPEN: &[&str] = &[SATCHEL, BLANKET, BOWL];
const HE: usize = 0;
const JAR: usize = 1;
const HIS: Rect = (0, 0, 70, 69);
const ITS: Rect = (70, 0, 146, 69);

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 22.0,
        'g' => 15.0,
        _ => 8.0,
    }
}

fn his() -> Vec<Piece> {
    vec![
        Piece::new(SATCHEL, 'b', HIS, Role::Limb),
        Piece::new(BLANKET, 'g', HIS, Role::Limb),
        Piece::new(BOWL, 'r', HIS, Role::Core),
        Piece::new("beard and stick", '#', HIS, Role::Armor),
    ]
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks_in(rows, &[('b', HIS), ('g', HIS), ('r', HIS)]),
        pivots: vec![(35.0, 30.0)],
        ..Blueprint::new(shape, his(), strength)
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-diogenes/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file)), ..PLAIN };)*
    };
}
poses! {
    ROBBED_GREEN "shape-robbed-green";
    ROBBED_RED "shape-robbed-red";
    SITS_THERE "shape";
    SITS_GREEN "shape-green";
    SITS_RED "shape-red";
    LIFTS "shape-lifts";
    LIFTS_GREEN "shape-lifts-green";
    LIFTS_RED "shape-lifts-red";
    PUSHES "shape-pushes";
    PUSHES_GREEN "shape-pushes-green";
    PUSHES_RED "shape-pushes-red";
    STRIKES "shape-strikes";
    STRIKES_GREEN "shape-strikes-green";
    STRIKES_RED "shape-strikes-red";
    LEANS_BLUE "shape-leans";
    LEANS_GREEN "shape-leans-green";
    LEANS_RED "shape-leans-red";
}
macro_rules! jars {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                pivots: vec![(31.0, 38.0)],
                ..Blueprint::new(shape!($file), vec![Piece::new("jar", '#', ALL, Role::Armor)], strength)
            },
            ..PLAIN
        };)*
    };
}
jars! {
    ROLLING "shape-jar-rolls";
    ROLLING_ON "shape-jar-rolls-2";
}
/// By number, the first of three, one for each stage; then the drawings of the jar.
const IS_ROBBED: usize = 0;
const IN_HIS_JAR: usize = 3;
const LAMP_UP: usize = 6;
const PUSHING: usize = 9;
const STICK: usize = 12;
const LEANING: usize = 15;

pub(crate) static DIOGENES: Recipe = Recipe {
    name: "DIOGENES",
    epithet: "he is looking for somebody",
    blueprint: || {
        let mut pieces = his();
        pieces.push(Piece::new("jar", '#', ITS, Role::Armor).of_body(JAR));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new((146, 69));
                all.lay(&with_specks_in(rows, &[('b', HIS), ('g', HIS), ('r', HIS)]), (35, 30), (35, 30));
                all.lay(&rows_of(shape!("shape-jar")), (38, 33), (108, 33));
                all.rows()
            },
            pivots: vec![(35.0, 30.0), (108.0, 33.0)],
            ..Blueprint::new(shape!("shape-robbed"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-lifts")),
    poses: &[
        (HE, &ROBBED_GREEN),
        (HE, &ROBBED_RED),
        (HE, &SITS_THERE),
        (HE, &SITS_GREEN),
        (HE, &SITS_RED),
        (HE, &LIFTS),
        (HE, &LIFTS_GREEN),
        (HE, &LIFTS_RED),
        (HE, &PUSHES),
        (HE, &PUSHES_GREEN),
        (HE, &PUSHES_RED),
        (HE, &STRIKES),
        (HE, &STRIKES_GREEN),
        (HE, &STRIKES_RED),
        (HE, &LEANS_BLUE),
        (HE, &LEANS_GREEN),
        (HE, &LEANS_RED),
        (JAR, &ROLLING),
        (JAR, &ROLLING_ON),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SITS, ROLLS, SITS, LOOKS, SITS, ROLLS, SITS, STRIKES_ROUND] },
        Stage { standing: 2, pace: 1.0, steps: &[SITS, ROLLS, SITS, LOOKS, SITS, ROLLS, SITS, CHICKEN] },
        Stage { standing: 0, pace: 1.0, steps: &[SITS, LOOKS, SITS, ROLLS, SITS, CHICKEN, SITS, ROLLS] },
    ],
    aside: &[ROBBED, LEANS_OUT],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf { storm: &[strip(Laid::Hook, (0, -2), (1, -1))], ..NO_SHELTER },
    rule: Some(looks_for_a_man),
    ..PLAIN
};

const SITS: Step = Step { lasts: 250, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const LOOKS: Step = Step { lasts: SHOWS + 12, moves: Move::Rule(1), warns: true, ..SITS };
/// The lamp set down, the push; the jar to the wall and back.
const ROLLS: Step = Step { lasts: 640, moves: Move::Rule(2), warns: true, ..SITS };
const STRIKES_ROUND: Step = Step { lasts: 200, moves: Move::Rule(3), warns: true, ..SITS };
const CHICKEN: Step = Step { lasts: 220, moves: Move::Rule(4), ..SITS };
/// Until his lamp comes back to him by itself.
const ROBBED: Step = Step { lasts: 1080, moves: Move::Rule(5), ..SITS };
const LEANS_OUT: Step = Step { lasts: 330, moves: Move::Rule(6), ..SITS };

const SHOWS: u64 = 171;
const JAR_HALF: f32 = 31.0;
const JAR_SPEED: f32 = 1.2;
const BEAM: f32 = 22.0;
const WALK: f32 = 0.5;
/// Where his jar is behind him, and before him as he pushes it; where he sets his lamp down, beside him.
const BACK_IN: f32 = 37.0;
const PUSHED: f32 = 66.0;
const BESIDE: f32 = 46.0;
/// How long his lamp stands alone, by stage.
const ALONE: [u64; 3] = [600, 600, 330];
const RUNS_AFTER: Shot = Shot { color: 1, speed: 0.5, radius: 9.0, waits: 40, bounces: 2 };

/// `runs[0]`: where he is; `runs[1]`: his jar as it rolls; `swings`: the way his front is. `aimed`: where his
/// lamp stands. `notes[0]`: whether it is his.
fn looks_for_a_man(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_standing(&[SATCHEL, BLANKET]);
    let step = DIOGENES.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, HE);
        play.swings = arena.front_of(HE);
        arena.take_the_pose(HE, IN_HIS_JAR);
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    // By the light of his lamp, too near, his jar is there again.
    let robbed = is(5) && arena.lamp_is_far_from(c, WOOD_LIGHT + 8.0);
    let bare = robbed || is(6);
    play.lays_bare(3, bare, tick);
    let front = |play: &Play| (play.swings.cos(), play.swings.sin());
    if step.is_none() {
        let (ux, uy) = front(play);
        arena.keep_a_lamp((c.0 + 24.0 * ux, c.1 + 24.0 * uy));
        return;
    }

    if is(2) {
        if since == 0 {
            play.swings = to_me;
            let (ux, uy) = front(play);
            // Beside him, on the side of the room.
            let middle = arena.middle_of_the_lair();
            let side = if (middle.0 - c.0) * -uy + (middle.1 - c.1) * ux < 0.0 { -1.0 } else { 1.0 };
            let lamp = (c.0 - side * uy * BESIDE - 10.0 * ux, c.1 + side * ux * BESIDE - 10.0 * uy);
            play.aimed = arena.within_the_walls(lamp, 14.0);
            let before = (c.0 + PUSHED * ux, c.1 + PUSHED * uy);
            let to = arena.on_to_the_wall(c, me);
            arena.call_strike(Zone::Lane { from: before, to, half: JAR_HALF }, SHOWS);
            play.runs[1].at = arena.within_the_walls(before, 38.0);
            play.runs[1].to = arena.within_the_walls(to, 40.0);
        }
        if arena.lamp_in_hand() {
            // Robbed.
            arena.call_off_the_strikes();
            arena.send_away(JAR);
            play.begins(ASIDE, tick, ROBBED.lasts);
            return;
        }
        if since < ALONE[k] {
            arena.set_a_lamp_down(play.aimed);
        } else {
            arena.keep_a_lamp((c.0 + 20.0 * play.swings.cos(), c.1 + 20.0 * play.swings.sin()));
        }
        if tick.is_multiple_of(3) {
            arena.take_the_pose(HE, PUSHING + k);
            arena.puts_a_body(HE, c, play.swings, false);
            let rolls = 1 + (since / 24 % 2) as usize;
            if (SHOWS..420).contains(&since) {
                play.runs[1].at = play.runs[1].on_by(3.0 * JAR_SPEED).0;
            } else if since >= 420 {
                let (ux, uy) = front(play);
                let home = (c.0 + PUSHED * ux, c.1 + PUSHED * uy);
                play.runs[1].to = arena.within_the_walls(home, 38.0);
                play.runs[1].at = play.runs[1].on_by(3.0 * JAR_SPEED).0;
            }
            arena.take_the_pose(JAR, rolls);
            arena.puts_a_body(JAR, play.runs[1].at, play.swings, false);
        }
        return;
    }
    if is(5) {
        if tick.is_multiple_of(3) {
            play.swings += turn(play.swings, to_me).clamp(-0.12, 0.12);
            let far = (me.0 - c.0).hypot(me.1 - c.1);
            if far > 30.0 {
                let by = 3.0 * WALK / far;
                play.runs[0].at = arena.spot_for(HE, (c.0 + by * (me.0 - c.0), c.1 + by * (me.1 - c.1)));
            }
            arena.take_the_pose(HE, if robbed { IS_ROBBED + k } else { IN_HIS_JAR + k });
            arena.puts_a_body(HE, play.runs[0].at, play.swings, false);
            put_the_jar(arena, play, !robbed);
        }
        if tick + 1 >= play.until {
            // It knows him.
            arena.keep_a_lamp(c);
        }
        return;
    }

    // In his jar, or leaning out of it, his lamp in his hand.
    if tick.is_multiple_of(3) {
        let most = if is(1) || is(6) { 0.02 } else { 0.08 };
        play.swings += turn(play.swings, to_me).clamp(-most, most);
        let pose = match () {
            _ if is(1) => LAMP_UP,
            _ if is(3) => STICK,
            _ if is(6) => LEANING,
            _ => IN_HIS_JAR,
        };
        arena.take_the_pose(HE, pose + k);
        let far = (me.0 - c.0).hypot(me.1 - c.1);
        if is(0) && far > 90.0 {
            // A few steps, his house on his back.
            let by = 3.0 * 0.3 / far;
            play.runs[0].at = arena.spot_for(HE, (c.0 + by * (me.0 - c.0), c.1 + by * (me.1 - c.1)));
        }
        arena.puts_a_body(HE, play.runs[0].at, play.swings, false);
        put_the_jar(arena, play, true);
    }
    let (ux, uy) = front(play);
    arena.keep_a_lamp((c.0 + 26.0 * ux - 24.0 * uy, c.1 + 26.0 * uy + 24.0 * ux));
    if is(1) && since == 0 {
        arena.call_strike(
            Zone::Lane { from: c, to: arena.on_to_the_wall(c, arena.player_soon_at(40)), half: BEAM },
            SHOWS,
        );
    }
    if is(1) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE + 1, tick, LEANS_OUT.lasts);
    }
    if is(3) && since == 0 {
        arena.strike_there((c.0 + 10.0 * ux, c.1 + 10.0 * uy), 60.0, 165);
    }
    if is(4) && since == 60 {
        arena.fan_from_a_body(HE, (1, 0.0), RUNS_AFTER, 20);
    }
}

/// Over his back, if it is there.
fn put_the_jar(arena: &mut Arena, play: &Play, is_there: bool) {
    if !is_there {
        if arena.has_a_body(JAR) {
            arena.send_away(JAR);
        }
        return;
    }
    let (at, (sin, cos)) = (play.runs[0].at, play.swings.sin_cos());
    arena.take_the_pose(JAR, 0);
    let behind = (at.0 - BACK_IN * cos, at.1 - BACK_IN * sin);
    arena.puts_a_body(JAR, behind, play.swings, false);
}
