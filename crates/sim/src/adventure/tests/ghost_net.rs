// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ghost Net.

use super::*;
use crate::tuning::NET_RING;

/// The Ghost Net awake, the player far enough in its mouth.
fn in_the_net(seed: u64) -> Adventure {
    let (mut a, _) = facing_boss(seed, 8);
    a.step(Input::default());
    // It opens to who comes.
    for _ in 0..180 {
        let at = before_the_core(&a, 110.0, 0.0);
        a.arena.move_player_to(at);
        a.step(Input::default());
    }
    let at = before_the_core(&a, 45.0, 0.0);
    assert!(a.arena.fits(at.0, at.1));
    a.arena.move_player_to(at);
    a
}

#[test]
fn the_net_shuts_on_who_stays_in_its_mouth_not_on_who_leaves() {
    let mut a = in_the_net(1);
    let bitten = (0..180 * 6).find(|_| a.step(Input::default()).0.hit).expect("never bitten");
    assert!((180 * 2..180 * 5).contains(&bitten), "after {bitten} ticks");
    // Leaving once it begins to shut, flying: not a scratch, however slow
    // the mesh makes them.
    let mut a = in_the_net(1);
    (0..190).for_each(|_| assert!(!a.step(Input::default()).0.hit));
    let (ox, oy) = outward(a.arena.boss().unwrap().facing());
    let out = |a: &Adventure| {
        let (x, y) = before_the_core(a, 80.0, 0.0);
        (a.arena.player().x - x) * ox + (a.arena.player().y - y) * oy > 0.0
    };
    let left = (0..300).find(|_| {
        assert!(!a.step(Input { move_dir: (ox, oy), ..Input::default() }).0.hit, "bitten on the way out");
        out(&a)
    });
    assert!(left.is_some_and(|t| t > 40), "{left:?}: the mesh slows them");
}

#[test]
fn nobody_beats_the_net_standing_at_its_lips() {
    // Kept there or just before, firing red at the bag: hit all the same.
    for far in [68.0, 74.0, 80.0, 90.0] {
        let mut a = in_the_net(2);
        let mut hits = 0;
        for _ in 0..180 * 20 {
            let at = before_the_core(&a, far, 0.0);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let (bag, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
            let input = Input { fire: [false, true], aim: (bag.0 - p.x, bag.1 - p.y), ..Input::default() };
            hits += a.step(input).0.hit as u32;
            a.arena.add_hull(1);
        }
        assert!(hits >= 2, "{far} cells before the bag: {hits} hits in 20 seconds");
    }
}

#[test]
fn the_net_hits_who_stands_still_before_a_mouth_that_hangs_open() {
    for seed in 1..4 {
        let mut a = in_the_net(seed);
        named(&a, "left floats").into_iter().for_each(|i| a.arena.break_part(i));
        let at = before_the_core(&a, 100.0, 0.0);
        a.arena.move_player_to(at);
        let mut hits = 0;
        for _ in 0..180 * 20 {
            hits += a.step(Input::default()).0.hit as u32;
            a.arena.add_hull(1);
        }
        assert!(hits >= 3, "seed {seed}: {hits} hits in 20 seconds");
    }
}

#[test]
fn the_net_leaves_a_way_out_of_the_corners() {
    // The player pressed in a corner of the room for twenty seconds: at any
    // time, a way from there to the free ground of the room.
    for seed in [1, 3] {
        for (across, along) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let (mut a, _) = facing_boss(seed, 8);
            a.step(Input::default());
            let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let dir = (across * 2.0 - 1.0, along * 2.0 - 1.0);
            for t in 0..180 * 20 {
                a.step(Input { move_dir: dir, ..Input::default() });
                a.arena.add_hull(1);
                if t % 360 != 0 || t == 0 || !a.arena.in_the_lair() {
                    continue;
                }
                // Everywhere they can fly to.
                let p = a.arena.player();
                let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
                while let Some((x, y)) = todo.pop() {
                    let (px, py) = (p.x + x as f32, p.y + y as f32);
                    let inside = (left as f32 - 12.0..right as f32 + 12.0).contains(&px)
                        && (top as f32 - 12.0..bottom as f32 + 12.0).contains(&py);
                    if inside && a.arena.fits(px, py) && seen.insert((x, y)) {
                        todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                    }
                }
                let room = (right - left) * (bottom - top);
                assert!(seen.len() > room / 6, "seed {seed}, {dir:?}, tick {t}: shut in {} cells", seen.len());
            }
        }
    }
}

#[test]
fn a_wing_without_its_floats_never_shuts() {
    let mut a = in_the_net(1);
    named(&a, "left floats").into_iter().for_each(|i| a.arena.break_part(i));
    for t in 0..180 * 12 {
        a.step(Input::default());
        // Kept there; what it spits can still hit.
        let at = before_the_core(&a, 45.0, 0.0);
        a.arena.move_player_to(at);
        a.arena.add_hull(1);
        let open = before_the_core(&a, 70.0, 0.0);
        assert!(a.arena.fits(open.0, open.1), "tick {t}: shut");
    }
}

#[test]
fn a_wing_takes_its_floats_with_it_and_the_net_whirls() {
    let (mut a, _) = facing_boss(1, 8);
    a.step(Input::default());
    a.arena.break_part(named(&a, "left wing")[0]);
    let at = (a.arena.player().x, a.arena.player().y);
    stay(&mut a, at);
    let gone = |a: &Adventure, name| named(a, name).iter().all(|&i| a.arena.structures()[i].is_broken());
    assert!(gone(&a, "left floats") && gone(&a, "left ropes") && !gone(&a, "right floats"));
    let (mut most, mut faced) = (0, Vec::new());
    for _ in 0..180 * 12 {
        stay(&mut a, at);
        most = most.max(a.arena.projectiles().len());
        let facing = a.arena.boss().unwrap().facing();
        if !faced.contains(&facing) {
            faced.push(facing);
        }
    }
    assert!(most >= NET_RING - 2 && faced.len() == 4, "{most} at once, faced {faced:?}");
}

#[test]
fn the_bag_of_the_net_is_sheltered_from_afar() {
    // Red held on it from so far, for ten seconds: what it does.
    let hurt = |far: f32| {
        let (mut a, _) = facing_boss(1, 8);
        a.step(Input::default());
        let bag = named(&a, "bag")[0];
        for _ in 0..180 * 10 {
            let at = before_the_core(&a, far, 0.0);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let ((x, y), p) = (a.arena.structures()[bag].center(), a.arena.player());
            a.step(Input { fire: [false, true], aim: (x - p.x, y - p.y), ..Input::default() });
            a.arena.add_hull(1);
        }
        a.arena.structures()[bag].damage()
    };
    let (near, far) = (hurt(55.0), hurt(130.0));
    assert!(near > 0.2 && far < near / 3.0, "near {near}, far {far}");
}

#[test]
fn the_wings_of_the_net_never_wall_the_player_in() {
    // Flown about in it at random: its parts never overlap, its cells are
    // walls, and the player is in none.
    for seed in 1..3 {
        let mut a = in_the_net(seed);
        let mut rng = crate::rng::Rng::new(seed);
        let mut dir = (0.0, 0.0);
        for t in 0..180 * 20 {
            if t % 50 == 0 {
                dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            }
            if t % 700 == 0 {
                let at = before_the_core(&a, 45.0, 0.0);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
            }
            a.step(Input { move_dir: dir, ..Input::default() });
            a.arena.add_hull(1);
            let p = a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "seed {seed}, tick {t}: the player is in a wall");
            if t % 30 == 0 {
                let boss = a.arena.boss().unwrap();
                let mut cells: Vec<_> = boss.every_part().flat_map(|i| a.arena.structures()[i].cells()).collect();
                assert!(cells.iter().all(|&(x, y)| a.arena.is_wall(x, y)), "seed {seed}, tick {t}");
                let all = cells.len();
                cells.sort_unstable();
                cells.dedup();
                assert_eq!(cells.len(), all, "seed {seed}, tick {t}: parts on one another");
            }
        }
    }
}
