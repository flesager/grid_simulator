// SPDX-License-Identifier: GPL-3.0-or-later
//! Bakunawa.

use super::*;
use crate::boss::bakunawa;

/// Bakunawa awake, the player 95 cells from its moon.
fn before_bakunawa(seed: u64) -> (Adventure, (f32, f32)) {
    let (mut a, _) = facing_boss(seed, 16);
    a.step(Input::default());
    let last = named(&a, bakunawa::LAST_MOON)[0];
    let moon = a.arena.structures()[last].center();
    (a, moon)
}

fn empty_its_belly(a: &mut Adventure) {
    for moon in bakunawa::MOONS {
        let i = named(a, moon)[0];
        a.arena.break_part(i);
    }
    a.step(Input::default());
}

#[test]
fn the_ring_of_bakunawa_never_meets_the_rock_and_leaves_room_to_fly() {
    for seed in 0..40 {
        let (a, moon) = before_bakunawa(seed);
        let far = |i: usize| {
            let cells = a.arena.structures()[i].cells();
            cells.map(|(x, y)| (x as f32 + 0.5 - moon.0).hypot(y as f32 + 0.5 - moon.1)).collect::<Vec<_>>()
        };
        let parts: Vec<usize> = a.arena.boss().unwrap().every_part().collect();
        let ring = parts.iter().flat_map(|&i| far(i)).fold(0.0, f32::max);
        let others = (0..a.arena.structures().len()).filter(|i| !parts.contains(i));
        let rock = others.flat_map(far).fold(f32::MAX, f32::min);
        assert!(rock - ring > 2.0 * crate::arena::UNIT_RADIUS, "seed {seed}: ring {ring}, rock {rock}");
    }
}

#[test]
fn bakunawa_turns_all_the_way_round_its_moon() {
    let (mut a, moon) = before_bakunawa(1);
    let throat = named(&a, bakunawa::THROAT)[0];
    let mut seen = [false; 8];
    for _ in 0..180 * 20 {
        a.step(Input::default());
        a.arena.add_hull(1);
        let (x, y) = a.arena.structures()[throat].center();
        let angle = (y - moon.1).atan2(x - moon.0).rem_euclid(std::f32::consts::TAU);
        seen[(angle / std::f32::consts::TAU * 8.0) as usize % 8] = true;
    }
    assert_eq!(seen, [true; 8]);
}

#[test]
fn the_last_moon_is_whole_once_the_belly_of_bakunawa_is_empty() {
    let (mut a, _) = before_bakunawa(1);
    let full: Vec<usize> = bakunawa::FULL_MOON.iter().flat_map(|m| named(&a, m)).collect();
    assert!(full.iter().all(|&i| a.arena.structures()[i].is_broken()));
    empty_its_belly(&mut a);
    assert!(full.iter().all(|&i| !a.arena.structures()[i].is_broken()));
    assert!(named(&a, "body").iter().all(|&i| a.arena.structures()[i].is_broken()));
    assert!(!a.arena.boss().unwrap().is_beaten());
    // Dead, everything is as it was.
    a.come_back();
    assert!(full.iter().all(|&i| a.arena.structures()[i].is_broken()));
    assert!(bakunawa::MOONS.iter().all(|m| !a.arena.structures()[named(&a, m)[0]].is_broken()));
}

#[test]
fn a_crescent_of_bakunawa_always_flies_at_the_player_even_over_its_moon() {
    let (mut a, moon) = before_bakunawa(1);
    empty_its_belly(&mut a);
    let throat = named(&a, bakunawa::THROAT)[0];
    let (mut spat, mut aimed) = (0, 0);
    for _ in 0..180 * 25 {
        // Across the moon from its mouth.
        let (x, y) = a.arena.structures()[throat].center();
        let far = (moon.0 - x).hypot(moon.1 - y);
        let at = (moon.0 + (moon.0 - x) / far * 70.0, moon.1 + (moon.1 - y) / far * 70.0);
        if a.arena.fits(at.0, at.1) {
            a.arena.move_player_to(at);
        }
        let before = a.arena.projectiles().len();
        a.step(Input::default());
        a.arena.add_hull(1);
        if a.arena.projectiles().len() > before {
            spat += 1;
            let p = *a.arena.player();
            let at_player = |q: &&crate::arena::Projectile| {
                let ((dx, dy), (vx, vy)) = ((p.x - q.at.0, p.y - q.at.1), q.velocity);
                (dx * vx + dy * vy) / (dx.hypot(dy) * vx.hypot(vy)) > 0.95
            };
            aimed += a.arena.projectiles()[before..].iter().any(|q| at_player(&q)) as u32;
        }
    }
    assert!(spat >= 4 && aimed == spat, "{aimed} aimed out of {spat}");
}

#[test]
fn who_slips_inside_the_ring_of_bakunawa_is_spat_out() {
    let (mut a, moon) = before_bakunawa(2);
    let way = (0..32).map(|k| k as f32 * 0.2).find_map(|angle: f32| {
        let at = (moon.0 + 27.0 * angle.cos(), moon.1 + 27.0 * angle.sin());
        a.arena.fits(at.0, at.1).then_some(at)
    });
    a.arena.move_player_to(way.expect("room inside the ring"));
    let hull = a.arena.player().hull();
    a.step(Input::default());
    let p = *a.arena.player();
    assert!((p.x - moon.0).hypot(p.y - moon.1) > 60.0);
    assert!(p.hull() < hull);
}

#[test]
fn red_on_the_full_moon_beats_bakunawa_and_only_that() {
    for (cannon, seconds, beats) in [([false, true], 45, true), ([true, false], 15, false)] {
        let (mut a, _) = before_bakunawa(1);
        empty_its_belly(&mut a);
        let face = named(&a, bakunawa::FULL_MOON[1])[0];
        let throat = named(&a, bakunawa::THROAT)[0];
        let (x, y) = a.arena.structures()[face].center();
        let (dx, dy) = outward(a.arena.structures()[face].exchange().unwrap().face);
        let won = (0..180 * seconds).any(|_| {
            // The moon is a mirror: on one side when the head is on the other.
            let head = a.arena.structures()[throat].center();
            let side = if (head.0 - x) * -dy + (head.1 - y) * dx > 0.0 { -1.0 } else { 1.0 };
            let (out, aside) = (75.0, 45.0 * side);
            let at = (x + out * dx - aside * dy, y + out * dy + aside * dx);
            if a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            a.arena.add_hull(1);
            let p = *a.arena.player();
            a.step(Input { fire: cannon, aim: (x - p.x, y - p.y), ..Input::default() }).1.completed
        });
        assert_eq!(won, beats, "{cannon:?}");
    }
}

#[test]
fn standing_still_before_bakunawa_costs_dear() {
    for seed in 1..4 {
        let (mut a, _) = before_bakunawa(seed);
        let at = (a.arena.player().x, a.arena.player().y);
        let hits = (0..180 * 20).filter(|_| {
            a.arena.move_player_to(at);
            a.arena.add_hull(1);
            a.step(Input::default()).0.hit
        });
        let hits = hits.count();
        assert!(hits >= 3, "seed {seed}: {hits}");
    }
}
