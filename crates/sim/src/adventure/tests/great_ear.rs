// SPDX-License-Identifier: GPL-3.0-or-later
//! The Great Ear.

use super::*;
use crate::boss::great_ear;

/// The exchangers of the boss's room, by number.
fn exchangers_of_the_lair(a: &Adventure) -> Vec<usize> {
    let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    let inside =
        |(x, y): (f32, f32)| (end.0 as f32..end.2 as f32).contains(&x) && (end.1 as f32..end.3 as f32).contains(&y);
    let all = a.arena.structures().iter().enumerate();
    all.filter(|(_, s)| s.exchange().is_some() && inside(s.center())).map(|(i, _)| i).collect()
}

#[test]
fn the_room_of_the_great_ear_has_its_two_exchangers() {
    for seed in 0..60 {
        let a = Adventure::new(seed, 14);
        let there = exchangers_of_the_lair(&a);
        assert_eq!(there.len(), 2, "seed {seed}");
        for i in there {
            let e = a.arena.structures()[i].exchange().unwrap();
            assert_eq!((e.input, e.output), (SHOT_LEVELS[2], VIOLET));
        }
    }
}

/// The Great Ear awake, the player 80 cells before its heart.
fn before_the_great_ear(seed: u64) -> Adventure {
    let (mut a, _) = facing_boss(seed, 14);
    a.step(Input::default());
    let at = before_the_core(&a, 84.0, 0.0);
    assert!(a.arena.fits(at.0, at.1));
    a.arena.move_player_to(at);
    a
}

#[test]
fn the_great_ear_strikes_where_a_shot_was_fired_from() {
    for moves in [false, true] {
        let mut a = before_the_great_ear(1);
        let from = (a.arena.player().x, a.arena.player().y);
        a.step(Input { fire: [true, false], ..Input::default() });
        let called: Vec<_> = a.arena.strikes().iter().map(|s| s.zone.center()).collect();
        assert_eq!(called.len(), 1);
        // From the head that fired.
        assert!((called[0].0 - from.0).hypot(called[0].1 - from.1) < 8.0);
        let (ox, oy) = outward(a.arena.boss().unwrap().facing());
        let mut hit = false;
        for _ in 0..200 {
            let move_dir = if moves { (oy, ox) } else { (0.0, 0.0) };
            hit |= a.step(Input { move_dir, ..Input::default() }).0.hit;
        }
        assert_eq!(hit, !moves, "moving: {moves}");
    }
}

#[test]
fn going_round_the_great_ear_without_a_thought_is_no_shelter() {
    // Blue held, round and round at full speed: hit all the same.
    let mut hits = 0;
    for seed in 1..4 {
        let mut a = before_the_great_ear(seed);
        for _ in 0..180 * 15 {
            let (c, p) = (before_the_core(&a, 0.0, 0.0), a.arena.player());
            let (dx, dy) = (p.x - c.0, p.y - c.1);
            let far = dx.hypot(dy).max(1.0);
            // Along the circle, and back to it.
            let back = (84.0 - far) * 0.05;
            let move_dir = (-dy / far + dx / far * back, dx / far + dy / far * back);
            hits += a.step(Input { move_dir, fire: [true, false], aim: (-dx, -dy), ..Input::default() }).0.hit as u32;
            a.arena.add_hull(1);
        }
    }
    assert!(hits >= 6, "{hits} hits in 45 seconds");
}

#[test]
fn a_sensor_broken_makes_the_great_ear_deaf_to_its_color() {
    for (k, fire) in [(0, [true, false]), (1, [true, true]), (2, [false, true])] {
        for deaf in [false, true] {
            let mut a = before_the_great_ear(1);
            if deaf {
                a.arena.break_part(named(&a, great_ear::SENSORS[k])[0]);
            }
            a.step(Input { fire, ..Input::default() });
            assert_eq!(a.arena.strikes().is_empty(), deaf, "color {k}, deaf: {deaf}");
            // Held, for under four seconds: the same, but for the first
            // shot of one cannon alone.
            for _ in 0..180 * 3 {
                a.step(Input { fire, ..Input::default() });
                a.arena.add_hull(1);
            }
            assert_eq!(a.arena.strikes().is_empty(), deaf, "color {k} held, deaf: {deaf}");
            a.come_back();
            assert!(a.arena.strikes().is_empty(), "struck after coming back");
        }
    }
}

#[test]
fn the_great_ear_turns_to_a_noise_and_not_to_who_keeps_silent() {
    for fire in [false, true] {
        let mut a = before_the_great_ear(1);
        let facing = a.arena.boss().unwrap().facing();
        let behind = before_the_core(&a, -80.0, 0.0);
        assert!(a.arena.fits(behind.0, behind.1));
        a.arena.move_player_to(behind);
        // Under four seconds: then it would find them anyway.
        for _ in 0..180 * 3 {
            a.step(Input { fire: [fire, false], ..Input::default() });
            a.arena.add_hull(1);
            a.arena.move_player_to(behind);
        }
        assert_eq!(a.arena.boss().unwrap().facing() != facing, fire, "fired: {fire}");
        assert!(fire || a.arena.strikes().is_empty());
    }
}

#[test]
fn violet_from_an_exchanger_reaches_the_heart_of_the_great_ear() {
    for seed in 0..6 {
        let mut a = before_the_great_ear(seed);
        for s in great_ear::SENSORS {
            a.arena.break_part(named(&a, s)[0]);
        }
        a.step(Input::default());
        let heart = named(&a, great_ear::COCHLEA)[0];
        for e in exchangers_of_the_lair(&a) {
            let before = a.arena.structures()[heart].damage();
            let (face, (x, y)) = (a.arena.structures()[e].exchange().unwrap().face, a.arena.structures()[e].center());
            let (ox, oy) = outward(face);
            let at = (x + ox * 40.0, y + oy * 40.0);
            assert!(a.arena.fits(at.0, at.1), "seed {seed}: no room before the exchanger");
            // Red held on it, for five seconds.
            for _ in 0..180 * 5 {
                a.arena.move_player_to(at);
                a.step(Input { fire: [false, true], aim: (-ox, -oy), ..Input::default() });
                a.arena.add_hull(1);
            }
            let hurt = a.arena.structures()[heart].damage() - before;
            assert!(hurt > 0.08, "seed {seed}, from the {face:?}: {hurt}");
        }
    }
}
