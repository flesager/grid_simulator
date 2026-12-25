// SPDX-License-Identifier: GPL-3.0-or-later
//! The Birdcage, level 21.

use super::*;

const LEVEL: u32 = 21;

fn cage(a: &Adventure) -> ((f32, f32), f32) {
    a.arena.boss_body(0).expect("a cage")
}

#[test]
fn the_bird_goes_where_its_cage_goes_and_stays_upright() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let bird = named(&a, "bird")[0];
    let size = |a: &Adventure| {
        let b = a.arena.structures()[bird].bounds();
        (b.2 - b.0, b.3 - b.1)
    };
    let (first, tall) = (cage(&a).0, size(&a));
    assert!(tall.1 > tall.0);
    let (mut farthest, mut last, mut still, mut quarters) = (0.0f32, 0.0, 0, 0);
    for _ in 0..180 * 12 {
        stay(&mut a, start);
        let ((x, y), angle) = cage(&a);
        let (bx, by) = a.arena.structures()[bird].center();
        assert!((bx - x).hypot(by - y) < 6.0, "the bird at {:?}, its cage at {:?}", (bx, by), (x, y));
        assert_eq!(size(&a), tall);
        farthest = farthest.max((x - first.0).hypot(y - first.1));
        still = if angle == last { still + 1 } else { 0 };
        last = angle;
        if still == 60 {
            let off = angle.to_degrees() % 90.0;
            assert!(!(1.0..=89.0).contains(&off), "it stops at {} degrees", angle.to_degrees());
            quarters += 1;
        }
    }
    assert!(farthest > 25.0, "it swings: {farthest}");
    assert!(quarters >= 2, "it turns");
}

/// Its lesson: from the same distance, held for as long, green gets to it by its wide side, and
/// hardly by the fine one.
#[test]
fn green_goes_through_the_wide_side_only() {
    let harm = |aside: (f32, f32)| {
        let (mut a, _) = facing_boss(3, LEVEL);
        let bird = named(&a, "bird")[0];
        // Once it fights, and before it turns.
        for t in 0..560 {
            let (x, y) = cage(&a).0;
            a.arena.move_player_to((x + aside.0, y + aside.1));
            a.arena.add_hull(1);
            a.step(Input { fire: [t > 190; 2], aim: (-aside.0, -aside.1), ..Input::default() });
        }
        a.arena.structures()[bird].damage()
    };
    let (wide, fine) = (harm((95.0, 0.0)), harm((0.0, 95.0)));
    println!("green by the wide side: {wide}, by the fine one: {fine}");
    assert!(wide > 4.0 * fine, "{wide}, {fine}");
}

#[test]
fn a_hinge_takes_the_bars_of_its_corner_with_it() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let bars = |a: &Adventure| {
        let up = |i: &usize| !a.arena.structures()[*i].is_broken();
        named(a, "bars").iter().filter(|i| up(i)).count()
    };
    let before = bars(&a);
    let hinge = named(&a, "first hinge")[0];
    a.arena.break_part(hinge);
    a.step(Input::default());
    assert_eq!((before, bars(&a)), (4, 3));
}

#[test]
fn whoever_flies_in_is_pecked() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let (x, y) = cage(&a).0;
    a.arena.move_player_to((x + 36.0, y));
    let hit = (0..180).any(|_| a.step(Input::default()).0.hit);
    assert!(hit);
}
