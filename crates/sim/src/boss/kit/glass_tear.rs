// SPDX-License-Identifier: GPL-3.0-or-later
//! The Glass Tear, level 43: molten glass dropped in water. No hammer breaks its head; a nip at the
//! end of its tail, and it is dust. Six of them, by one, two and three.

use super::{Besides, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, CRACK_CLIMBS, Events, HEADS};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

/// The end of each tail, in the order they come, and its color; then the heads.
const ENDS: &[&str] = &["first end", "second end", "third end", "fourth end", "fifth end", "last end"];
const COLORS: [char; HEADS] = ['b', 'g', 'b', 'r', 'g', 'b'];
const TEARS: [&str; HEADS] = ["first head", "second head", "third head", "fourth head", "fifth head", "last head"];
const AWAY: &[&str] =
    &[ENDS[0], ENDS[1], ENDS[2], ENDS[3], ENDS[4], ENDS[5], TEARS[1], TEARS[2], TEARS[3], TEARS[4], TEARS[5]];
/// Those of each stage.
const COME: [std::ops::Range<usize>; 3] = [0..1, 1..3, 3..6];

/// How large the place of each on the drawing is, three side by side; where the points are in it, and
/// the row the end is in.
const PLACE: (usize, usize) = (44, 90);
const HEAD: (usize, usize) = (21, 27);
const END: (usize, usize) = (12, 16);
const ENDS_AT: usize = 50;

pub(crate) static GLASS_TEAR: Recipe = Recipe {
    name: "THE GLASS TEAR",
    epithet: "strike its head as you please",
    blueprint: || {
        let mut pieces = Vec::new();
        for k in 0..HEADS {
            let (x, y) = place(k);
            let column = |y0, y1| (x, y + y0, x + PLACE.0, y + y1);
            pieces.push(Piece::new(ENDS[k], COLORS[k], column(ENDS_AT, PLACE.1), Role::Core).of_body(HEADS + k));
            pieces.push(Piece::new(TEARS[k], '#', column(0, ENDS_AT), Role::Armor).of_body(k));
        }
        let shape = include_str!("../../../../../art/monsters/boss-glass-tear/shape.txt");
        let point = |(x, y): (usize, usize), k: usize| ((place(k).0 + x) as f32, (place(k).1 + y) as f32);
        let heads = (0..HEADS).map(|k| point(HEAD, k));
        let pivots = heads.chain((0..HEADS).map(|k| point((END.0, ENDS_AT + END.1), k))).collect();
        Blueprint { reads: all_of_them, pivots, away: AWAY, ..Blueprint::new(shape, pieces, |_| 18.0) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-glass-tear/shape.txt")),
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[ROAMS, EYES, RUNS, STOPS] },
        Stage { standing: 4, pace: 1.0, steps: &[ROAMS, EYES, RUNS, STOPS] },
        Stage { standing: 0, pace: 1.0, steps: &[ROAMS, EYES, RUNS, STOPS] },
    ],
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, ..NO_SHELTER },
    besides: Some(cracks),
    rule: Some(drags),
    ..PLAIN
};

const fn place(k: usize) -> (usize, usize) {
    (PLACE.0 * (k % 3), PLACE.1 * (k / 3))
}

fn all_of_them(head: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((3 * PLACE.0, 2 * PLACE.1));
    for (k, color) in COLORS.into_iter().enumerate() {
        let (x, y) = place(k);
        all.lay(head, (0, 0), (x, y));
        let (shape, point) = match color {
            'b' => (include_str!("../../../../../art/monsters/boss-glass-tear/shape-tip.txt"), (10, 12)),
            'g' => (include_str!("../../../../../art/monsters/boss-glass-tear/shape-tip-green.txt"), (10, 16)),
            _ => (include_str!("../../../../../art/monsters/boss-glass-tear/shape-tip-red.txt"), (12, 12)),
        };
        all.lay(&rows_of(shape), point, (x + END.0, y + ENDS_AT + END.1));
    }
    all.rows()
}

/// The end of a tail whips the ground where they are, then where they go: no corner is a shelter.
const WHIPS: &[Timed] = &[aims(20, 0), whip(21), aims(170, 150), whip(171)];
const fn aims(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Aim { ahead, apart: 0.0 } }
}
const fn whip(at: u64) -> Timed {
    Timed { at, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 160 } }
}
/// All go round; those of a new stage come.
const COMES_IN: u64 = 170;
const ROAMS: Step = Step { lasts: 330, moves: Move::Rule(0), does: WHIPS, open: ENDS, warns: false, yields: false };
/// One of them glows, and will run through them.
const HALF: f32 = 21.0;
const EYES: Step = Step { lasts: 170, moves: Move::Eye { ahead: 30, half: HALF }, does: &[], warns: true, ..ROAMS };
const RUNS: Step = Step { lasts: 500, moves: Move::Dash { speed: 1.4, half: HALF }, does: &[], ..ROAMS };
/// Its nose at the wall, its tail lying straight behind it.
const STOPS: Step = Step { lasts: 560, ..ROAMS };
const ROAMING: f32 = 0.5;
/// What bursts: how wide the ground is struck, and its splinters.
const BURSTS: f32 = 34.0;
const SPLINTER: Shot = Shot { color: 0, speed: 0.9, radius: 3.5, waits: 30, bounces: 0 };

fn cracks(play: &Play, tick: u64) -> Besides {
    let since = |bursts: u64| (bursts > 0).then(|| (tick + CLIMBS).saturating_sub(bursts));
    Besides::Cracks(std::array::from_fn(|head| since(play.acts[head])))
}

/// How long a crack takes from the end of a tail to its head.
const CLIMBS: u64 = 8 * CRACK_CLIMBS;

/// `acts`: the tick each head bursts at, once its tail lost its end; `notes`: who ran last, from 1.
fn drags(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = GLASS_TEAR.step(*play) else { return };
    let since = tick - play.from;
    if step.moves == ROAMS.moves && step.lasts == ROAMS.lasts {
        // Those of this stage come from the corners the farthest from the player.
        let me = arena.player_soon_at(0);
        let c = arena.middle_of_the_lair();
        for (n, head) in COME[play.stage].clone().enumerate() {
            let new = !arena.is_a_whole_tear(head) && arena.waits_to_come(ENDS[head]);
            if !new {
                continue;
            }
            if since == 0 {
                let way = (c.1 - me.1).atan2(c.0 - me.0) + [0.0, 0.9, -0.9][n];
                play.runs[head].to = (c.0 + 90.0 * way.cos(), c.1 + 70.0 * way.sin());
                arena.strike_there(play.runs[head].to, 26.0, COMES_IN);
            } else if since == COMES_IN {
                let at = play.runs[head].to;
                arena.bring_a_head(play, head, at);
            }
        }
    }
    let whole: Vec<usize> = (0..HEADS).filter(|&h| arena.is_a_whole_tear(h)).collect();
    // Another one each time.
    if step.moves == EYES.moves && since == 0 {
        let after = whole.iter().copied().find(|&h| h as i32 >= play.notes[0]);
        if let Some(next) = after.or(whole.first().copied()) {
            play.body = next;
            play.notes[0] = next as i32 + 1;
        }
        play.warns = 1 << play.body;
    }
    let rests = step.lasts == STOPS.lasts;
    for (h, end) in ENDS.iter().enumerate() {
        if !arena.has_a_body(h) || arena.waits_to_come(end) {
            continue;
        }
        if !whole.contains(&h) {
            // A crack runs up its tail.
            if play.acts[h] == 0 {
                play.acts[h] = tick + CLIMBS;
                let at = arena.point_of(h);
                arena.strike_there(at, BURSTS, CLIMBS);
            } else if tick >= play.acts[h] {
                arena.burst_a_head(h, 8, SPLINTER, events);
            }
            if h == play.body && (step.moves == EYES.moves || step.moves == RUNS.moves) {
                play.until = tick + 1;
                play.runs[h].to = play.runs[h].at;
            }
            continue;
        }
        let runs = h == play.body && (step.moves == EYES.moves || step.moves == RUNS.moves || rests);
        if !runs {
            // Round the room, apart from one another.
            let speed = if arena.is_pushed_by_waves(h) { 1.7 * ROAMING } else { ROAMING };
            arena.lap(play, h, speed, if h % 2 == 0 { 1.0 } else { -1.0 });
        }
    }
    arena.drag_the_tails();
}
