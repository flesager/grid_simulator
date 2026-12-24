// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cracked Bell, level 1.

use super::*;

#[test]
fn the_bell_goes_from_one_end_of_its_room_to_the_other_and_tolls_there() {
    let (mut a, _) = facing_boss(3, 1);
    let at = |a: &Adventure| middle_of(a.arena.structures()[named(a, "body")[0]].bounds());
    let start = (a.arena.player().x, a.arena.player().y);
    let (mut tolls, mut places) = (0, Vec::new());
    for _ in 0..180 * 22 {
        let before = a.arena.projectiles().iter().filter(|p| p.is_waiting()).count();
        stay(&mut a, start);
        if a.arena.projectiles().iter().filter(|p| p.is_waiting()).count() > before {
            tolls += 1;
            places.push(at(&a));
        }
    }
    assert!(tolls >= 4, "{tolls}");
    let far = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1);
    assert!(places[1..].windows(2).all(|p| far(p[0], p[1]) > 60.0), "{places:?}");
}

#[test]
fn each_cannon_has_its_band_of_the_bell_and_one_alone_does_not_win() {
    for (fire, band, other) in [([true, false], "lip", "shoulder"), ([false, true], "shoulder", "lip")] {
        let (mut a, _) = facing_boss(3, 1);
        for _ in 0..180 * 40 {
            let (x, y) = a.arena.structures()[named(&a, band)[0]].center();
            let p = *a.arena.player();
            a.step(Input { fire, aim: (x - p.x, y - p.y), ..Input::default() });
            a.arena.add_hull(1);
        }
        let damage = |name| a.arena.structures()[named(&a, name)[0]].damage();
        assert!(!a.arena.boss().unwrap().is_beaten());
        assert!(damage(band) > 2.0 * damage(other), "{band}: {}, {other}: {}", damage(band), damage(other));
    }
}

#[test]
fn the_first_boss_can_be_beaten_by_who_takes_their_time() {
    // 0.6 s to react: a beginner.
    let fights: Vec<_> = (1..7).map(|seed| trial::fight_with(seed, 1, 90, 108)).collect();
    let won = fights.iter().filter(|f| f.is_won_at_once()).count();
    assert!(won >= 5, "{won} of 6: {fights:?}");
}
