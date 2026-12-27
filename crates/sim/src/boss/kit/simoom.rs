// SPDX-License-Identifier: GPL-3.0-or-later
//! The Simoom, level 49: the hot wind that carries a wall of sand. Behind glass one is sheltered,
//! behind sand one is not; and red on the whirl turns what it carries to beads: what it holds is
//! bare.

use super::{ASIDE, Bed, Besides, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Dust, Events, GAP, Gust, SandState, WhirlOfSand};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const THINGS: &[&str] = &["bottle", "jar", "kettle"];

pub(crate) static SIMOOM: Recipe = Recipe {
    name: "THE SIMOOM",
    epithet: "a wall of sand, and a hot wind",
    blueprint: || {
        let column = |k: usize| (40 * k, 0, 40 * (k + 1), 30);
        let mut pieces = Vec::new();
        for (k, letter) in ['b', 'g', 'r'].into_iter().enumerate() {
            pieces.push(Piece::new(THINGS[k], letter, column(k), Role::Core).of_body(k));
        }
        pieces.push(Piece::new("jar's ears", '#', column(1), Role::Armor).of_body(1).hanging_on(THINGS[1]));
        pieces.push(Piece::new("kettle's ears", '#', ALL, Role::Armor).of_body(2).hanging_on(THINGS[2]));
        let shape = include_str!("../../../../../art/monsters/boss-simoom/shape-bottle.txt");
        let strength = |letter| if letter == 'b' { 45.0 } else { 43.0 };
        let pivots = (0..3).map(|k| (40.0 * k as f32 + 20.0, 15.0)).collect();
        Blueprint { reads: all_of_them, pivots, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-simoom/shape.txt")),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WANDERS, GATHERS, BLOWS, SPENT] },
        Stage { standing: 2, pace: 1.0, steps: &[WANDERS, GATHERS, BLOWS, GATHERS, BLOWS, SPENT] },
        Stage { standing: 0, pace: 1.0, steps: &[WANDERS, GATHERS, BLOWS, SPENT] },
    ],
    aside: &[HEATED],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    room: RoomOf { sands: &BEDS, ..NO_SHELTER },
    besides: Some(its_whirl),
    rule: Some(whirls),
    ..PLAIN
};

fn all_of_them(bottle: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((120, 30));
    all.lay(bottle, (9, 9), (20, 15));
    all.lay(&rows_of(include_str!("../../../../../art/monsters/boss-simoom/shape-jar.txt")), (12, 10), (60, 15));
    all.lay(&rows_of(include_str!("../../../../../art/monsters/boss-simoom/shape-kettle.txt")), (18, 13), (100, 15));
    all.rows()
}

/// Six heaps across the wind, in two rows.
const BEDS: [Bed; 6] =
    [bed(-11.0, -13.0), bed(-11.0, 0.0), bed(-11.0, 13.0), bed(11.0, -13.0), bed(11.0, 0.0), bed(11.0, 13.0)];
const fn bed(x: f32, y: f32) -> Bed {
    let area = Pool { at: (x, y), half: (1.0, 3.5), is_round: false, ..POOL };
    Bed { area, dust: Dust::Plain, state: SandState::Heap }
}

/// To them, and it draws them in; it throws what it finds.
const WANDERS: Step = Step { lasts: 900, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
/// The light goes brown, the heaps smoke: one sees where its folds meet.
const GATHERS: Step = Step { lasts: 400, moves: Move::Rule(1), ..WANDERS };
const BLOWS: Step = Step { lasts: 330, moves: Move::Rule(2), ..WANDERS };
/// Thin, and slow.
const SPENT: Step = Step { lasts: 720, moves: Move::Rule(3), open: THINGS, ..WANDERS };
const HEATED: Step = Step { lasts: 900, moves: Move::Rule(4), ..SPENT };

const THROWN: Shot = Shot { color: 1, speed: 1.0, radius: 6.5, waits: 60, bounces: 1 };
/// How fast it goes, dense and thin; how fast its wall does, in cells a tick.
const GOES: [f32; 2] = [0.5, 0.2];
const WIND: f32 = 1.6;
/// How far from its middle what it holds rides, and how fast it goes round, in radians.
const RIDES: f32 = 30.0;
const ROUND: f32 = 0.021;
/// How strong it draws them in, and from how far.
const PULLS: (f32, f32) = (0.33, 74.0);
/// The heat that turns what it carries to beads.
const MELTS: f32 = 1.5;

fn its_whirl(play: &Play, tick: u64) -> Besides {
    let step = SIMOOM.step(*play);
    let thin = step.is_some_and(|s| !s.open.is_empty());
    let whirl = WhirlOfSand { at: play.aimed, thin, heat: (play.notes[2] as f32 / 1000.0 / MELTS).clamp(0.0, 1.0) };
    let gust = step.and_then(|step| {
        let gathers = tick.saturating_sub(play.from) as f32 / step.lasts as f32;
        let (way, gap) = (play.notes[0] as f32, (play.notes[1] as f32, GAP));
        match step.moves {
            Move::Rule(1) => Some(Gust { way, front: None, gap, gathers }),
            Move::Rule(2) => Some(Gust { way, front: Some(play.notes[3] as f32), gap, gathers: 1.0 }),
            _ => None,
        }
    });
    Besides::Whirl { whirl, gust }
}

/// `aimed`: where its middle is. `notes`: the way its wall goes, 1 or -1; the middle of the gap;
/// the heat it took, in thousandths; how far across its wall is.
fn whirls(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = SIMOOM.step(*play) else {
        if play.notes[0] == 0 {
            play.notes[0] = 1;
            play.aimed = arena.middle_of_the_lair();
        }
        arena.carry_things_round(play.aimed, THINGS.len(), RIDES, tick as f32 * ROUND);
        return;
    };
    let since = tick - play.from;
    let (c, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
    let me = arena.player_soon_at(0);
    let thin = !step.open.is_empty();
    // Where it goes, and how fast.
    let hurries = if play.stage == 2 { 1.35 } else { 1.0 };
    let (to, speed) = match step.moves {
        // To the side its wind comes from.
        Move::Rule(1 | 2) => ((c.0 - play.notes[0] as f32 * (wide / 2.0 - 56.0), c.1), 1.2),
        _ => (me, GOES[usize::from(thin)] * hurries),
    };
    let to = arena.within_the_walls(to, 50.0);
    let far = (to.0 - play.aimed.0).hypot(to.1 - play.aimed.1);
    if far > 1.0 {
        let by = speed.min(far) / far;
        play.aimed = (play.aimed.0 + by * (to.0 - play.aimed.0), play.aimed.1 + by * (to.1 - play.aimed.1));
    }
    let rides = if thin { RIDES + 6.0 } else { RIDES };
    arena.carry_things_round(play.aimed, THINGS.len(), rides, tick as f32 * ROUND * if thin { 0.5 } else { 1.0 });
    if !thin {
        (0..THINGS.len()).for_each(|b| arena.run_over(b, events));
        arena.draws_in(play.aimed, PULLS.0, PULLS.1);
        // Red turns its sand to beads.
        let took = play.notes[2] as f32 / 1000.0 * 0.996 + arena.heat_on_a_circle(play.aimed, 52.0);
        play.notes[2] = (1000.0 * took) as i32;
        if took >= MELTS && matches!(step.moves, Move::Rule(0)) {
            events.melted_sand += 1;
            play.notes[2] = 0;
            play.goes_on_to(ASIDE, tick, HEATED.lasts);
            return;
        }
    }
    match step.moves {
        Move::Rule(0) if since.is_multiple_of(300) && since > 0 => arena.throw_from_a_point(play.aimed, 40.0, THROWN),
        Move::Rule(1) if since == 0 => {
            // From the other side each time; its gap is never where they are.
            play.notes[0] = -play.notes[0];
            let up = c.1 - 0.3 * high;
            let down = c.1 + 0.3 * high;
            let farther = if (me.1 - up).abs() > (me.1 - down).abs() { up } else { down };
            play.notes[1] = farther as i32;
        }
        Move::Rule(2) => {
            let from = c.0 - play.notes[0] as f32 * wide / 2.0;
            let front = from + play.notes[0] as f32 * WIND * since as f32;
            play.notes[3] = front as i32;
            arena.blow_across(play.notes[0] as f32, front, WIND, play.notes[1] as f32, events);
            if WIND * since as f32 > wide + 30.0 {
                play.until = tick + 1;
            }
        }
        // Its great gust comes next, however often one heats it.
        Move::Rule(4) if tick + 1 >= play.until => {
            play.stage = arena.stage_of(&SIMOOM);
            play.goes_on_to(1, tick, GATHERS.lasts);
        }
        // It lets fall what it carried: heaps again, fewer in the end.
        Move::Rule(3) if since == 60 => {
            let few = play.stage == 2;
            let side = if arena.somewhere().is_multiple_of(2) { -1.0 } else { 1.0 };
            arena.turn_the_sand(SandState::Heap, |p| !few || (p.0 - c.0) * side > 0.0);
        }
        _ => {}
    }
}
