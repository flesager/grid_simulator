// SPDX-License-Identifier: GPL-3.0-or-later
//! Skoll and Hati, level 31.

use super::*;

const LEVEL: u32 = 31;

/// Where one of them is, in its room.
fn wolf(a: &Adventure, k: usize) -> (f32, f32) {
    a.arena.boss_body(k).unwrap().0
}

/// Stays there and holds a color at one of them, until one falls in or so many seconds: which one,
/// and when.
fn until_one_sinks(at: (f32, f32), fire: [bool; 2], frozen: bool, seconds: u64) -> Option<(usize, f32)> {
    let (mut a, _) = facing_boss(2, LEVEL);
    let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    a.arena.move_player_to((room.0 as f32 + at.0, room.1 as f32 + at.1));
    if frozen {
        a.arena.turn_the_waters(true, |_| true);
    }
    for t in 0..180 * seconds {
        let p = *a.arena.player();
        let home = (room.0 as f32 + at.0, room.1 as f32 + at.1);
        let hunts = a.arena.runs().map_or(wolf(&a, 1), |r| r.0);
        let aim = (hunts.0 - p.x, hunts.1 - p.y);
        a.step(Input { fire, aim, move_dir: (home.0 - p.x, home.1 - p.y), ..Input::default() });
        a.arena.add_hull(1);
        for (k, name) in ["skoll's pelt", "hati's pelt"].into_iter().enumerate() {
            if !a.arena.boss_has(name) {
                return Some((k, t as f32 / 180.0));
            }
        }
    }
    None
}

#[test]
fn red_at_ones_feet_cuts_her_road() {
    let falls = [(24.0, 108.0), (138.0, 24.0), (252.0, 108.0)].map(|at| until_one_sinks(at, [false, true], false, 40));
    println!("{falls:?}");
    assert!(falls.iter().filter(|f| f.is_some_and(|(k, _)| k == 1)).count() >= 2, "{falls:?}");
}

#[test]
fn ice_does_not_bear_him_for_long() {
    // Where he comes over the lake: not when he runs along its bank.
    let falls = [(24.0, 108.0), (138.0, 192.0), (252.0, 108.0)].map(|at| until_one_sinks(at, [false; 2], true, 40));
    println!("{falls:?}");
    assert!(falls.iter().all(|f| f.is_some_and(|(k, _)| k == 0)), "{falls:?}");
}
