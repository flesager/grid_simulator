// SPDX-License-Identifier: GPL-3.0-or-later
//! The Storm Cloud, level 60: it swallows all that one fires. Only its own lightning hurts it, sung by
//! a horn that it is over: one has it come there, its line whole, and calls. In the end it fills the
//! room, but for a clear eye, and its heart is in it.

use super::{Besides, Does, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Strip, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::YELLOW;
use std::f32::consts::{FRAC_PI_2, TAU};

const LIGHTS: [&str; 3] = ["first light", "second light", "last light"];
const HEART: &str = "heart";

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-storm-cloud/", $file, ".txt"))
    };
}

/// Where a light that is gone has a few cells left, in the folds.
const HINTS: [(usize, usize); 3] = [(86, 28), (90, 28), (94, 28)];
const fn hint(k: usize) -> Rect {
    (HINTS[k].0, HINTS[k].1, HINTS[k].0 + 2, HINTS[k].1 + 2)
}

/// Its lights, by where each is on a drawing.
fn lit(lights: [Rect; 3]) -> Vec<Piece> {
    let mut all: Vec<Piece> = (0..3).map(|k| Piece::new(LIGHTS[k], 'y', lights[k], Role::Limb)).collect();
    all.push(Piece::new("cloud", '#', ALL, Role::Armor));
    all
}

macro_rules! poses {
    ($($name:ident $file:literal $gone:literal $lights:expr;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || Blueprint {
            in_order: true,
            reads: |shape| {
                let mut all = Canvas::new((shape[0].len(), shape.len()));
                all.lay(shape, (0, 0), (0, 0));
                HINTS.iter().take($gone).for_each(|&at| all.fill(at, (2, 2), b'y'));
                all.rows()
            },
            pivots: vec![(95.0, 54.0)],
            ..Blueprint::new(shape!($file), lit($lights), |_| 1.0)
        }, ..PLAIN };)*
    };
}
const THREE: [Rect; 3] = [(30, 40, 80, 100), (80, 10, 115, 62), (108, 40, 172, 104)];
const TWO: [Rect; 3] = [hint(0), (40, 36, 93, 100), (93, 20, 160, 100)];
poses! {
    HALF "shape-half" 0 THREE;
    WITH_TWO "shape-two" 1 TWO;
    TWO_HALF "shape-two-half" 1 TWO;
    WITH_ONE "shape-one" 2 [hint(0), hint(1), ALL];
}

pub(crate) static STORM_CLOUD: Recipe = Recipe {
    name: "THE STORM CLOUD",
    epithet: "it took the thunder for the Silence",
    blueprint: || {
        let mut pieces = vec![Piece::new(HEART, 'g', (0, 106, 172, 130), Role::Core).of_body(1)];
        pieces.extend(lit(THREE));
        Blueprint {
            in_order: true,
            reads: |cloud| {
                let mut all = Canvas::new((172, 130));
                all.lay(cloud, (0, 0), (0, 0));
                all.lay(&rows_of(shape!("shape-heart")), (11, 11), (86, 118));
                all.rows()
            },
            away: &[HEART],
            pivots: vec![(95.0, 54.0), (86.0, 118.0)],
            ..Blueprint::new(shape!("shape"), pieces, |letter| if letter == 'g' { 210.0 } else { 1.0 })
        }
    },
    medal: Some(shape!("shape")),
    poses: &[(0, &HALF), (0, &WITH_TWO), (0, &TWO_HALF), (0, &WITH_ONE)],
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[STRIKES, HAILS, STRIKES] },
        Stage { standing: 3, pace: 1.0, steps: &[STRIKES, BLOWS, HAILS] },
        Stage { standing: 0, pace: 1.0, steps: &[SHEDS] },
    ],
    drawn: Some(Side::Bottom),
    stays_aloft: true,
    room: RoomOf { larger: true, storm: LINES, ..NO_SHELTER },
    besides: Some(|play, tick| Besides::Eye(eye(play, tick))),
    rule: Some(broods),
    ..PLAIN
};

/// A rod in the middle; up and down from it a wire, then to each side a gutter, and a horn. Two of the
/// gutters are wet at first.
const LINES: &[Strip] = &[
    strip(Laid::Rod, (-1, -1), (1, 1)),
    strip(Laid::Wire, (0, -11), (1, -1)),
    strip(Laid::Wire, (1, -11), (5, -10)),
    strip(Laid::Wet, (5, -12), (13, -10)),
    strip(Laid::Wire, (13, -11), (17, -10)),
    strip(Laid::Horn(YELLOW), (17, -12), (19, -10)),
    strip(Laid::Wire, (-5, -11), (0, -10)),
    strip(Laid::Dry, (-13, -12), (-5, -10)),
    strip(Laid::Wire, (-17, -11), (-13, -10)),
    strip(Laid::Horn(YELLOW), (-19, -12), (-17, -10)),
    strip(Laid::Wire, (0, 1), (1, 11)),
    strip(Laid::Wire, (1, 10), (5, 11)),
    strip(Laid::Dry, (5, 10), (13, 12)),
    strip(Laid::Wire, (13, 10), (17, 11)),
    strip(Laid::Horn(YELLOW), (17, 10), (19, 12)),
    strip(Laid::Wire, (-5, 10), (0, 11)),
    strip(Laid::Wet, (-13, 10), (-5, 12)),
    strip(Laid::Wire, (-17, 10), (-13, 11)),
    strip(Laid::Horn(YELLOW), (-19, 10), (-17, 12)),
];
/// The middle of each horn, from that of the room, in cells: in the order it goes round them.
const HORNS: [(f32, f32); 4] = [(108.0, -66.0), (108.0, 66.0), (-108.0, 66.0), (-108.0, -66.0)];
/// How near the middle of the cloud a horn has to be to be heard, across and down, in cells.
const OVER: (f32, f32) = (66.0, 42.0);

const STRIKES: Step = Step { lasts: 510, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
const HAILS: Step = Step { lasts: 780, moves: Move::Rule(1), ..STRIKES };
const BLOWS: Step = Step { lasts: 720, moves: Move::Rule(2), ..STRIKES };
/// The wall of its eye sheds sparks inward.
const SHEDS: Step = Step { lasts: 470, moves: Move::Rule(3), open: &[HEART], ..STRIKES };
const SPARK: Shot = Shot { color: 0, speed: 0.6, radius: 4.0, waits: 60, bounces: 0 };

/// How fast it drifts to the player, goes round the horns, and to where the ground steams, in cells
/// per tick; how long it stays over each, and over steam.
const DRIFTS: f32 = 0.42;
const ROUND: f32 = 0.5;
const THIRSTY: f32 = 0.9;
const LINGERS: u64 = 540;
const DRINKS: u64 = 900;
const SHUNS: u64 = 500;
/// What it is about, up there (`Play::each`).
const DRINKING: u8 = 1;
const RESTING: u8 = 2;
const SHAKEN: u8 = 3;
/// What a song takes off the light it reaches.
const SONG: f32 = 0.34;
/// How far one sees in its eye, in cells; how long it takes to close in; how fast it wanders, and for
/// how long; for how long one may stay out of it.
const CLEAR: f32 = 46.0;
const CLOSES: u64 = 360;
const WANDERS: f32 = 0.32;
const TIRES: u64 = 7200;
const DARK: i32 = 540;

/// Where its eye is, how far one sees in it, and for how much of the time one may one has been out of
/// it, from 0 to 1.
fn eye(play: &Play, tick: u64) -> Option<((f32, f32), f32, f32)> {
    let opened = play.each[1];
    if opened.what == 0 {
        return None;
    }
    let left = 1.0 - (tick.saturating_sub(opened.from) as f32 / CLOSES as f32).min(1.0);
    Some((play.runs[1].at, CLEAR + 260.0 * left * left, play.notes[2] as f32 / DARK as f32))
}

/// `notes`: the horn it goes to; for how long one has been in the dark. `each`: how long it stays where
/// it is, and since when its eye is open.
fn broods(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let c = arena.middle_of_the_lair();
    if play.each[1].what == 0 {
        // Never on the ground.
        arena.goes_aloft(0);
        let first = LIGHTS.iter().filter(|l| arena.stands(l)).count();
        let half = LIGHTS.iter().any(|l| arena.stands(l) && arena.wear_of(l) > 0.1);
        arena.take_the_pose(
            0,
            match (first, half) {
                (3, false) => 0,
                (3, true) => 1,
                (2, false) => 2,
                (2, true) => 3,
                _ => 4,
            },
        );
    }
    let Some(step) = STORM_CLOUD.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let me = arena.player_soon_at(0);
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    if play.each[1].what > 0 {
        in_the_eye(arena, play, tick, (step.moves == Move::Rule(3)).then_some(since), events);
        return;
    }
    let at = arena.point_of(0);
    let horn = |k: usize| (c.0 + HORNS[k].0, c.1 + HORNS[k].1);
    for (k, side) in HORNS.iter().enumerate() {
        let q = horn(k);
        let hears = ((q.0 - at.0) / OVER.0).hypot((q.1 - at.1) / OVER.1) < 1.0;
        if !arena.lightning_near(q, 12.0) || !hears {
            continue;
        }
        let Some(light) = LIGHTS.iter().find(|l| arena.stands(l)) else { return };
        arena.wear_down(light, SONG, events);
        // Shaken, it goes over to the other side; and that line boils dry.
        play.each[0] = Does { what: SHAKEN, from: tick, until: tick + SHUNS };
        play.notes[0] = (k as i32 + 2) % 4;
        arena.wet_the_ground(false, |p| (p.0 - c.0) * side.0 > 0.0 && (p.1 - c.1) * side.1 > 0.0);
        break;
    }
    // Its last light alone is no cloud any more: nor is what one comes back to, once it was so.
    if LIGHTS.iter().filter(|l| arena.stands(l)).count() <= 1 {
        arena.tear_off(LIGHTS[2], events);
        if arena.has_a_body(0) {
            arena.send_away(0);
        }
        arena.call_off_the_strikes();
        arena.calm_the_lair();
        play.each[1] = Does { what: 1, from: tick, until: tick + TIRES };
        play.runs[1].at = arena.within_the_walls(me, 60.0);
        play.until = tick + 1;
        return;
    }
    let steam = arena.steam_of_the_lair(180);
    let (to, speed) = if play.each[0].what == SHAKEN && tick < play.each[0].until {
        (horn(play.notes[0] as usize % 4), THIRSTY)
    } else if play.stage == 0 {
        (me, DRIFTS)
    } else if let Some(steam) = steam {
        play.each[0] = Does { what: DRINKING, from: tick, until: tick + DRINKS };
        play.aimed = steam;
        (steam, THIRSTY)
    } else if play.each[0].what == DRINKING && tick < play.each[0].until {
        (play.aimed, THIRSTY)
    } else {
        // From horn to horn: it likes metal.
        let k = play.notes[0] as usize % 4;
        if far(at, horn(k)) < 12.0 && play.each[0].what != RESTING {
            play.each[0] = Does { what: RESTING, from: tick, until: tick + LINGERS };
        } else if play.each[0].what == RESTING && tick >= play.each[0].until {
            play.each[0].what = 0;
            play.notes[0] = (k as i32 + 1) % 4;
        }
        (horn(k), ROUND)
    };
    arena.drift_aloft(0, to, speed);
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                play.prey = arena.player_soon_at(150);
                arena.strike_there(play.prey, 38.0, 180);
            }
            if since == 180 {
                // It dries what is there.
                let q = play.prey;
                arena.wet_the_ground(false, |p| far(p, q) < 38.0);
            }
        }
        Move::Rule(1) if since < 162 && since.is_multiple_of(18) => {
            let k = since / 18;
            if k == 0 {
                play.prey = arena.player_soon_at(60);
            }
            let turn = 2.4 * k as f32 + (play.from % 7) as f32;
            let out = 9.0 * k as f32;
            let q = arena.within_the_walls((play.prey.0 + out * turn.cos(), play.prey.1 + out * turn.sin()), 6.0);
            arena.strike_there(q, 14.0, 171);
        }
        Move::Rule(2) if since == 0 => {
            // Over the half of the room one is in, away from it.
            let (wide, high) = arena.size_of_the_lair();
            let side = if me.0 > c.0 { 1.0 } else { -1.0 };
            let x = c.0 + side * wide / 4.0;
            let down = if me.1 > at.1 { 1.0 } else { -1.0 };
            let (from, to) = ((x, c.1 - down * high / 2.0), (x, c.1 + down * high / 2.0));
            arena.blow_later(Zone::Lane { from, to, half: wide / 4.0 }, 0.5, (162, 400));
        }
        _ => {}
    }
}

fn in_the_eye(arena: &mut Arena, play: &mut Play, tick: u64, sheds: Option<u64>, events: &mut Events) {
    let opened = play.each[1];
    let gone = tick - opened.from;
    let me = arena.player_soon_at(0);
    let at = play.runs[1].at;
    if tick < opened.until && gone > CLOSES {
        // Here and there over its room.
        let c = arena.middle_of_the_lair();
        let (wide, high) = arena.size_of_the_lair();
        let turn = gone as f32 * TAU / 4300.0;
        let to = (c.0 + (wide / 2.0 - 70.0) * (2.0 * turn).sin(), c.1 + (high / 2.0 - 62.0) * (3.0 * turn).cos());
        let far = (to.0 - at.0).hypot(to.1 - at.1).max(0.01);
        let by = WANDERS.min(far);
        play.runs[1].at = (at.0 + by * (to.0 - at.0) / far, at.1 + by * (to.1 - at.1) / far);
    }
    if gone.is_multiple_of(4) && arena.is_a_body_left(1) {
        arena.puts_a_body(1, play.runs[1].at, FRAC_PI_2, false);
    }
    let Some((at, clear, _)) = eye(play, tick) else { return };
    let is_out = (me.0 - at.0).hypot(me.1 - at.1) > clear + 4.0;
    play.notes[2] = if is_out { play.notes[2] + 1 } else { (play.notes[2] - 3).max(0) };
    if play.notes[2] >= DARK {
        play.notes[2] = 0;
        let away = (at.0 - me.0).hypot(at.1 - me.1).max(1.0);
        arena.strike_the_player_down(((at.0 - me.0) / away, (at.1 - me.1) / away), events);
    }
    if sheds.is_some_and(|since| since == 100) && gone > CLOSES {
        let turn = (tick % 97) as f32 * 0.07;
        for k in 0..5 {
            let angle = turn + TAU * k as f32 / 5.0;
            let from = (at.0 + 66.0 * angle.cos(), at.1 + 66.0 * angle.sin());
            // Not straight at its heart: a little beside.
            let to = (at.0 - 14.0 * angle.sin(), at.1 + 14.0 * angle.cos());
            arena.throw_there(from, to, SPARK);
        }
    }
}
