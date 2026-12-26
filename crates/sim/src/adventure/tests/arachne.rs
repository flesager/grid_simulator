// SPDX-License-Identifier: GPL-3.0-or-later
//! Arachne, level 29.

use super::*;

const LEVEL: u32 = 29;

fn break_under(a: &mut Adventure, count: usize) {
    let at = a.arena.boss_body(0).unwrap().0;
    let under: Vec<usize> = a.arena.knots_round(at).filter(|k| k.broke_at.is_none()).map(|k| k.body).collect();
    under.into_iter().take(count).for_each(|i| a.arena.break_part(i));
}

/// Whether her belly is bare.
fn lies(a: &Adventure) -> bool {
    !a.arena.is_sheltered(named(a, "belly")[0])
}

#[test]
fn two_knots_gone_under_her_and_she_falls_on_her_back_then_gets_up_as_she_was() {
    for seed in 1..=4 {
        let (mut a, _) = facing_boss(seed, LEVEL);
        a.arena.still_the_waves();
        assert_eq!(a.arena.net().0.len(), 12);
        (0..200).for_each(|_| drop(a.step(Input::default())));
        let area = |a: &Adventure| {
            let parts = a.arena.boss().unwrap().every_part().map(|i| a.arena.structures()[i].cells().count());
            parts.collect::<Vec<_>>()
        };
        let (standing, place) = (area(&a), a.arena.boss_body(0).unwrap().0);
        assert_eq!(a.arena.knots_round(place).count(), 4, "seed {seed}: she stands on four");
        break_under(&mut a, 1);
        a.step(Input::default());
        assert!(!lies(&a), "one is not enough");
        break_under(&mut a, 1);
        (0..3).for_each(|_| drop(a.step(Input::default())));
        assert!(lies(&a) && area(&a) != standing, "seed {seed}");
        let now = a.arena.boss_body(0).unwrap().0;
        assert!((now.0 - place.0).hypot(now.1 - place.1) < 1.5, "in the same place: {place:?}, {now:?}");
        let belly = named(&a, "belly")[0];
        a.arena.wound_structure(belly, 0.3);
        (0..640).for_each(|_| drop(a.step(Input::default())));
        assert!(!lies(&a));
        (0..90).for_each(|_| drop(a.step(Input::default())));
        // The same as before, to a cell here and there.
        let again: Vec<_> = area(&a).iter().zip(&standing).map(|(a, b)| a.abs_diff(*b)).collect();
        assert!(again.iter().all(|&d| d < 40), "{again:?}");
        assert!((a.arena.structures()[belly].damage() - 0.3).abs() < 0.01, "what she lost is lost");
        assert_eq!(a.arena.knots_gone_under(), 0, "she holds on to her knots again");
    }
}

#[test]
fn she_goes_from_mesh_to_mesh_and_mends_her_net() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.arena.still_the_waves();
    let first = a.arena.net().0[0].body;
    a.arena.break_part(first);
    let mut places = std::collections::BTreeSet::new();
    let mut mended = None;
    for t in 0..180 * 40 {
        a.arena.add_hull(1);
        a.step(Input::default());
        if t % 200 == 0 && !a.arena.boss().unwrap().every_part().any(|i| a.arena.structures()[i].is_aloft()) {
            let ((x, y), _) = a.arena.boss_body(0).unwrap();
            let four = a.arena.knots_round((x, y)).count();
            assert_eq!(four, 4, "she stands on four at {x}, {y}");
            places.insert((x as i32 / 20, y as i32 / 20));
        }
        if mended.is_none() && !a.arena.structures()[first].is_broken() {
            mended = Some(t);
        }
    }
    println!("{} meshes, mended after {mended:?}", places.len());
    assert!(places.len() >= 2 && mended.is_some_and(|t| t > 180 * 10));
}
