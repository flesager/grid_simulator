// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the Borrowed Garden besides themselves: who sits up in a tree, what they
//! carry, hang up, let go or have run about. All of it pale and dull but what has a color of the game to tell.

use crate::colors::shot_color;
use crate::decor::sprite::Sprite;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::{Arena, Eyes, GardenSight};
use sim::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

macro_rules! sprites {
    ($($name:ident $file:literal;)*) => {
        $(static $name: LazyLock<Sprite> = LazyLock::new(|| {
            Sprite::read(include_str!(concat!("../../../../../art/", $file, ".txt")))
        });)*
    };
}
sprites! {
    IN_TREE "monsters/boss-chameleon/shape-tree";
    IN_TREE_NO_CREST "monsters/boss-chameleon/shape-tree-green";
    LOOKS "monsters/boss-chameleon/shape-tree-looks";
    LOOKS_NO_CREST "monsters/boss-chameleon/shape-tree-looks-green";
    NEXT "monsters/boss-chameleon/shape-tree-next";
    NEXT_NO_CREST "monsters/boss-chameleon/shape-tree-next-green";
    TONGUE "monsters/boss-chameleon/shape-tongue-piece";
    TONGUE_TIP "monsters/boss-chameleon/shape-tongue-tip";
    BOARD "monsters/boss-hive/shape-board";
    BEE_RUNS "monsters/boss-hive/shape-bee-runs";
    BEE_RUNS_ON "monsters/boss-hive/shape-bee-runs-2";
    BEE_ROUNDS "monsters/boss-hive/shape-bee-rounds";
    SWARM "monsters/boss-hive/shape-swarm";
    SWARM_ON "monsters/boss-hive/shape-swarm-2";
    BOWER "monsters/boss-bowerbird/shape-bower";
    FEATHER "monsters/boss-bowerbird/shape-feather";
    BERRY "monsters/boss-bowerbird/shape-berry";
    CAP "monsters/boss-bowerbird/shape-cap";
    CORNFLOWER "monsters/boss-bowerbird/shape-cornflower";
    TAIL_OUT "monsters/boss-teakettle/shape-tail-out";
    LEAF_BLUE "monsters/boss-teakettle/shape-leaf-blue";
    LEAF_GREEN "monsters/boss-teakettle/shape-leaf-green";
    LEAF_RED "monsters/boss-teakettle/shape-leaf-red";
    COAT "monsters/boss-wolf-in-sheeps-clothing/shape-coat";
    RAT "monsters/boss-pied-piper/shape-rat-blue";
    RAT_ON "monsters/boss-pied-piper/shape-rat-blue-2";
    RAT_SITS "monsters/boss-pied-piper/shape-rat-blue-sits";
    BEAD_BLUE "monsters/boss-magpie/shape-bead-blue";
    BEAD_RED "monsters/boss-magpie/shape-bead-red";
    NEST "monsters/boss-magpie/shape-nest";
    ROOT_LEFT "monsters/boss-strangler-fig/shape-root-left-slack";
    ROOT_MIDDLE "monsters/boss-strangler-fig/shape-root-middle-slack";
    ROOT_RIGHT "monsters/boss-strangler-fig/shape-root-right-slack";
    ROOT_TIP "monsters/boss-strangler-fig/shape-root-tip";
    ROOT_PIECE "monsters/boss-strangler-fig/shape-root-piece";
    PUDDLE "monsters/boss-two-dyers/shape-puddle";
    CLOTH_END "monsters/boss-two-dyers/shape-cloth-end";
    CLOTH_PIECE "monsters/boss-two-dyers/shape-cloth-piece";
    NEEDLES "garden/leaf-needles-small";
}

const EDGE: [u8; 4] = [228, 228, 234, 255];
const DARK: [u8; 4] = [40, 40, 50, 255];
const TWIG: [u8; 4] = [150, 134, 116, 255];
const GROUND: [u8; 4] = [30, 27, 30, 255];

/// Two colors: one for the edges, one for what is between; what has a color of the game keeps it.
fn two(edge: [u8; 4], fill: [u8; 4]) -> impl Fn(char) -> Option<[u8; 4]> {
    move |letter| match letter {
        '#' => Some(edge),
        'o' => Some(fill),
        'b' => Some(shot_color(SHOT_LEVELS[0])),
        'g' => Some(shot_color(SHOT_LEVELS[1])),
        'r' => Some(shot_color(SHOT_LEVELS[2])),
        // The leaves of the garden.
        '*' => Some(shot_color(SHOT_LEVELS[0])),
        '+' => Some(shaded(SHOT_LEVELS[0], 0.68)),
        _ => None,
    }
}

/// A coat: a color of the game, a third as strong or so.
fn shaded(color: f32, share: f32) -> [u8; 4] {
    let [r, g, b, _] = shot_color(color);
    [r, g, b].map(|v| (v as f32 * share) as u8).into_iter().chain([255]).collect::<Vec<_>>().try_into().expect("four")
}

fn on(at: Point, front: f32, (x, y): Point) -> Point {
    let (sin, cos) = (front - FRAC_PI_2).sin_cos();
    (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
}

/// On the ground of its room, over the leaves.
pub(super) fn under(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.garden_sight() {
        Some(GardenSight::Bower { at, front, leaves }) => bower(at, front, leaves, &mut parts),
        Some(GardenSight::Dance { mouth, front, .. }) => {
            BOARD.lay(on(mouth, front, (0.0, 3.0)), front, two(TWIG, GROUND), &mut parts);
        }
        Some(GardenSight::Coat { at }) => {
            COAT.lay(at, 0.004 * (arena.tick() % 1570) as f32, two(EDGE, DARK), &mut parts);
        }
        Some(GardenSight::Knots { knots, is_slack: true, .. }) => {
            for ((at, _), root) in knots.into_iter().zip([&ROOT_LEFT, &ROOT_MIDDLE, &ROOT_RIGHT]) {
                root.lay(at, arena.boss_front(0), two(TWIG, GROUND), &mut parts);
            }
        }
        Some(GardenSight::Dye { puddle: Some(at), .. }) => {
            PUDDLE.lay(at, FRAC_PI_2, two(shaded(SHOT_LEVELS[2], 0.45), shaded(SHOT_LEVELS[2], 0.28)), &mut parts);
        }
        Some(GardenSight::Bead { nest, .. }) => NEST.lay(nest, FRAC_PI_2, two(TWIG, GROUND), &mut parts),
        _ => {}
    }
    parts
}

fn bower(at: Point, front: f32, leaves: usize, parts: &mut Vec<Part>) {
    BOWER.lay(at, front, two(TWIG, GROUND), parts);
    // His court: all that is blue, but dull, for none of it is a target.
    let dull = two(shaded(SHOT_LEVELS[0], 0.75), shaded(SHOT_LEVELS[0], 0.4));
    let dull = |c: char| match c {
        'b' => Some(shaded(SHOT_LEVELS[0], 0.5)),
        c => dull(c),
    };
    let things: [(&Sprite, Point, f32); 9] = [
        (&FEATHER, (-20.0, 20.0), 0.4),
        (&BERRY, (-8.0, 22.0), 0.0),
        (&CAP, (4.0, 19.0), 0.2),
        (&CORNFLOWER, (17.0, 23.0), 0.0),
        (&BERRY, (-14.0, 30.0), 0.5),
        (&FEATHER, (27.0, 27.0), -0.6),
        (&CAP, (-28.0, 29.0), 0.1),
        (&BERRY, (10.0, 31.0), 0.9),
        (&CORNFLOWER, (0.0, 28.0), 0.4),
    ];
    for (thing, place, turned) in things {
        thing.lay(on(at, front, place), front + turned, dull, parts);
    }
    for k in 0..leaves.min(6) {
        let place = (-24.0 + 9.6 * k as f32, 37.0 + 2.0 * (k % 2) as f32);
        NEEDLES.lay(on(at, front, place), front + 0.8 * k as f32, dull, parts);
    }
}

/// Over the boss.
pub(super) fn over(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let tick = arena.tick();
    match arena.garden_sight() {
        Some(GardenSight::InATree { at, front, eyes, gone, coat, tongue }) => {
            let drawn = match (eyes, gone > 0) {
                (Eyes::TwoWays, false) => &IN_TREE,
                (Eyes::TwoWays, true) => &IN_TREE_NO_CREST,
                (Eyes::AtYou, false) => &LOOKS,
                (Eyes::AtYou, true) => &LOOKS_NO_CREST,
                (Eyes::AtTheNextTree, false) => &NEXT,
                (Eyes::AtTheNextTree, true) => &NEXT_NO_CREST,
            };
            drawn.lay(at, front, two(EDGE, shaded(coat, 0.36)), &mut parts);
            if let Some((from, to, share)) = tongue {
                let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
                let point = |d: f32| (from.0 + d * way.cos(), from.1 + d * way.sin());
                let out = (long * share - 9.0).max(0.0);
                (0..(out / 12.0) as usize).for_each(|k| {
                    TONGUE.lay(point(12.0 * k as f32 + 6.0), way, two(EDGE, DARK), &mut parts);
                });
                TONGUE_TIP.lay(point(out), way, two(EDGE, DARK), &mut parts);
            }
        }
        Some(GardenSight::Dance { mouth, front, way, rounds, swarm }) => {
            let at = on(mouth, front, (0.0, 3.0));
            if rounds {
                // In a round: what is near.
                let turned = 0.09 * tick as f32;
                let c = on(at, front, (9.0 * turned.cos(), 4.0 * turned.sin()));
                BEE_ROUNDS.lay(c, front + turned + FRAC_PI_2, two(EDGE, DARK), &mut parts);
            } else {
                // Up and down the way they will fly, wagging; at rest she looks out.
                let run = way.map_or(0.0, |_| 7.0 * (0.05 * tick as f32).sin());
                let way = way.unwrap_or(front);
                let c = (at.0 + run * way.cos(), at.1 + run * way.sin());
                let wags = if (tick / 9).is_multiple_of(2) { &BEE_RUNS } else { &BEE_RUNS_ON };
                wags.lay(c, way, two(EDGE, DARK), &mut parts);
            }
            if let Some(at) = swarm {
                let way = (at.1 - mouth.1).atan2(at.0 - mouth.0);
                let drawn = if (tick / 6).is_multiple_of(2) { &SWARM } else { &SWARM_ON };
                drawn.lay(at, way, two(EDGE, DARK), &mut parts);
            }
        }
        Some(GardenSight::Rustle { trees, tail, leaf }) => {
            for (k, tree) in trees.iter().enumerate() {
                rustles(*tree, tick + 31 * k as u64, &mut parts);
            }
            if let Some(tree) = tail {
                let wags = FRAC_PI_2 + 0.35 * (0.07 * tick as f32).sin();
                TAIL_OUT.lay((tree.0, tree.1 + 20.0), wags, two(EDGE, DARK), &mut parts);
            }
            if let Some((at, color)) = leaf {
                let k = SHOT_LEVELS.iter().position(|&l| l == color).unwrap_or(0);
                let drawn = [&LEAF_BLUE, &LEAF_GREEN, &LEAF_RED][k];
                let paint = |c: char| match c {
                    '#' | '*' => Some(shaded(color, 0.8)),
                    'b' | 'g' | 'r' | '+' => Some(shaded(color, 0.62)),
                    'o' | '-' => Some([18, 18, 24, 255]),
                    _ => None,
                };
                drawn.lay(at, arena.boss_front(0), paint, &mut parts);
            }
        }
        Some(GardenSight::Rats { rats, sit, color }) => {
            // They wear the color of his tune, dull: nothing breaks them.
            let runs = (tick / 9).is_multiple_of(2);
            for (at, way) in rats {
                let drawn = if sit {
                    &RAT_SITS
                } else if runs {
                    &RAT
                } else {
                    &RAT_ON
                };
                let fur = |c: char| match c {
                    '#' => Some(EDGE),
                    'o' => Some(DARK),
                    'b' => Some(shaded(color, 0.4)),
                    _ => None,
                };
                drawn.lay(at, way, fur, &mut parts);
            }
        }
        Some(GardenSight::Bead { bead: Some((at, color)), .. }) => {
            let is_blue = color == SHOT_LEVELS[0];
            parts.push(Part {
                shape: Shape::Disc(at, 13.0),
                color: {
                    let [r, g, b, _] = shot_color(color);
                    [r, g, b, 60]
                },
            });
            (if is_blue { &BEAD_BLUE } else { &BEAD_RED }).lay(at, FRAC_PI_2, two(EDGE, DARK), &mut parts);
        }
        Some(GardenSight::Knots { knots, is_slack: false, root }) => {
            for (at, share) in knots {
                // What it heard so far, round it: it lets go once that is whole.
                let [r, g, b, _] = shot_color(SHOT_LEVELS[0]);
                arc(at, 13.0, (0.0, TAU), 0.5, [r, g, b, 70], &mut parts);
                if share > 0.02 {
                    arc(at, 13.0, (-FRAC_PI_2, -FRAC_PI_2 + share * TAU), 1.3, [r, g, b, 255], &mut parts);
                }
            }
            if let Some((from, to, share)) = root {
                let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
                let point = |d: f32| (from.0 + d * way.cos(), from.1 + d * way.sin());
                let out = long * share;
                (0..(out / 26.0) as usize).for_each(|k| {
                    ROOT_PIECE.lay(point(26.0 * k as f32 + 13.0), way, two(TWIG, GROUND), &mut parts);
                });
                ROOT_TIP.lay(point((out - 14.0).max(0.0)), way, two(TWIG, GROUND), &mut parts);
            }
        }
        Some(GardenSight::Dye { cloth: Some((from, to)), .. }) => {
            let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
            let point = |d: f32| (from.0 + d * way.cos(), from.1 + d * way.sin());
            let [warp, weft] = [shaded(SHOT_LEVELS[2], 0.4), shaded(SHOT_LEVELS[0], 0.4)];
            let count = (long / 24.0) as usize;
            for k in 0..count {
                let fill = if k % 2 == 0 { warp } else { weft };
                CLOTH_PIECE.lay(point(24.0 * k as f32 + 12.0), way, two(EDGE, fill), &mut parts);
            }
            CLOTH_END.lay(from, way, two(EDGE, DARK), &mut parts);
            CLOTH_END.lay(to, way + PI, two(EDGE, DARK), &mut parts);
        }
        Some(GardenSight::Year { season: Some(_), at, turns }) if turns > 0.0 => {
            // A ring leaves him: the trees will change.
            arc(
                at,
                60.0 + 260.0 * turns,
                (0.0, TAU),
                1.0,
                [EDGE[0], EDGE[1], EDGE[2], (200.0 * (1.0 - turns)) as u8],
                &mut parts,
            );
        }
        _ => {}
    }
    parts
}

/// Somebody is among its leaves: they shake.
fn rustles(at: Point, tick: u64, parts: &mut Vec<Part>) {
    for k in 0..6 {
        let angle = TAU * k as f32 / 6.0 + 0.4 * (0.05 * tick as f32 + k as f32).sin();
        let far = 27.0 + 3.0 * (0.21 * tick as f32 + 1.7 * k as f32).sin();
        let c = (at.0 + far * angle.cos(), at.1 + far * angle.sin());
        let aside = (-3.4 * angle.sin(), 3.4 * angle.cos());
        parts.push(stroke((c.0 - aside.0, c.1 - aside.1), (c.0 + aside.0, c.1 + aside.1), 0.5, EDGE));
    }
}
