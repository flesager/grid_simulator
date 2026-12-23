// SPDX-License-Identifier: GPL-3.0-or-later
//! Humbaba.

use super::*;
use crate::boss::humbaba;

/// Humbaba awake, the player before him.
fn before_humbaba(seed: u64) -> Adventure {
    let (mut a, _) = facing_boss(seed, 18);
    a.step(Input::default());
    a
}

#[test]
fn the_radiances_of_humbaba_light_up_a_pair_at_a_time() {
    let mut a = before_humbaba(1);
    let lit = |a: &Adventure| -> Vec<usize> {
        let boss = a.arena.boss().unwrap();
        boss.parts(Role::Limb).chain(boss.parts(Role::Core)).filter(|&i| !a.arena.is_sheltered(i)).collect()
    };
    for pair in humbaba::PAIRS {
        assert_eq!(lit(&a), pair.iter().flat_map(|n| named(&a, n)).collect::<Vec<_>>(), "{pair:?}");
        // The other one stays lit while it is alone.
        break_named(&mut a, &pair[..1]);
        assert!(lit(&a).contains(&named(&a, pair[1])[0]));
        break_named(&mut a, &pair[1..]);
    }
    assert_eq!(lit(&a), named(&a, humbaba::CROWN));
    // Then nothing, but while he roars.
    break_named(&mut a, &[humbaba::CROWN]);
    let mouth = named(&a, humbaba::MOUTH)[0];
    let (mut open, mut shut) = (0, 0);
    for _ in 0..180 * 20 {
        a.step(Input::default());
        a.arena.add_hull(1);
        let roars = named(&a, humbaba::JAW).iter().all(|&i| a.arena.structures()[i].is_broken());
        assert_eq!(!a.arena.is_sheltered(mouth), roars);
        if roars { open += 1 } else { shut += 1 }
    }
    assert!(open > 180 * 4 && shut > 180 * 4, "open {open}, shut {shut}");
}

#[test]
fn a_trunk_falls_where_the_ground_showed_it_never_on_the_player() {
    for (trunk, radiance) in humbaba::TRUNKS {
        let mut a = before_humbaba(1);
        let i = named(&a, trunk)[0];
        assert!(a.arena.structures()[i].is_broken());
        let under = a.arena.structures()[i].center();
        break_named(&mut a, &[radiance]);
        a.arena.move_player_to(under);
        let mut hits = 0;
        for _ in 0..180 * 6 {
            hits += a.step(Input::default()).0.hit as u32;
            a.arena.add_hull(1);
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "{trunk}: in a wall");
        }
        assert!(hits > 0, "{trunk}");
        assert!(!a.arena.structures()[i].is_broken(), "{trunk}");
        a.come_back();
        assert!(a.arena.structures()[i].is_broken(), "{trunk}");
    }
}

#[test]
fn one_can_fly_to_every_trunk_of_humbaba() {
    for seed in 0..40 {
        let mut a = before_humbaba(seed);
        humbaba::PAIRS.iter().for_each(|pair| break_named(&mut a, pair));
        break_named(&mut a, &[humbaba::CROWN]);
        // Before the last trunk while they all fall.
        let before = |a: &Adventure, trunk: &'static str| {
            let s = &a.arena.structures()[named(a, trunk)[0]];
            let ((x, y), (ox, oy)) = (s.center(), outward(s.exchange().unwrap().face));
            (x + 26.0 * ox, y + 26.0 * oy)
        };
        for _ in 0..180 * 3 {
            let at = before(&a, humbaba::TRUNKS[2].0);
            a.arena.move_player_to(at);
            a.step(Input::default());
            a.arena.add_hull(1);
        }
        let places = places_from_the_door(&a);
        for (trunk, _) in humbaba::TRUNKS {
            let i = named(&a, trunk)[0];
            assert!(!a.arena.structures()[i].is_broken(), "seed {seed}: no {trunk}");
            let before = before(&a, trunk);
            let there = places.iter().any(|p| (p.0 - before.0).hypot(p.1 - before.1) < 3.0);
            assert!(there, "seed {seed}: no way to the {trunk}");
        }
    }
}

#[test]
fn the_jaw_of_humbaba_never_shuts_on_the_player() {
    let mut a = before_humbaba(1);
    let jaw = named(&a, humbaba::JAW)[0];
    let mut bitten = 0;
    for _ in 0..180 * 25 {
        // In his mouth as soon as it opens.
        let s = &a.arena.structures()[jaw];
        let (x, y) = s.center();
        if s.is_broken() && a.arena.fits(x, y) {
            a.arena.move_player_to((x, y));
        }
        bitten += a.step(Input::default()).0.hit as u32;
        a.arena.add_hull(1);
        let p = *a.arena.player();
        assert!(a.arena.fits(p.x, p.y), "in a wall");
    }
    assert!(bitten > 2, "{bitten}");
}

#[test]
fn violet_from_the_trunks_beats_humbaba_and_nothing_else_does() {
    for (cannon, seconds, beats) in [([false, true], 60, true), ([true, false], 15, false)] {
        let mut a = before_humbaba(1);
        humbaba::PAIRS.iter().for_each(|pair| break_named(&mut a, pair));
        let won = (0..180 * seconds).any(|_| {
            let crown = named(&a, humbaba::CROWN)[0];
            let last = a.arena.structures()[crown].is_broken();
            let (trunk, target) = if last { (2, humbaba::MOUTH) } else { (1, humbaba::CROWN) };
            let trunk = &a.arena.structures()[named(&a, humbaba::TRUNKS[trunk].0)[0]];
            let target = a.arena.structures()[named(&a, target)[0]].center();
            // Where the trunk is a mirror from the player to it.
            let (x, y) = trunk.center();
            let (ox, oy) = outward(trunk.exchange().unwrap().face);
            let (far, aside) = ((target.0 - x) * ox + (target.1 - y) * oy, (target.0 - x) * -oy + (target.1 - y) * ox);
            let (out, back) = (28.0, -aside * 28.0 / far);
            let at = (x + out * ox - back * oy, y + out * oy + back * ox);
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
fn standing_still_before_humbaba_costs_dear() {
    for seed in 1..4 {
        let mut a = before_humbaba(seed);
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
