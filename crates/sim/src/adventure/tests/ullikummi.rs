// SPDX-License-Identifier: GPL-3.0-or-later
//! Ullikummi.

use super::*;
use crate::boss::ullikummi;
use crate::rng::Rng;

/// Ullikummi awake, the player before him.
fn before_ullikummi(seed: u64) -> Adventure {
    let (mut a, _) = facing_boss(seed, 20);
    a.step(Input::default());
    a
}

#[test]
fn the_stones_of_ullikummi_only_break_while_they_burn_from_his_fists_up() {
    let mut a = before_ullikummi(1);
    let at = (a.arena.player().x, a.arena.player().y);
    let burning = |a: &Adventure| -> Vec<&'static str> {
        let boss = a.arena.boss().unwrap();
        let names = ullikummi::STONES.into_iter().flatten().chain([ullikummi::SEAM]);
        names.filter(|n| boss.named(n).any(|i| !a.arena.is_sheltered(i))).collect()
    };
    for pair in ullikummi::STONES {
        let (mut hot, mut cold) = (0, 0);
        for _ in 0..180 * 14 {
            stay(&mut a, at);
            match burning(&a) {
                b if b.is_empty() => cold += 1,
                b => {
                    assert_eq!(b, pair);
                    hot += 1;
                }
            }
        }
        assert!(hot > 180 * 6 && cold > 180 * 2, "hot {hot}, cold {cold}");
        for stone in pair {
            break_named(&mut a, &[stone]);
            stay(&mut a, at);
            // What it held falls, and nothing else.
            let boss = a.arena.boss().unwrap();
            for p in boss.parts.iter().filter(|p| p.hangs_on.is_some()) {
                let held = !a.arena.structures()[named(&a, p.hangs_on.unwrap())[0]].is_broken();
                assert_eq!(!a.arena.structures()[p.number].is_broken(), held, "{stone}: {:?}", p.hangs_on);
            }
        }
    }
    stay(&mut a, at);
    assert_eq!(burning(&a), [ullikummi::SEAM]);
    a.come_back();
    assert!(ullikummi::STONES.iter().flatten().all(|n| !a.arena.structures()[named(&a, n)[0]].is_broken()));
    assert!(named(&a, ullikummi::COLUMN).iter().all(|&i| a.arena.structures()[i].is_broken()));
    assert!(ullikummi::BLADES.iter().all(|n| a.arena.structures()[named(&a, n)[0]].is_broken()));
}

#[test]
fn a_stone_of_ullikummi_that_hardens_is_mended_in_part() {
    let mut a = before_ullikummi(1);
    let at = (a.arena.player().x, a.arena.player().y);
    let fist = named(&a, ullikummi::STONES[0][0])[0];
    a.arena.wound_structure(fist, 0.8);
    let hurt = a.arena.structures()[fist].damage();
    while !a.arena.is_sheltered(fist) {
        stay(&mut a, at);
    }
    let left = a.arena.structures()[fist].damage();
    assert!(left < hurt - 0.2 && left > 0.2, "{hurt} then {left}");
}

#[test]
fn a_column_rises_red_then_hardens_and_one_broken_grows_again() {
    let mut a = before_ullikummi(1);
    let at = (a.arena.player().x, a.arena.player().y);
    let columns = named(&a, ullikummi::COLUMN);
    let is = |a: &Adventure, i: usize| {
        let s = &a.arena.structures()[i];
        (!s.is_broken(), s.is_breakable())
    };
    for _ in 0..180 * 3 {
        stay(&mut a, at);
    }
    assert_eq!(is(&a, columns[0]), (true, true), "red");
    a.arena.break_part(columns[0]);
    for _ in 0..180 * 16 {
        stay(&mut a, at);
    }
    // The first place is taken again, and what was not broken is white.
    assert!(columns.iter().filter(|&&i| is(&a, i).0).count() >= 2);
    assert!(columns.iter().any(|&i| is(&a, i) == (true, false)), "one is hard");
    assert!(is(&a, columns[0]).0);
}

#[test]
fn the_columns_of_ullikummi_never_shut_the_player_in() {
    for seed in 0..8 {
        let mut a = before_ullikummi(seed);
        let mut rng = Rng::new(seed);
        // Here and there while they rise, his arms gone half way.
        for t in 0..180 * 36 {
            if t % 200 == 0 {
                let places = places_from_the_door(&a);
                let (x, y) = places[rng.below(places.len())];
                if a.arena.fits(x, y) {
                    a.arena.move_player_to((x, y));
                }
            }
            if t == 180 * 16 {
                ullikummi::STONES.iter().for_each(|pair| break_named(&mut a, pair));
            }
            a.step(Input::default());
            a.arena.add_hull(1);
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "seed {seed}: in a wall");
        }
        let up = named(&a, ullikummi::COLUMN).iter().filter(|&&i| !a.arena.structures()[i].is_broken()).count();
        assert!(up >= 5, "seed {seed}: {up} columns");
        let places = places_from_the_door(&a);
        for name in ullikummi::BLADES {
            let s = &a.arena.structures()[named(&a, name)[0]];
            assert!(!s.is_broken(), "seed {seed}: no {name}");
            let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
            let there = places.iter().any(|p| (p.0 - x - 24.0 * ox).hypot(p.1 - y - 24.0 * oy) < 3.0);
            assert!(there, "seed {seed}: no way to the {name}");
        }
        let p = *a.arena.player();
        assert!(places.iter().any(|q| (q.0 - p.x).hypot(q.1 - p.y) < 6.0), "seed {seed}: shut in");
    }
}

#[test]
fn violet_from_the_blade_cuts_the_feet_of_ullikummi_and_nothing_else_does() {
    for (cannon, seconds, beats) in [([false, true], 60, true), ([true, false], 15, false)] {
        let mut a = before_ullikummi(1);
        ullikummi::STONES.iter().for_each(|pair| break_named(&mut a, pair));
        let blade = named(&a, ullikummi::BLADES[0])[0];
        let s = &a.arena.structures()[blade];
        let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
        let at = (x + 24.0 * ox, y + 24.0 * oy);
        let won = (0..180 * seconds).any(|_| {
            a.arena.move_player_to(at);
            a.arena.add_hull(1);
            a.step(Input { fire: cannon, aim: (-ox, -oy), ..Input::default() }).1.completed
        });
        assert_eq!(won, beats, "{cannon:?}");
    }
}

#[test]
fn going_round_ullikummi_without_a_thought_is_no_shelter() {
    let mut hits = 0;
    for seed in 1..4 {
        let mut a = before_ullikummi(seed);
        for _ in 0..180 * 15 {
            let (c, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
            let (dx, dy) = (p.x - c.0, p.y - c.1);
            let far = dx.hypot(dy).max(1.0);
            // In the room: its way in is on this circle's edge.
            let back = (80.0 - far) * 0.05;
            let move_dir = (-dy / far + dx / far * back, dx / far + dy / far * back);
            hits += a.step(Input { move_dir, ..Input::default() }).0.hit as u32;
            a.arena.add_hull(1);
        }
    }
    assert!(hits >= 4, "{hits} hits in 45 seconds");
}

#[test]
fn what_is_about_to_harden_shows_it() {
    let mut a = before_ullikummi(1);
    let at = (a.arena.player().x, a.arena.player().y);
    let watched: Vec<usize> =
        named(&a, ullikummi::STONES[0][0]).into_iter().chain(named(&a, ullikummi::COLUMN)).collect();
    let mut shown = 0;
    for _ in 0..180 * 20 {
        let burns = |a: &Adventure, i: usize| {
            let s = &a.arena.structures()[i];
            !s.is_broken() && s.is_breakable() && !a.arena.is_sheltered(i)
        };
        let before: Vec<(usize, bool)> =
            watched.iter().filter(|&&i| burns(&a, i)).map(|&i| (i, a.arena.is_cooling(i))).collect();
        stay(&mut a, at);
        for (i, warned) in before {
            if !burns(&a, i) && !a.arena.structures()[i].is_broken() {
                assert!(warned, "{i} hardened without a sign");
                shown += 1;
            }
        }
    }
    assert!(shown >= 3, "{shown}");
}

#[test]
fn standing_still_before_ullikummi_costs_dear() {
    for seed in 1..4 {
        let mut a = before_ullikummi(seed);
        let hits = (0..180 * 20).filter(|_| {
            a.arena.add_hull(1);
            a.step(Input::default()).0.hit
        });
        let hits = hits.count();
        assert!(hits >= 3, "seed {seed}: {hits}");
    }
}
