// SPDX-License-Identifier: GPL-3.0-or-later
//! Carcinos.

use super::*;
use crate::tuning::{BONNACON_SPEED, BOSS_HURRY, BOSS_SPEED};

#[test]
fn a_boss_held_by_the_walls_gathers_no_speed() {
    // The player flies about it, in corners too: over any half second,
    // it never goes faster than its own pace.
    let (mut a, _) = facing_boss(1, 4);
    let mut rng = crate::rng::Rng::new(5);
    let (mut dir, mut places) = ((0.0, 0.0), Vec::new());
    for t in 0..180 * 25 {
        if t % 80 == 0 {
            dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
        }
        a.step(Input { move_dir: dir, ..Input::default() });
        a.arena.add_hull(1);
        let boss = a.arena.boss().unwrap();
        // A turn moves its corner: not a step.
        places.push(a.arena.in_the_lair().then_some((boss.facing(), boss.corner())));
    }
    let fastest = BONNACON_SPEED.max(BOSS_SPEED * BOSS_HURRY);
    for pair in places.windows(91) {
        let (Some((f0, a)), Some((f1, b))) = (pair[0], pair[90]) else { continue };
        if pair.iter().all(|p| p.is_some_and(|p| p.0 == f0)) && f0 == f1 {
            let gone = a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
            assert!(gone as f32 <= fastest * 90.0 * 1.3, "{gone} cells in half a second");
        }
    }
}
