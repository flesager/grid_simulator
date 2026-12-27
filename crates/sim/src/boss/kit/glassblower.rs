// SPDX-License-Identifier: GPL-3.0-or-later
//! The Glassblower, level 50: the master of the workshop, buried with his city, who went on working.
//! He blows bells over himself: blue breaks one while it glows; cold, it lets its own color in. The
//! last is half red, half blue: both voices at its seam.

use super::{ASIDE, Besides, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, BellLook, Dust, Events, HIS_BELL, YOUR_BELL, Zone, takes_cold};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece};
use crate::footprint::Side;

const PIPE: &str = "pipe";
const HOT: &str = "hot heart";
const COLD: &str = "cold heart";
const ALL_OF_IT: &[&str] = &[PIPE, HOT, COLD];
const HEARTS: &[&str] = &[HOT, COLD];

fn strength(letter: char) -> f32 {
    match letter {
        'g' => 34.0,
        _ => 300.0,
    }
}

fn pieces() -> Vec<Piece> {
    vec![
        Piece::new(PIPE, 'g', ALL, Role::Limb),
        Piece::new(HOT, 'r', ALL, Role::Core),
        Piece::new(COLD, 'b', ALL, Role::Core),
        Piece::new("master", '#', ALL, Role::Armor),
    ]
}

/// What he hides is a few cells of his apron.
fn with_all_of_it(shape: &[&str]) -> Vec<String> {
    let (wide, high) = (shape[0].len(), shape.len());
    let mut all = Canvas::new((wide, high));
    all.lay(shape, (0, 0), (0, 0));
    for (letter, aside) in [('r', 14i32), ('b', -10), ('g', 2)] {
        if !shape.iter().any(|row| row.contains(letter)) {
            let x = (wide as i32 / 2 - aside) as usize;
            all.fill((x, 22), (4, 4), b'#');
            all.fill((x + 1, 23), (2, 2), letter as u8);
        }
    }
    all.rows()
}

fn drawn(shape: &'static str, pivot: (f32, f32)) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: with_all_of_it,
        pivots: vec![pivot],
        ..Blueprint::new(shape, pieces(), strength)
    }
}
static UP: Recipe = Recipe {
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-glassblower/shape-up.txt"), (41.0, 30.0)),
    ..PLAIN
};
static HANDS: Recipe = Recipe {
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-glassblower/shape-hands.txt"), (39.0, 30.0)),
    ..PLAIN
};
static SPENT: Recipe = Recipe {
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-glassblower/shape-breath.txt"), (39.0, 28.0)),
    ..PLAIN
};
const DOWN: usize = 0;
const PIPE_UP: usize = 1;
const IN_HIS_HANDS: usize = 2;
const OUT_OF_BREATH: usize = 3;

pub(crate) static GLASSBLOWER: Recipe = Recipe {
    name: "THE GLASSBLOWER",
    epithet: "master of the city under the sand",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-glassblower/shape.txt"), (41.0, 30.0)),
    poses: &[(0, &UP), (0, &HANDS), (0, &SPENT)],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[DIPS, STANDS, WALKS, SWINGS, WALKS] },
        Stage { standing: 0, pace: 1.0, steps: &[DIPS, STANDS, SHUTS, WALKS, SWINGS] },
    ],
    aside: &[STUNNED, LAST, BREATHLESS],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, ..NO_SHELTER },
    besides: Some(the_bells),
    rule: Some(blows),
    ..PLAIN
};

/// Something swells over him: one sees its color.
const DIPS: Step = Step { lasts: 240, moves: Move::Rule(0), does: &[], open: ALL_OF_IT, warns: true, yields: false };
/// How long a bubble takes to who goes round him.
const GETS_THERE: u64 = 180;
const BUBBLE: Shot = Shot { color: 1, speed: 0.65, radius: 7.0, waits: 90, bounces: 0 };
const BUBBLES: &[Timed] = &[
    Timed { at: 200, every: 840, does: Do::Fan { count: 5, spread: 0.3, shot: BUBBLE, ahead: 40 } },
    // One in two at where they will be as it gets there.
    Timed { at: 620, every: 840, does: Do::Fan { count: 5, spread: 0.3, shot: BUBBLE, ahead: GETS_THERE } },
    aims(330, 0),
    bursts(331),
    aims(700, 150),
    bursts(701),
];
const fn aims(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Aim { ahead, apart: 0.0 } }
}
const fn bursts(at: u64) -> Timed {
    Timed { at, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 23.0 }, after: 165 } }
}
/// In his bell.
const STANDS: Step = Step { lasts: 1260, moves: Move::Rule(1), does: BUBBLES, warns: false, ..DIPS };
const WALKS: Step = Step { lasts: 330, moves: Move::Rule(2), does: &[], warns: false, ..DIPS };
const SWINGS: Step = Step { lasts: 330, moves: Move::Rule(3), ..DIPS };
/// A shadow grows over them: a bell of their own.
const FALLS: u64 = 216;
const SHUTS: Step = Step { lasts: FALLS + 60, moves: Move::Rule(4), ..DIPS };
const STUNNED: Step = Step { lasts: 720, moves: Move::Rule(5), warns: false, ..DIPS };
/// The last bell: he blows as long as he can.
const LAST: Step = Step { lasts: 3600, moves: Move::Rule(6), does: LONG, open: HEARTS, warns: false, ..DIPS };
const LONG: &[Timed] = &[
    Timed { at: 300, every: 1200, does: Do::Fan { count: 5, spread: 0.3, shot: BUBBLE, ahead: 40 } },
    Timed { at: 900, every: 1200, does: Do::Fan { count: 5, spread: 0.3, shot: BUBBLE, ahead: GETS_THERE } },
    Timed { at: 520, every: 600, does: Do::Aim { ahead: 0, apart: 0.0 } },
    Timed { at: 521, every: 600, does: Do::Strike { ground: Ground::Prey { radius: 23.0 }, after: 165 } },
];
const BREATHLESS: Step = Step { lasts: 720, moves: Move::Rule(7), open: HEARTS, warns: false, ..DIPS };

/// How long a bell glows, how long one lasts over the ship, how long the sand takes to fill it.
const GLOWS: i32 = 720;
const FILLS: i32 = 720;
const LEFT_THERE: i32 = 1080;
/// The cold that breaks his, and theirs.
const BREAKS: [f32; 2] = [0.7, 0.35];
/// How worn his hearts are before he blows the last one; how far one may be ahead of the other.
const HALFWAY: f32 = 0.5;
const AHEAD: f32 = 0.12;
const WALKING: f32 = 0.55;

/// The bells, in the order he blows them; `notes[0]` is the number of the one over him, from 1.
const CLEAR: i32 = 1;
const RED: i32 = 2;
const BLUE: i32 = 3;
const BOTH: i32 = 4;
const FIRST: [i32; 4] = [CLEAR, RED, CLEAR, BLUE];
const SECOND: [i32; 2] = [RED, BLUE];

fn the_bells(play: &Play, _: u64) -> Besides {
    let crack = |k: usize| (play.acts[k] as f32 / 1e6 / BREAKS[k]).clamp(0.0, 1.0);
    let his = (play.notes[0] > 0).then(|| {
        let glows = if play.notes[0] == BOTH { 0.35 } else { play.notes[1] as f32 / GLOWS as f32 };
        BellLook { at: (0.0, 0.0), radius: HIS_BELL.0, glows, cracks: crack(0), fills: 0.0 }
    });
    let yours = (play.notes[2] > 0).then(|| {
        let is_shut = play.bare[0] > 0;
        let fills = if is_shut { 1.0 - play.notes[2] as f32 / FILLS as f32 } else { 0.0 };
        let glows = if is_shut { 0.8 } else { 0.0 };
        BellLook { at: play.left, radius: YOUR_BELL.0, glows, cracks: crack(1), fills }
    });
    Besides::Bells { his, yours }
}

fn holds_his_bell(arena: &mut Arena, play: &Play) {
    let at = arena.point_of(0);
    match play.notes[0] {
        CLEAR => arena.hold_a_bell(at, HIS_BELL, Dust::Plain, None),
        RED => arena.hold_a_bell(at, HIS_BELL, Dust::Red, None),
        BLUE => arena.hold_a_bell(at, HIS_BELL, Dust::Blue, None),
        BOTH => {
            let front = arena.front_of(0);
            arena.hold_a_bell(at, HIS_BELL, Dust::Plain, Some(front));
        }
        _ => {}
    }
}

/// `notes`: his bell; the ticks it still glows; those left to the bell over the ship; how many he
/// has blown. `left`: where the bell over the ship is; `bare[0]`: whether the ship is shut in it.
fn blows(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = GLASSBLOWER.step(*play) else { return };
    let since = tick - play.from;
    let at = arena.point_of(0);
    let me = arena.player_soon_at(0);
    let toward = (me.1 - at.1).atan2(me.0 - at.0);
    let has_his_pipe = arena.stands(PIPE);
    let standing = if has_his_pipe { DOWN } else { IN_HIS_HANDS };
    runs_the_bell_over_them(arena, play, events);
    // His hearts half worn, he blows the last one.
    if !has_his_pipe && !matches!(step.moves, Move::Rule(6 | 7)) {
        let worn = HEARTS.iter().all(|h| arena.wear_of(h) >= HALFWAY);
        HEARTS.iter().for_each(|h| arena.mend_down_to(h, HALFWAY));
        if worn {
            play.notes[0] = 0;
            play.goes_on_to(ASIDE + 1, tick, LAST.lasts);
            return;
        }
    }
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                arena.take_the_pose(0, standing);
                play.notes[0] = 0;
                play.acts[0] = 0;
            }
            // He looks at them, as long as nothing holds him.
            if tick.is_multiple_of(3) {
                arena.turn_by_hand(0, toward, 2, events);
            }
            if tick + 1 >= play.until {
                let n = play.notes[3] as usize;
                play.notes[3] += 1;
                play.notes[0] = if has_his_pipe { FIRST[n % FIRST.len()] } else { SECOND[n % SECOND.len()] };
                play.notes[1] = GLOWS;
                arena.put_out_of_there(at, HIS_BELL.0 + 5.0);
            }
        }
        Move::Rule(1) => {
            play.notes[1] = (play.notes[1] - 1).max(0);
            holds_his_bell(arena, play);
            let cold = arena.cold_on_a_circle(at, HIS_BELL.0 + 5.0);
            if play.notes[1] > 0 && takes_cold(play, 0, cold) >= BREAKS[0] {
                events.shattered += 1;
                play.notes[0] = 0;
                play.goes_on_to(ASIDE, tick, STUNNED.lasts);
                return;
            }
            if tick + 1 >= play.until {
                play.notes[0] = 0;
            }
        }
        Move::Rule(2) => {
            if since == 0 {
                arena.take_the_pose(0, standing);
            }
            if tick.is_multiple_of(3) {
                let far = (me.0 - at.0).hypot(me.1 - at.1).max(1.0);
                let by = if far > 90.0 { 3.0 * WALKING } else { 0.0 };
                let to = arena.spot_for(0, (at.0 + by * toward.cos(), at.1 + by * toward.sin()));
                arena.walk_to_there(0, to, toward);
            }
        }
        Move::Rule(3) if since == 0 => {
            if has_his_pipe {
                arena.take_the_pose(0, PIPE_UP);
            }
            arena.look_at(0, me);
            let there = (at.0 + 40.0 * toward.cos(), at.1 + 40.0 * toward.sin());
            arena.strike_there(there, 44.0, 165);
        }
        Move::Rule(4) => {
            if since == 0 {
                play.left = me;
                arena.call_strike(Zone::Ring { at: me, inner: YOUR_BELL.1, outer: YOUR_BELL.0 }, FALLS);
            }
            if since == FALLS {
                let shut = arena.has_the_ship_within(play.left, YOUR_BELL.1 - 2.0);
                if !shut {
                    arena.put_out_of_there(play.left, YOUR_BELL.0 + 5.0);
                }
                play.bare[0] = u64::from(shut);
                play.notes[2] = if shut { FILLS } else { LEFT_THERE };
                play.acts[1] = 0;
            }
        }
        Move::Rule(5) => {
            if since == 0 {
                arena.take_the_pose(0, if has_his_pipe { PIPE_UP } else { OUT_OF_BREATH });
            }
            if tick + 1 >= play.until {
                // On his feet again: no bell at once.
                arena.take_the_pose(0, standing);
                play.goes_on_to(2, tick, GLASSBLOWER.stages[play.stage].steps[2].lasts);
            }
        }
        Move::Rule(6) => {
            if since == 0 {
                arena.take_the_pose(0, IN_HIS_HANDS);
                play.notes[0] = 0;
            }
            if since == 170 {
                play.notes[0] = BOTH;
                arena.put_out_of_there(at, HIS_BELL.0 + 5.0);
            }
            holds_his_bell(arena, play);
            // One heart mends the other: they only go together.
            let (hot, cold) = (arena.wear_of(HOT), arena.wear_of(COLD));
            arena.mend_down_to(HOT, (cold + AHEAD).min(0.985));
            arena.mend_down_to(COLD, (hot + AHEAD).min(0.985));
            if hot.min(cold) >= 0.95 {
                HEARTS.iter().for_each(|h| arena.wear_down(h, 1.0, events));
            }
            if tick + 1 >= play.until {
                play.notes[0] = 0;
                play.goes_on_to(ASIDE + 2, tick, BREATHLESS.lasts);
            }
        }
        Move::Rule(7) => {
            if since == 0 {
                arena.take_the_pose(0, OUT_OF_BREATH);
            }
            if tick + 1 >= play.until {
                // Sooner out of it each time.
                play.goes_on_to(ASIDE + 1, tick, LAST.lasts * 6 / 10);
            }
        }
        _ => {}
    }
}

/// The bell over the ship: the sand that fills it, blue that breaks it.
fn runs_the_bell_over_them(arena: &mut Arena, play: &mut Play, events: &mut Events) {
    if play.notes[2] == 0 {
        return;
    }
    play.notes[2] -= 1;
    arena.hold_a_bell(play.left, YOUR_BELL, Dust::Plain, None);
    if play.bare[0] == 0 {
        return;
    }
    let cold = arena.cold_on_a_circle(play.left, YOUR_BELL.1 - 4.0);
    let is_broken = takes_cold(play, 1, cold) >= BREAKS[1];
    if is_broken || play.notes[2] == 0 {
        events.shattered += 1;
        play.notes[2] = 0;
        play.bare[0] = 0;
        if !is_broken {
            arena.choke_the_ship(events);
        }
    }
}
