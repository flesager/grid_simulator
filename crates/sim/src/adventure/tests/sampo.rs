// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sampo.

use super::*;
use crate::boss::{self, Mood, sampo};

/// The stone of the Sampo that grinds, by its number, if any.
fn grinding(a: &Adventure) -> Option<usize> {
    match a.arena.boss().unwrap().mood() {
        Mood::Fighting(boss::Act::Sampo(sampo::Act::Grinding { stone, .. })) => Some(stone),
        _ => None,
    }
}

#[test]
fn a_millstone_is_only_hurt_while_it_grinds() {
    let (mut a, _) = facing_boss(1, 12);
    let stones = sampo::STONES.map(|s| named(&a, s)[0]);
    let hurt = |a: &Adventure| stones.map(|i| a.arena.structures()[i].damage());
    let mut before = hurt(&a);
    let mut ground = std::collections::BTreeSet::new();
    for t in 0..180 * 24 {
        // Beside each in turn, whichever grinds, with the color that breaks it.
        let aimed = (t / 200) % 3;
        let (x, y) = a.arena.structures()[stones[aimed]].center();
        let far = middle_of(a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds);
        let (dx, dy) = (x - far.0, y - far.1);
        let at = (x + dx * 0.9, y + dy * 0.9);
        if a.arena.fits(at.0, at.1) {
            a.arena.move_player_to(at);
        }
        let was = grinding(&a);
        let p = a.arena.player();
        let input = Input { fire: [aimed != 2, aimed != 0], aim: (x - p.x, y - p.y), ..Input::default() };
        a.step(input);
        a.arena.add_hull(1);
        let now = hurt(&a);
        for k in (0..3).filter(|&k| now[k] > before[k]) {
            assert!(was == Some(k) || grinding(&a) == Some(k), "tick {t}: stone {k} hurt while {was:?} grinds");
            ground.insert(k);
        }
        before = now;
    }
    assert_eq!(ground.len(), 3, "each takes its turn: {ground:?}");
}

#[test]
fn what_the_mill_throws_gets_clear_of_it() {
    // One stone left, the player here and there: what is thrown is still
    // there once it has gone a little way.
    for last in 0..3 {
        let (mut a, _) = facing_boss(1, 12);
        a.step(Input::default());
        let end = middle_of(a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds);
        for k in (0..3).filter(|&k| k != last) {
            let stone = named(&a, sampo::STONES[k])[0];
            a.arena.break_part(stone);
        }
        let (mut thrown, mut lost) = (0, 0);
        let mut before: Vec<crate::arena::Projectile> = Vec::new();
        for t in 0..180 * 14 {
            if t % 300 == 0 {
                let angle = t as f32 * 0.37;
                let at = (end.0 + 92.0 * angle.cos(), end.1 + 92.0 * angle.sin());
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
            }
            a.step(Input::default());
            a.arena.add_hull(1);
            let now = a.arena.projectiles().to_vec();
            let p = a.arena.player();
            // Those that had just left, and are not there any more: but for
            // what struck the player.
            for old in before.iter().filter(|o| (1..10).contains(&o.age())) {
                let (dx, dy) = old.velocity;
                let next = (old.at.0 + dx, old.at.1 + dy);
                let near = |at: (f32, f32), far: f32| (at.0 - next.0).hypot(at.1 - next.1) < far;
                let goes_on = now.iter().any(|n| n.age() == old.age() + 1 && near(n.at, 1.0));
                lost += (!goes_on && !near((p.x, p.y), 14.0)) as u32;
            }
            thrown += now.iter().filter(|n| n.age() == 1).count() as u32;
            before = now;
        }
        assert!(thrown > 15 && lost * 20 < thrown, "stone {last}: {lost} of {thrown} lost at once");
    }
}

#[test]
fn the_last_millstone_never_stops_and_the_mill_falls_with_it() {
    let (mut a, _) = facing_boss(1, 12);
    let at = (a.arena.player().x, a.arena.player().y);
    a.step(Input::default());
    let stones = sampo::STONES.map(|s| named(&a, s)[0]);
    a.arena.break_part(stones[0]);
    a.arena.break_part(stones[2]);
    let mut idle = 0;
    for _ in 0..180 * 20 {
        stay(&mut a, at);
        idle += (grinding(&a) != Some(1)) as u32;
    }
    assert!(idle < 400, "{idle} ticks without grinding");
    assert!(!a.arena.boss().unwrap().is_beaten());
    a.arena.break_part(stones[1]);
    assert!(a.step(Input::default()).1.completed);
    assert!(a.arena.boss().unwrap().every_part().all(|i| a.arena.structures()[i].is_broken()));
}
