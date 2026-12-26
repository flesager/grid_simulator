// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kelpie, level 22.

use super::*;

const LEVEL: u32 = 22;

fn at(a: &Adventure) -> (f32, f32) {
    a.arena.boss_body(0).expect("a horse").0
}

/// Stays before it until it has them on its back: false if it never does.
fn is_taken(a: &mut Adventure) -> bool {
    (0..180 * 12).any(|_| {
        let (x, y) = at(a);
        let p = a.arena.player();
        a.step(Input { move_dir: (x - p.x, y - p.y), ..Input::default() });
        a.arena.is_held()
    })
}

#[test]
fn whoever_touches_it_is_carried_to_a_pool_and_loses_a_point_there() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let hull = a.arena.player().hull();
    assert!(is_taken(&mut a) && a.arena.player().hull() == hull, "to be taken does not wound");
    let mut ticks = 0;
    while a.arena.is_held() && ticks < 2000 {
        // Whatever they try.
        a.step(Input { move_dir: (0.3, 1.0), ..Input::default() });
        ticks += 1;
        let ((x, y), p) = (at(&a), a.arena.player());
        assert!(ticks < 40 || ((p.x - x).hypot(p.y - y) - 51.0).abs() < 9.0, "on its back: {:?}", (p.x - x, p.y - y));
    }
    println!("carried for {:.1} s", ticks as f32 / 180.0);
    assert!((250..720).contains(&ticks), "{ticks}");
    assert_eq!(a.arena.player().hull(), hull - 1);
    let (pools, (wide, _)) = a.arena.pools().expect("two pools");
    assert!(pools.iter().any(|p| (p.0 - at(&a).0).abs() < wide), "at {:?}, pools {pools:?}", at(&a));
    assert!(a.arena.fits(a.arena.player().x, a.arena.player().y), "in the open");
}

#[test]
fn its_knot_broken_on_the_way_it_lets_go() {
    let (mut a, _) = facing_boss(3, LEVEL);
    assert!(is_taken(&mut a));
    let (hull, knot) = (a.arena.player().hull(), named(&a, "knot")[0]);
    // As worn as a first ride leaves it.
    a.arena.wound_structure(knot, 0.8);
    let was = a.arena.structures()[knot].damage();
    let mut ticks = 0;
    while a.arena.is_held() && ticks < 2000 {
        let ((x, y), p) = (a.arena.structures()[knot].center(), a.arena.player());
        let aim = (x - p.x, y - p.y);
        a.step(Input { fire: [true, false], aim, ..Input::default() });
        ticks += 1;
    }
    let worn = a.arena.structures()[knot].damage() - was;
    println!("free after {:.1} s, the knot worn by {worn}", ticks as f32 / 180.0);
    assert!(a.arena.structures()[knot].is_broken() && a.arena.player().hull() == hull);
    // It takes nobody any more, but runs over them.
    let hit = (0..180 * 12).any(|_| {
        let ((x, y), p) = (at(&a), a.arena.player());
        let events = a.step(Input { move_dir: (x - p.x, y - p.y), ..Input::default() }).0;
        assert!(!a.arena.is_held());
        events.hit
    });
    assert!(hit);
}

#[test]
fn it_runs_both_ways_on_its_feet() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let (knot, mut ways) = (named(&a, "knot")[0], [0, 0]);
    let mut was = at(&a);
    for _ in 0..180 * 25 {
        stay(&mut a, start);
        let (now, up) = (at(&a), a.arena.structures()[knot].center());
        // Its knot is over its middle, whichever way it goes.
        assert!(up.1 < now.1 - 8.0, "{up:?}, {now:?}");
        ways[usize::from(now.0 > was.0)] += usize::from(now.0 != was.0);
        was = now;
    }
    assert!(ways.iter().all(|&n| n > 100), "{ways:?}");
}
