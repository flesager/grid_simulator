// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hidebehind, level 28.

use super::*;

const LEVEL: u32 = 28;

/// Which way it holds its mast, from the way the player is, in degrees.
fn off(a: &Adventure) -> f32 {
    let ((x, y), angle) = a.arena.boss_body(0).unwrap();
    let front = angle + std::f32::consts::FRAC_PI_2;
    let to = (a.arena.player().y - y).atan2(a.arena.player().x - x);
    ((to - front + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).to_degrees()
}

/// Which step of its fight it is at.
fn step(a: &Adventure) -> usize {
    match a.arena.boss().unwrap().mood {
        crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) => play.step,
        _ => usize::MAX,
    }
}

#[test]
fn it_goes_round_its_mast_and_from_one_mast_to_another() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.arena.still_the_waves();
    let masts = a.arena.masts().to_vec();
    assert_eq!(masts.len(), 5, "{masts:?}");
    let far = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1);
    let (mut held, mut worst, mut leaps) = (std::collections::HashSet::new(), 0.0f32, 0);
    let mut hidden = 0;
    for t in 0..180 * 60 {
        a.arena.add_hull(1);
        // Round the middle of the room.
        let around = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
        let turn = t as f32 * 0.004;
        let at = (around.0 + 80.0 * turn.cos(), around.1 + 80.0 * turn.sin());
        if a.arena.fits(at.0, at.1) {
            a.arena.move_player_to(at);
        }
        let was = step(&a);
        a.step(Input::default());
        let pivot = a.arena.boss_body(0).unwrap().0;
        if step(&a) == 0 {
            let k = (0..5).min_by(|&i, &j| far(masts[i], pivot).total_cmp(&far(masts[j], pivot))).unwrap();
            assert!(far(masts[k], pivot) < 2.5, "it holds none: {pivot:?} of {masts:?}");
            held.insert(k);
            hidden += 1;
            // Once it had the time to go round.
            if hidden > 260 {
                worst = worst.max(off(&a).abs());
            }
        } else {
            hidden = 0;
        }
        leaps += usize::from(was != step(&a) && step(&a) == 2);
    }
    println!("held {held:?}, {leaps} leaps, at most {worst:.0} degrees off");
    assert!(held.len() >= 3 && leaps >= 5);
    assert!(worst < 25.0, "its back shows: {worst} degrees off");
}
