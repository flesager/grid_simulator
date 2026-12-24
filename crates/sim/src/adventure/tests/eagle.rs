// SPDX-License-Identifier: GPL-3.0-or-later
//! The Eagle.

use super::*;
use crate::boss::{self, Mood, eagle};

/// The Eagle awake, the player before it, and the way it faces.
fn before_the_eagle(seed: u64) -> (Adventure, (f32, f32)) {
    let (mut a, out) = facing_boss(seed, 10);
    a.step(Input::default());
    (a, out)
}

/// The same, about to beat its wings.
fn before_the_gust(seed: u64) -> (Adventure, (f32, f32)) {
    let (mut a, _) = before_the_eagle(seed);
    let at = (a.arena.player().x, a.arena.player().y);
    let warned = (0..180 * 30).any(|_| {
        stay(&mut a, at);
        is_doing(&a, |act| matches!(act, eagle::Act::Warning { .. }))
    });
    assert!(warned, "seed {seed}: it never faces the player");
    let out = outward(a.arena.boss().unwrap().facing());
    (a, out)
}

fn is_doing(a: &Adventure, what: impl Fn(eagle::Act) -> bool) -> bool {
    matches!(a.arena.boss().unwrap().mood(), Mood::Fighting(boss::Act::Eagle(act)) if what(act))
}

#[test]
fn a_blow_never_throws_the_player_out_of_the_fight() {
    // Hit again and again, standing where they came in.
    for level in levels_with_a_boss() {
        let (mut a, _) = facing_boss(1, level);
        a.step(Input::default());
        let mut hits = 0;
        for _ in 0..180 * 25 {
            hits += a.step(Input::default()).0.hit as u32;
            a.arena.add_hull(1);
            assert!(a.arena.in_the_lair(), "level {level}: out after {hits} hits");
        }
        assert!(hits > 0, "level {level}: never hit");
        // Nor with a key held across the way in, or toward the boss.
        for (across, along) in [(1.0, 0.0), (-1.0, 0.0), (0.0, -1.0), (1.0, -1.0)] {
            let (mut a, (ox, oy)) = facing_boss(1, level);
            a.step(Input::default());
            a.arena.throw_player((ox * 2.5, oy * 2.5));
            let dir = (oy * across + ox * along, ox * across + oy * along);
            for t in 0..180 {
                a.step(Input { move_dir: dir, ..Input::default() });
                assert!(a.arena.in_the_lair(), "level {level}, {dir:?}: out after {t} ticks");
            }
        }
    }
}

#[test]
fn the_eagle_is_all_bone_from_the_front() {
    // Each color held on it from the front, until it flies off.
    for fire in [[true, false], [true, true], [false, true]] {
        let (mut a, _) = before_the_gust(1);
        while !is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. })) {
            let (at, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
            a.step(Input { fire, aim: (at.0 - p.x, at.1 - p.y), ..Input::default() });
        }
        let boss = a.arena.boss().unwrap();
        let hurt = boss.every_part().map(|i| a.arena.structures()[i].damage()).fold(0.0, f32::max);
        assert!(hurt < 0.06, "fired {fire:?}: {hurt}");
    }
}

#[test]
fn the_body_of_the_eagle_is_out_of_reach_until_it_falls() {
    // Red held on it from behind, for five seconds.
    for fallen in [false, true] {
        let (mut a, _) = before_the_eagle(1);
        if fallen {
            let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
            limbs.into_iter().for_each(|i| a.arena.break_part(i));
        }
        let body = named(&a, "body")[0];
        for _ in 0..180 * 5 {
            let behind = before_the_core(&a, -70.0, 0.0);
            if a.arena.fits(behind.0, behind.1) {
                a.arena.move_player_to(behind);
            }
            let (at, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
            a.step(Input { fire: [false, true], aim: (at.0 - p.x, at.1 - p.y), ..Input::default() });
            a.arena.add_hull(1);
        }
        let hurt = a.arena.structures()[body].damage();
        assert_eq!(hurt > 0.03, fallen, "fallen {fallen}: {hurt}");
        assert!(fallen || hurt == 0.0);
    }
}

#[test]
fn the_gust_pushes_the_player_never_out_of_the_room() {
    let mut tried = 0;
    for seed in 0..8 {
        let (a, (ox, oy)) = before_the_gust(seed);
        let (near, room) = (before_the_core(&a, 75.0, 0.0), a.path.rooms.last().unwrap().bounds);
        let ahead = if ox + oy > 0.0 {
            (room.2 as f32 - near.0) * ox + (room.3 as f32 - near.1) * oy
        } else {
            (room.0 as f32 - near.0) * ox + (room.1 as f32 - near.1) * oy
        };
        if ahead < 40.0 {
            // It came too near the wall: nowhere to be pushed to.
            continue;
        }
        tried += 1;
        let pushed = |tip: bool| {
            let (mut a, (ox, oy)) = before_the_gust(seed);
            if tip {
                a.arena.break_part(named(&a, eagle::TIPS[0])[0]);
            }
            let near = before_the_core(&a, 75.0, 0.0);
            a.arena.move_player_to(near);
            let hull = a.arena.player().hull();
            let mut far = 0.0f32;
            while !is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. })) {
                a.step(Input::default());
                let p = a.arena.player();
                // Not once hit by a feather: thrown.
                if p.hull() == hull {
                    far = far.max((p.x - near.0) * ox + (p.y - near.1) * oy);
                }
                assert!(a.arena.in_the_lair(), "seed {seed}: blown out of the room");
            }
            far
        };
        let (whole, lame) = (pushed(false), pushed(true));
        assert!(whole > 10.0 && lame < whole, "seed {seed}: {whole} cells, {lame} without a tip");
    }
    assert!(tried >= 3, "{tried} seeds only had room for it");
}

#[test]
fn the_wings_of_the_fallen_eagle_push_and_its_beak_strikes() {
    // As it pecks: before its beak, and before the end of a wing.
    for (aside, struck) in [(0.0, true), (48.0, false), (-48.0, false)] {
        let (mut a, _) = before_the_eagle(1);
        let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
        limbs.into_iter().for_each(|i| a.arena.break_part(i));
        let near = |a: &Adventure, aside: f32| before_the_core(a, 80.0, aside);
        for _ in 0..180 * 20 {
            let at = near(&a, 0.0);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            a.step(Input::default());
            if is_doing(&a, |act| matches!(act, eagle::Act::Pecking { .. })) {
                break;
            }
        }
        let at = near(&a, aside);
        assert!(a.arena.fits(at.0, at.1), "no room there");
        a.arena.move_player_to(at);
        let mut hit = false;
        while is_doing(&a, |act| matches!(act, eagle::Act::Pecking { .. })) {
            hit |= a.step(Input::default()).0.hit;
        }
        assert_eq!(hit, struck, "{aside} cells aside");
    }
}

#[test]
fn the_eagle_turns_its_back_in_flight() {
    for seed in 0..4 {
        let (mut a, _) = before_the_eagle(seed);
        let at = (a.arena.player().x, a.arena.player().y);
        let mut behind = 0;
        for _ in 0..180 * 25 {
            stay(&mut a, at);
            let (side, p) = (a.arena.boss().unwrap().facing(), a.arena.player());
            let (bag, (ox, oy)) = (before_the_core(&a, 0.0, 0.0), outward(side));
            behind += ((p.x - bag.0) * ox + (p.y - bag.1) * oy < 0.0) as u32;
        }
        assert!(behind > 180 * 3, "seed {seed}: its back shown {behind} ticks in 25 seconds");
    }
}

#[test]
fn the_eagle_without_feathers_stays_on_the_ground_and_pecks() {
    let (mut a, _) = before_the_eagle(1);
    let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
    limbs.into_iter().for_each(|i| a.arena.break_part(i));
    let mut hits = 0;
    for t in 0..180 * 20 {
        // Back before its beak now and then, wherever it was thrown.
        let near = before_the_core(&a, 85.0, 0.0);
        if t % 360 == 0 && a.arena.fits(near.0, near.1) {
            a.arena.move_player_to(near);
        }
        hits += a.step(Input::default()).0.hit as u32;
        a.arena.add_hull(1);
        assert!(!is_doing(&a, |act| matches!(act, eagle::Act::Gliding { .. } | eagle::Act::Beating { .. })));
    }
    assert!(hits >= 3, "{hits} hits in 20 seconds");
}
