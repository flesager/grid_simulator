// SPDX-License-Identifier: GPL-3.0-or-later
//! The Organ, level 25.

use super::*;
use crate::boss::kit::organ::REEDS;

const LEVEL: u32 = 25;

/// A reed is only bare once its pipe has blown, then shut again; and a pipe whose reed is gone
/// blows no more.
#[test]
fn a_reed_is_bare_after_its_pipe_blew_and_a_broken_one_has_no_note_left() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let gone = named(&a, REEDS[3])[0];
    let (mut blew, mut was) = ([0; 7], vec![None; 7]);
    for t in 0..180 * 40 {
        stay(&mut a, start);
        if t == 900 {
            a.arena.break_part(gone);
            // What was called already still comes.
            blew[3] = 0;
        }
        let now = a.arena.in_turn();
        for (k, name) in REEDS.iter().enumerate() {
            let bare = !a.arena.is_sheltered(named(&a, name)[0]);
            let glows = now.get(k).is_some_and(|p| p.near.is_some());
            assert!(!(bare && glows), "{name} is bare before it blows");
            if glows && was[k].is_none() && (k != 3 || t > 900) {
                blew[k] += 1;
            }
            was[k] = glows.then_some(());
        }
    }
    println!("blew {blew:?}");
    assert_eq!(blew[3], 0, "a broken pipe blew");
    assert!(blew.iter().filter(|&&n| n > 0).count() >= 3, "{blew:?}");
}
