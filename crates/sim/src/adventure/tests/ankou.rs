// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ankou, level 30.

use super::*;

const LEVEL: u32 = 30;

/// Where its parts of this name are, if they are there.
fn is_there(a: &Adventure, name: &'static str) -> bool {
    named(a, name).into_iter().any(|i| !a.arena.structures()[i].is_broken())
}

fn step(a: &mut Adventure, ticks: u64) {
    for _ in 0..ticks {
        a.arena.add_hull(1);
        a.step(Input::default());
    }
}

/// His cart goes away, its ruts show, it comes along them, stops, and so on; what it lost is
/// lost, what it did not is there again.
#[test]
fn his_cart_goes_away_and_comes_back_along_its_ruts() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.arena.still_the_waves();
    assert!(is_there(&a, "cart") && !is_there(&a, "man"));
    let mut came = 0;
    let mut there = true;
    for t in 0..180 * 40u64 {
        step(&mut a, 1);
        let now = is_there(&a, "cart");
        if now && !there {
            came += 1;
            let (ruts, _) = a.arena.ruts().expect("its ruts showed before it came");
            let at = a.arena.boss_body(0).unwrap().0;
            assert!((ruts[0].0 - at.0).hypot(ruts[0].1 - at.1) < 6.0);
            assert_eq!(is_there(&a, "the one who leads"), came <= 2, "after {t} ticks");
            if came == 2 {
                let i = named(&a, "the one who leads")[0];
                a.arena.break_part(i);
            }
        }
        if now {
            // All that is there goes together.
            let (cart, wheel) = (a.arena.boss_body(0).unwrap().0, named(&a, "left wheel")[0]);
            let (x, y) = a.arena.structures()[wheel].center();
            assert!((cart.0 - x).hypot(cart.1 - y) < 50.0);
        }
        there = now;
    }
    assert!(came >= 4, "{came} times");
}

/// Dropped as his cart is about to leave, it would strike nobody: it is given back. Felt, it is
/// spent.
#[test]
fn no_bomb_is_lost_on_a_cart_that_leaves() {
    let (mut a, _) = facing_boss(2, LEVEL);
    let (mut spent, mut given_back) = (0, 0);
    for _ in 0..60 {
        a.arena.set_bombs(3);
        // Whatever the cart does: every moment of its way has its bomb.
        step(&mut a, 37);
        let at = before_the_core(&a, 75.0, 0.0);
        if is_there(&a, "cart") && a.arena.fits(at.0, at.1) {
            a.arena.move_player_to(at);
        }
        let felt = a.arena.boss().unwrap().bombed;
        a.step(Input { bomb: true, ..Input::default() });
        assert_eq!(a.arena.bombs(), 2);
        let mut away_all_along = true;
        while a.arena.bomb().is_some() {
            let strikes = a.arena.bomb().unwrap().discharge(a.arena.tick()).is_some_and(|d| d > 0.5);
            away_all_along &= !strikes || !is_there(&a, "cart");
            step(&mut a, 1);
        }
        let felt = a.arena.boss().unwrap().bombed > felt;
        if felt {
            assert_eq!(a.arena.bombs(), 2);
            spent += 1;
        } else if away_all_along {
            assert_eq!(a.arena.bombs(), 3);
            given_back += 1;
        }
        // Not to wear him out.
        if a.arena.boss().unwrap().bombed > 3 {
            a = facing_boss(2, LEVEL).0;
        }
    }
    assert!(spent > 0 && given_back > 0, "{spent} spent, {given_back} given back");
}

/// Its companions, then its wheels, then him: he steps down, and is let go in the end, not broken.
#[test]
fn he_steps_down_once_his_wheels_are_gone_and_goes_away_in_the_end() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.arena.still_the_waves();
    let broken = |a: &mut Adventure, name: &'static str| {
        let i = named(a, name)[0];
        for _ in 0..180 * 20 {
            if is_there(a, name) && !a.arena.is_sheltered(i) {
                a.arena.break_part(i);
                step(a, 1);
                return;
            }
            step(a, 1);
        }
        panic!("{name} is never bare");
    };
    for name in ["the one who leads", "the one who loads", "left wheel", "right wheel"] {
        assert!(!a.arena.boss().unwrap().is_beaten());
        broken(&mut a, name);
    }
    step(&mut a, 200);
    assert!(is_there(&a, "man") && !is_there(&a, "cart"), "on foot");
    broken(&mut a, "light");
    step(&mut a, 2);
    assert!(a.arena.boss().unwrap().is_beaten());
    assert!(is_there(&a, "man"), "one does not break him");
    step(&mut a, 180 * 6);
    assert!(!is_there(&a, "man"), "he goes on his way");
}

/// Whoever falls before him rides with him next time, as long as one has not won.
#[test]
fn who_fell_here_is_remembered() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.arena.still_the_waves();
    assert_eq!(a.arena.who_fell_here(), None);
    let red = Input { fire: [false, true], ..Input::default() };
    (0..600).for_each(|_| drop(a.step(red)));
    while !a.arena.is_over() {
        a.arena.wound_player(1);
        a.step(red);
    }
    (0..600).for_each(|_| drop(a.step(Input::default())));
    assert_eq!(a.arena.who_fell_here(), Some(2));
    assert!(a.arena.boss().is_some_and(|b| !b.is_beaten()));
    assert!(is_there(&a, "cart") && !is_there(&a, "man"), "it all begins again");
}

/// Whoever leaves, at any moment, neither wins nor leaves a hole in the rock, and finds him as
/// far in his fight.
#[test]
fn leaving_him_wins_nothing_and_leaves_no_hole() {
    for gone in [&[][..], &["the one who leads", "the one who loads"], &["left wheel", "right wheel"]] {
        for after in [250, 520, 700, 950, 1200] {
            let (mut a, _) = facing_boss(2, LEVEL);
            a.arena.still_the_waves();
            let walkers = ["the one who leads", "the one who loads"].into_iter().filter(|_| !gone.is_empty());
            let names: std::collections::BTreeSet<_> = walkers.chain(gone.iter().copied()).collect();
            for name in names {
                let i = named(&a, name)[0];
                a.arena.break_part(i);
            }
            let start = (a.arena.player().x, a.arena.player().y);
            for _ in 0..after {
                stay(&mut a, start);
            }
            let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
            for _ in 0..600 {
                stay(&mut a, away);
            }
            assert!(!a.arena.boss().unwrap().is_beaten(), "won by leaving, {gone:?} gone, after {after}");
            // The room, and the rock all round it.
            let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let (w, h) = (a.arena.width(), a.arena.height());
            let all = (left.saturating_sub(60), top.saturating_sub(60), (right + 60).min(w), (bottom + 60).min(h));
            let standing = a.arena.structures().iter().filter(|s| !s.is_broken() && s.stops_waves());
            let mut stands = std::collections::HashSet::new();
            for s in standing.filter(|s| crate::structure::rects_overlap(s.bounds(), all)) {
                stands.extend(s.cells());
            }
            let mut cells = (all.0..all.2).flat_map(|x| (all.1..all.3).map(move |y| (x, y)));
            let wrong = cells.find(|c| a.arena.is_wall(c.0, c.1) != stands.contains(c));
            assert!(wrong.is_none(), "{gone:?} gone, after {after}: {wrong:?}");
            for _ in 0..1500 {
                stay(&mut a, start);
            }
            let on_foot = gone.len() == 2 && gone[0] == "left wheel";
            assert_eq!(is_there(&a, "man"), on_foot, "{gone:?} gone, after {after}");
        }
    }
}

/// Whoever is run over, or stands by where it stops, always has a way out.
#[test]
fn his_cart_shuts_nobody_in() {
    let (mut shut, mut longest) = (0, 0);
    for seed in 1..=6 {
        for (dx, dy) in [(0.5f32, 0.5f32), (0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9), (0.08, 0.92)] {
            let (mut a, _) = facing_boss(seed, LEVEL);
            a.arena.still_the_waves();
            let r = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let place = |low: usize, high: usize, share: f32| low as f32 + share * (high - low) as f32;
            // Once it is gone from where it slept.
            step(&mut a, 200);
            a.arena.move_player_to((place(r.0, r.2, dx), place(r.1, r.3, dy)));
            let mut now = 0;
            for t in 0..180 * 30 {
                a.arena.add_hull(1);
                a.step(Input::default());
                if t % 10 == 0 {
                    now = if super::kit::has_a_way(&a, 60) { 0 } else { now + 10 };
                    shut += usize::from(now > 0);
                    longest = longest.max(now);
                }
            }
        }
    }
    println!("shut in {shut} times, at most {longest} ticks");
    assert!(longest <= 90, "shut in for {longest} ticks");
}
