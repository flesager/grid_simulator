// SPDX-License-Identifier: GPL-3.0-or-later
//! The Claw Machine, level 11.

use super::*;

#[test]
fn the_claw_comes_down_every_time_whatever_its_pace_and_is_only_hurt_there() {
    for prongs in [true, false] {
        let (mut a, _) = facing_boss(2, 11);
        if !prongs {
            break_named(&mut a, &["left prong", "right prong", "front prong"]);
        }
        let at = (a.arena.player().x, a.arena.player().y);
        let part = named(&a, if prongs { "front prong" } else { "motor" })[0];
        let (mut landed, mut was) = (0, false);
        for _ in 0..180 * 30 {
            stay(&mut a, at);
            let aloft = a.arena.structures()[part].is_aloft();
            landed += (was && !aloft) as u32;
            was = aloft;
            let (x, y) = a.arena.structures()[part].center();
            assert!(!aloft || (a.arena.is_sheltered(part) && !a.arena.is_wall(x as usize, y as usize)));
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "in a wall");
        }
        assert!(landed >= 4, "prongs {prongs}: down {landed} times in 30 s");
    }
}

#[test]
fn whoever_is_under_the_claw_as_it_lands_is_hit_wherever_they_stand() {
    for k in 0..16 {
        let (mut a, _) = facing_boss(2, 11);
        let motor = named(&a, "motor")[0];
        // In the disc, near its edge, as it comes down.
        let (sin, cos) = (k as f32 * 0.39).sin_cos();
        let mut hit = false;
        for _ in 0..180 * 8 {
            let under = a.arena.strikes().first().map(|s| (s.zone.center(), s.progress(a.arena.tick())));
            if let Some(((x, y), _)) = under.filter(|u| u.1 > 0.98 && u.1 < 1.0) {
                let at = (x + 42.0 * cos, y + 42.0 * sin);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
            }
            hit |= a.step(Input::default()).0.hit;
            a.arena.add_hull(1);
            if hit && !a.arena.structures()[motor].is_aloft() {
                break;
            }
        }
        assert!(hit, "{k}");
    }
}
