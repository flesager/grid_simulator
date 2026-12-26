// SPDX-License-Identifier: GPL-3.0-or-later
//! The Geyser, level 26.

use super::*;
use crate::boss::kit::geyser::ARMS;

const LEVEL: u32 = 26;

/// Which arms show they are about to throw, in order; an arm is bare only as the last of a tune.
fn tunes(a: &mut Adventure, start: (f32, f32), seconds: usize) -> Vec<Vec<usize>> {
    let (mut all, mut was) = (vec![Vec::new()], [false; 5]);
    let mut bare = false;
    for _ in 0..180 * seconds {
        stay(a, start);
        let now = a.arena.in_turn();
        for (k, arm) in now.iter().enumerate() {
            if arm.near.is_some() && !was[k] {
                all.last_mut().unwrap().push(k);
            }
            was[k] = arm.near.is_some();
        }
        if now.iter().any(|arm| arm.bare) && !bare {
            assert_eq!(now.iter().filter(|arm| arm.bare).count(), 1);
            let last = now.iter().position(|arm| arm.bare);
            assert_eq!(all.last().unwrap().last().copied(), last, "the last of the tune is the open one");
            all.push(Vec::new());
        }
        bare = now.iter().any(|arm| arm.bare);
    }
    all.pop();
    all
}

#[test]
fn its_tune_repeats_one_note_longer_and_goes_round_without_a_broken_arm() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let all = tunes(&mut a, start, 40);
    println!("{all:?}");
    assert!(all.len() >= 4);
    for (two, k) in all.windows(2).zip(0..) {
        let long = (k + 3usize).min(5);
        assert_eq!(two[1].len(), long, "{all:?}");
        assert_eq!(two[1][..two[0].len()], two[0][..], "the same, and one more");
    }
    let gone = all[0][0];
    let i = named(&a, ARMS[gone])[0];
    a.arena.break_part(i);
    let after = tunes(&mut a, start, 30);
    println!("without {gone}: {after:?}");
    assert!(after.iter().skip(1).all(|tune| !tune.contains(&gone) && tune.len() <= 4), "{after:?}");
}

/// It leans one way, then the other, and its face stays up.
#[test]
fn it_never_leans_far() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let (mut low, mut high) = (0.0f32, 0.0f32);
    for _ in 0..180 * 40 {
        stay(&mut a, start);
        let angle = a.arena.boss_body(0).unwrap().1.sin().asin().to_degrees();
        (low, high) = (low.min(angle), high.max(angle));
    }
    println!("from {low} to {high} degrees");
    assert!(low < -10.0 && high > 10.0 && low > -20.0 && high < 20.0);
}
