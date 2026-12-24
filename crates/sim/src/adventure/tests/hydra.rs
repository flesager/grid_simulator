// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hydra of Lerna, level 9.

use super::kit::has_a_way;
use super::*;

#[test]
fn a_stump_left_open_grows_two_necks_and_one_closed_none() {
    let (mut a, _) = facing_boss(3, 9);
    // It has begun.
    (0..200).for_each(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
    });
    let standing = |a: &Adventure| {
        let names = ["left neck", "middle neck", "right neck", "fourth neck", "fifth neck"];
        names.map(|name| !a.arena.structures()[named(a, name)[0]].is_broken())
    };
    let stump = |a: &Adventure, name: &'static str| named(a, name)[0];
    assert_eq!(standing(&a), [true, true, true, false, false]);
    assert!(a.arena.is_sheltered(stump(&a, "left stump")), "under its neck");
    // Its head falls with it, and its stump is bare.
    break_named(&mut a, &["left neck"]);
    let wait = |a: &mut Adventure, ticks: u32| {
        (0..ticks).for_each(|_| {
            a.step(Input::default());
            a.arena.add_hull(1);
        })
    };
    wait(&mut a, 60);
    assert!(a.arena.structures()[named(&a, "left head")[0]].is_broken());
    assert!(!a.arena.is_sheltered(stump(&a, "left stump")));
    assert!(a.arena.is_sheltered(stump(&a, "middle stump")));
    // Six seconds, and two in its place.
    wait(&mut a, 180 * 5);
    assert_eq!(standing(&a).iter().filter(|s| **s).count(), 2);
    wait(&mut a, 180 * 2);
    assert_eq!(standing(&a).iter().filter(|s| **s).count(), 4);
    assert!(a.arena.is_sheltered(stump(&a, "left stump")));
    // The middle one, cut then closed: nothing more.
    break_named(&mut a, &["middle neck"]);
    wait(&mut a, 30);
    break_named(&mut a, &["middle stump"]);
    wait(&mut a, 180 * 8);
    assert_eq!(standing(&a).iter().filter(|s| **s).count(), 3);
    assert!(!a.arena.boss().unwrap().is_beaten());
}

#[test]
fn five_necks_leave_a_way_along_the_walls() {
    // Two of these rooms are low: 216 cells across the necks.
    for seed in [1, 2, 3, 5] {
        let (mut a, _) = facing_boss(seed, 9);
        (0..200).for_each(|_| {
            a.step(Input::default());
            a.arena.add_hull(1);
        });
        // One cut on each side, and left to grow.
        break_named(&mut a, &["left neck", "right neck"]);
        (0..1200).for_each(|_| {
            a.step(Input::default());
            a.arena.add_hull(1);
        });
        let standing = ["left neck", "middle neck", "right neck", "fourth neck", "fifth neck"];
        let standing = standing.iter().filter(|name| !a.arena.structures()[named(&a, name)[0]].is_broken()).count();
        assert_eq!(standing, 5, "seed {seed}");
        let trunk = a.arena.structures()[named(&a, "trunk")[0]].bounds();
        let facing = a.arena.boss().unwrap().facing();
        // Beside her trunk, on one side then on the other.
        for side in [-1.0, 1.0] {
            let (x, y) = middle_of(trunk);
            let at = if matches!(facing, Side::Top | Side::Bottom) {
                (x + side * ((trunk.2 - trunk.0) as f32 / 2.0 + 16.0), y)
            } else {
                (x, y + side * ((trunk.3 - trunk.1) as f32 / 2.0 + 16.0))
            };
            if !a.arena.fits(at.0, at.1) {
                continue;
            }
            a.arena.move_player_to(at);
            let mut shut_in = 0;
            for t in 0..180 * 20 {
                a.step(Input::default());
                a.arena.add_hull(1);
                if t % 6 == 0 {
                    shut_in = if has_a_way(&a, 120) { 0 } else { shut_in + 6 };
                    assert!(shut_in < 360, "seed {seed}, side {side}, tick {t}: shut in for {shut_in} ticks");
                }
            }
        }
    }
}

#[test]
fn nobody_is_held_among_the_roots_as_a_neck_grows() {
    for (seed, ahead, beside) in [1, 2, 4, 7]
        .into_iter()
        .flat_map(|s| [(18.0, 17.0), (26.0, 17.0), (18.0, -17.0), (26.0, -17.0), (12.0, 0.0)].map(|(a, b)| (s, a, b)))
    {
        let (mut a, out) = facing_boss(seed, 9);
        (0..200).for_each(|_| {
            a.step(Input::default());
            a.arena.add_hull(1);
        });
        break_named(&mut a, &["left neck", "middle neck", "right neck"]);
        let stump = a.arena.structures()[named(&a, "middle stump")[0]].center();
        let at = (stump.0 + (15.0 + ahead) * out.0 + beside * out.1, stump.1 + (15.0 + ahead) * out.1 + beside * out.0);
        // Among the stumps until they grow, whoever blows: then to get out, this way or that.
        let mut shut_in = 0;
        for t in 0..180 * 16u32 {
            if t == 700 && a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            let p = *a.arena.player();
            let to = |(x, y): (f32, f32)| (x - p.x, y - p.y);
            let way = if t < 1300 {
                to(at)
            } else {
                [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][(t / 90) as usize % 4]
            };
            a.step(Input { move_dir: way, ..Input::default() });
            a.arena.add_hull(1);
            if t % 6 == 0 && t > 700 {
                shut_in = if has_a_way(&a, 90) { 0 } else { shut_in + 6 };
                assert!(
                    shut_in < 540,
                    "seed {seed}, {ahead} ahead, {beside} beside, tick {t}: held for {shut_in} ticks"
                );
            }
        }
    }
}

#[test]
fn the_hydra_never_has_more_than_five_necks_and_shuts_nobody_in() {
    for seed in 1..5 {
        let (mut a, _) = facing_boss(seed, 9);
        a.step(Input::default());
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let mut shut_in = 0;
        for t in 0..180 * 40 {
            // All cut, whenever they stand: the worst way to fight her.
            if t % (180 * 9) == 0 {
                for name in ["left neck", "middle neck", "right neck", "fourth neck", "fifth neck"] {
                    let i = named(&a, name)[0];
                    if !a.arena.structures()[i].is_broken() {
                        a.arena.break_part(i);
                    }
                }
            }
            // Among the necks.
            let ((x, y), p) = (middle_of(boss_box(&a)), *a.arena.player());
            let k = (t / 240) as f32;
            let goal = (x + 60.0 * (k * 2.4).cos(), y + 60.0 * (k * 2.4).sin());
            a.step(Input { move_dir: (goal.0 - p.x, goal.1 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            let p = a.arena.player();
            assert!(p.x >= room.0 as f32 - 13.0 && p.x <= room.2 as f32 + 13.0, "seed {seed}, tick {t}: thrown out");
            if t % 6 > 0 {
                continue;
            }
            let out = has_a_way(&a, 72);
            shut_in = if out { 0 } else { shut_in + 6 };
            assert!(shut_in < 300, "seed {seed}, tick {t}: shut in for {shut_in} ticks at {}, {}", p.x, p.y);
        }
    }
}
