// SPDX-License-Identifier: GPL-3.0-or-later
//! Ammout.

use super::*;
use crate::boss::ammout;

/// The jaws and the mane of Ammout, by number.
fn jaws_and_mane(a: &Adventure) -> [usize; 2] {
    let limb = |level: usize| {
        let color = Some(SHOT_LEVELS[level]);
        a.arena.boss().unwrap().parts(Role::Limb).find(|&i| a.arena.structures()[i].color() == color).unwrap()
    };
    [limb(1), limb(2)]
}

#[test]
fn ammout_heals_the_limb_that_is_too_hurt() {
    let (mut a, _) = facing_boss(1, 6);
    a.step(Input::default());
    let [jaws, mane] = jaws_and_mane(&a);
    let hurt = |a: &Adventure, i: usize| a.arena.structures()[i].damage();
    // A little more hurt: it stays so. Much more: it heals, down to
    // where it stops mattering.
    a.arena.wound_structure(jaws, 0.2);
    (0..180).for_each(|_| drop(a.step(Input::default())));
    assert!((hurt(&a, jaws) - 0.2).abs() < 1e-3 && a.arena.scales().is_some_and(|l| (-1.0..0.0).contains(&l)));
    a.arena.wound_structure(jaws, 0.4);
    (0..180).for_each(|_| drop(a.step(Input::default())));
    assert!((0.45..0.5).contains(&hurt(&a, jaws)), "{}", hurt(&a, jaws));
    // Balanced again by hurting the other one: it heals no more.
    a.arena.wound_structure(mane, 0.4);
    let before = hurt(&a, jaws);
    (0..90).for_each(|_| drop(a.step(Input::default())));
    assert_eq!(hurt(&a, jaws), before);
}

#[test]
fn a_limb_of_ammout_broken_alone_grows_back() {
    let (mut a, _) = facing_boss(1, 6);
    a.step(Input::default());
    let [jaws, mane] = jaws_and_mane(&a);
    a.arena.break_part(jaws);
    a.step(Input::default());
    let trims = || a.arena.boss().unwrap().hanging_on(ammout::JAWS);
    assert!(trims().all(|i| a.arena.structures()[i].is_broken()), "the teeth go with the jaws");
    let at = (a.arena.player().x, a.arena.player().y);
    let back = (0..180 * 20).find(|_| {
        stay(&mut a, at);
        !a.arena.structures()[jaws].is_broken()
    });
    assert!(back.is_some_and(|t| t > 180 * 10), "{back:?}");
    // In its place, with the others: all apart, all walls.
    let boss = a.arena.boss().unwrap();
    let cells: Vec<_> = boss.every_part().flat_map(|i| a.arena.structures()[i].cells()).collect();
    let mut once = cells.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), cells.len(), "parts on one another");
    assert!(cells.iter().all(|&(x, y)| a.arena.is_wall(x, y)));
    // Both broken: they stay so, and the plate falls.
    a.arena.break_part(jaws);
    a.arena.break_part(mane);
    (0..180 * 14).for_each(|_| stay(&mut a, at));
    let boss = a.arena.boss().unwrap();
    let broken = |role| boss.parts(role).all(|i| a.arena.structures()[i].is_broken());
    assert!(broken(Role::Limb) && broken(Role::Plate) && !broken(Role::Core));
}

#[test]
fn a_wall_stuns_ammout() {
    let (mut a, _) = facing_boss(1, 6);
    let mut stunned = 0;
    let at = (a.arena.player().x, a.arena.player().y);
    for _ in 0..180 * 15 {
        stay(&mut a, at);
        stunned += a.arena.boss().unwrap().is_stunned() as u32;
    }
    assert!(stunned > 300, "stunned {stunned} ticks in 15 seconds");
}

#[test]
fn ammout_cannot_be_rushed_by_one_limb() {
    // Her jaws fired at from the front, alone, for long: they never break.
    let (mut a, _) = facing_boss(1, 6);
    a.step(Input::default());
    let [jaws, _] = jaws_and_mane(&a);
    let mut most = 0.0f32;
    for _ in 0..180 * 20 {
        go_round(&mut a, SHOT_LEVELS[1]);
        let ((x, y), p) = (a.arena.structures()[jaws].center(), a.arena.player());
        let input = Input { fire: [true, true], aim: (x - p.x, y - p.y), ..Input::default() };
        a.step(input);
        a.arena.add_hull(1);
        most = most.max(a.arena.structures()[jaws].damage());
    }
    assert!((0.2..0.4).contains(&most), "{most}");
}

#[test]
fn ammout_fights_on_with_the_player_where_her_jaws_grow_back() {
    // Kept in the gap from before they are due: hit, shoved off, or they
    // are back.
    let (mut a, _) = facing_boss(1, 6);
    a.step(Input::default());
    let [jaws, _] = jaws_and_mane(&a);
    a.arena.break_part(jaws);
    let gap = |a: &Adventure| {
        let boss = a.arena.boss().unwrap();
        let ((x, y), (w, h)) = (boss.corner(), boss.kind().size(boss.facing()));
        let (ox, oy) = outward(boss.facing());
        let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
        (cx + ox * 40.0, cy + oy * 40.0)
    };
    let (mut hits, mut back) = (0, false);
    for t in 0..180 * 30 {
        if t > 180 * 11 {
            let at = gap(&a);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
        } else {
            let at = (a.arena.player().x, a.arena.player().y);
            stay(&mut a, at);
        }
        let hit = a.step(Input::default()).0.hit;
        let v = a.arena.player().velocity();
        hits += ((hit || v.0.hypot(v.1) > 1.5) && t > 180 * 12) as u32;
        a.arena.add_hull(1);
        back |= !a.arena.structures()[jaws].is_broken();
    }
    assert!(hits > 0 || back, "she gave up the fight");
}
