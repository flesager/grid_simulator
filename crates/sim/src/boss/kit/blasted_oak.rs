// SPDX-License-Identifier: GPL-3.0-or-later
//! The Blasted Oak, level 51: a tree that lightning split long ago, shut in its bark. A gutter goes
//! from a rod up to its roots, on each side: rained on, it leads the lightning there, and the bark
//! flies open.

use super::{
    ASIDE, Besides, Do, Ground, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Strip, Timed,
    strip,
};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;

const BURLS: &[&str] = &["left burl", "right burl"];
const HEART: &str = "heartwood";
const ALL_OF_IT: &[&str] = &[BURLS[0], BURLS[1], HEART];

const fn pieces() -> [Piece; 4] {
    [
        Piece::new(BURLS[0], 'b', (0, 0, 57, 92), Role::Limb),
        Piece::new(BURLS[1], 'b', ALL, Role::Limb),
        Piece::new(HEART, 'r', ALL, Role::Core),
        Piece::new("bark", '#', ALL, Role::Armor),
    ]
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        pivots: vec![(57.0, 50.0)],
        ..Blueprint::new(shape, pieces().into(), |letter| if letter == 'b' { 32.0 } else { 12.0 })
    }
}

pub(crate) static BLASTED_OAK: Recipe = Recipe {
    name: "THE BLASTED OAK",
    epithet: "it draws the stroke",
    // Open at first: its parts are as strong as they are large there.
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-blasted-oak/shape-open.txt")),
    second: Some(&SHUT),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[BRANCH, WHIPS, SHAKES, OPENS] },
        Stage { standing: 2, pace: 1.0, steps: &[BRANCHES, WHIPS, SHAKES, OPENS] },
        Stage { standing: 0, pace: 1.0, steps: &[BRANCHES, WHIPS, SHAKES, OPENS] },
    ],
    aside: &[STRUCK],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    room: RoomOf { storm: ROOM, ..NO_SHELTER },
    besides: Some(|play, tick| Besides::Roots(roots(play, tick))),
    rule: Some(rooted),
    ..PLAIN
};

static SHUT: Recipe =
    Recipe { blueprint: || drawn(include_str!("../../../../../art/monsters/boss-blasted-oak/shape.txt")), ..PLAIN };

/// On each side a rod, a wire, then a gutter, dry, up to a root.
const ROOM: &[Strip] = &[
    strip(Laid::Rod, (-21, 0), (-19, 2)),
    strip(Laid::Wire, (-19, 0), (-17, 1)),
    strip(Laid::Dry, (-17, 0), (-9, 2)),
    strip(Laid::Rod, (19, 0), (21, 2)),
    strip(Laid::Wire, (17, 0), (19, 1)),
    strip(Laid::Dry, (9, 0), (17, 2)),
];
/// The end of its root on the right, from the middle of the room, in cells; how far from there the
/// ground boils dry as it is struck.
const ROOT: (f32, f32) = (57.0, 6.0);
const BOILS: f32 = 26.0;

const BRANCH: Step = Step {
    lasts: 480,
    moves: Move::Still,
    does: &[
        Timed::first(Do::Aim { ahead: 150, apart: 0.0 }),
        Timed { at: 1, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 30.0 }, after: 171 } },
    ],
    open: &[],
    warns: false,
    yields: false,
};
/// Two of them, one after the other.
const BRANCHES: Step = Step {
    does: &[
        Timed::first(Do::Aim { ahead: 150, apart: 0.0 }),
        Timed { at: 1, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 30.0 }, after: 171 } },
        Timed { at: 144, every: 0, does: Do::Aim { ahead: 150, apart: 0.0 } },
        Timed { at: 145, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 30.0 }, after: 171 } },
    ],
    ..BRANCH
};
/// A root lifts the ground all along, from it to the wall, where one will be.
const WHIPS: Step = Step { lasts: 500, moves: Move::Rule(0), does: &[], ..BRANCH };
const ACORN: Shot = Shot { color: 1, speed: 0.7, radius: 4.0, waits: 60, bounces: 0 };
const SHAKES: Step = Step {
    lasts: 170,
    does: &[Timed { at: 110, every: 0, does: Do::Ring { count: 9, shot: ACORN, ahead: 0 } }],
    warns: true,
    ..BRANCH
};
/// Its bark gapes by itself for a while.
const OPENS: Step = Step { lasts: 700, does: &[], open: ALL_OF_IT, ..BRANCH };
/// Struck: it is open for longer.
const STRUCK: Step = Step { lasts: 900, ..OPENS };

/// What a bolt takes off each part it gets to, as a share of its strength.
const BOLT: f32 = 0.3;
const HALF_A_WHIP: f32 = 20.0;
const WHIP_WARNS: u64 = 162;

/// In the last stage its roots drink one gutter dry, then the other: which one (-1 on the left), and
/// for how much of that time.
const DRINKS_FOR: u64 = 1800;
fn roots(play: &Play, tick: u64) -> Option<(f32, f32)> {
    let since = tick.checked_sub(play.notes[0] as u64).filter(|_| play.notes[0] > 0)?;
    let side = if (since / DRINKS_FOR).is_multiple_of(2) { -1.0 } else { 1.0 };
    Some((side, (since % DRINKS_FOR) as f32 / DRINKS_FOR as f32))
}

/// `notes`: the tick its roots came out at.
fn rooted(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = BLASTED_OAK.step(*play).filter(|_| play.from <= tick);
    let is_open = step.is_some_and(|s| !s.open.is_empty());
    arena.take_the_pose(0, usize::from(!is_open));
    let Some(step) = step else { return };
    let c = arena.middle_of_the_lair();
    let end = |side: f32| (c.0 + side * ROOT.0, c.1 + ROOT.1);
    if play.stage + 1 == BLASTED_OAK.stages.len() {
        if play.notes[0] == 0 {
            play.notes[0] = tick as i32;
        }
        if let Some((side, _)) = roots(play, tick) {
            arena.wet_the_ground(false, |p| (p.0 - c.0) * side > 0.0);
        }
    }
    if let Some(side) = [-1.0, 1.0].into_iter().find(|&side| arena.lightning_near(end(side), 9.0)) {
        let (x, y) = end(side);
        arena.wet_the_ground(false, |p| (p.0 - x).hypot(p.1 - y) < BOILS);
        let burls = BURLS.iter().filter(|b| arena.stands(b)).count();
        if burls > 0 {
            BURLS.iter().for_each(|b| arena.wear_down(b, BOLT, events));
        } else {
            arena.wear_down(HEART, BOLT, events);
        }
        play.goes_on_to(ASIDE, tick, STRUCK.lasts);
        return;
    }
    if step.moves == Move::Rule(0) && tick == play.from {
        let (at, me) = (arena.point_of(0), arena.player_soon_at(110));
        let to = arena.on_to_the_wall(at, me);
        arena.call_strike(Zone::Lane { from: at, to, half: HALF_A_WHIP }, WHIP_WARNS);
    }
}
