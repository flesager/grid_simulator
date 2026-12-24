// SPDX-License-Identifier: GPL-3.0-or-later
//! Talos, level 15.

use super::*;

#[test]
fn talos_always_has_a_foot_on_the_ground_and_drags_the_drained_one() {
    let (mut a, _) = facing_boss(3, 15);
    a.step(Input::default());
    let feet = ["left foot", "right foot"].map(|foot| named(&a, foot)[0]);
    let mut steps = [0, 0];
    let mut were = [false; 2];
    for t in 0..180 * 40 {
        if t == 180 * 20 {
            break_named(&mut a, &["left plate", "right plate"]);
            a.step(Input::default());
            break_named(&mut a, &["left vein"]);
        }
        let round = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][(t / 200) % 4];
        a.step(Input { move_dir: round, ..Input::default() });
        a.arena.add_hull(1);
        let aloft = feet.map(|foot| a.arena.structures()[foot].is_aloft());
        assert!(aloft != [true, true], "tick {t}: no foot on the ground");
        // The one in the air as its vein broke comes down first.
        assert!(t < 180 * 24 || !aloft[0], "tick {t}: the drained foot rises");
        (0..2).for_each(|k| steps[k] += (were[k] && !aloft[k]) as u32);
        were = aloft;
    }
    assert!(steps[0] >= 2 && steps[1] >= 5, "{steps:?} steps");
}

#[test]
fn the_feet_of_talos_go_home_once_and_stay_there() {
    let (mut a, _) = facing_boss(3, 15);
    let feet = ["left foot", "right foot"].map(|foot| named(&a, foot)[0]);
    let places = |a: &Adventure| feet.map(|foot| a.arena.structures()[foot].bounds());
    let home = places(&a);
    (0..180 * 12).for_each(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
    });
    assert_ne!(places(&a), home, "he walked");
    let away = a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds;
    a.arena.move_player_to(middle_of(away));
    for t in 0..360 {
        a.step(Input::default());
        let aloft = feet.iter().any(|&foot| a.arena.structures()[foot].is_aloft());
        assert!(t < 5 || (places(&a) == home && !aloft), "tick {t}: not home for good");
    }
}

#[test]
fn a_vein_of_talos_opens_as_soon_as_its_own_plate_is_gone() {
    let (mut a, _) = facing_boss(3, 15);
    a.step(Input::default());
    let veins = ["left vein", "right vein"].map(|vein| named(&a, vein)[0]);
    break_named(&mut a, &["left plate"]);
    let mut open = [false; 2];
    for _ in 0..180 * 12 {
        a.step(Input::default());
        a.arena.add_hull(1);
        (0..2).for_each(|k| open[k] |= !a.arena.is_sheltered(veins[k]));
    }
    assert_eq!(open, [true, false]);
}

#[test]
fn talos_leaves_the_way_behind_his_heel_even_round_his_drained_foot() {
    for seed in 1..5 {
        let (mut a, _) = facing_boss(seed, 15);
        a.step(Input::default());
        break_named(&mut a, &["left plate", "left vein"]);
        let foot = named(&a, "right foot")[0];
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let mut landed = 0;
        let mut was = false;
        for t in 0..180 * 40 {
            // To and fro across the room, along the walls too.
            let goal = [(room.0, room.1), (room.2, room.3), (room.0, room.3), (room.2, room.1)][(t / 500) % 4];
            let p = *a.arena.player();
            a.step(Input { move_dir: (goal.0 as f32 - p.x, goal.1 as f32 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            let s = &a.arena.structures()[foot];
            if was && !s.is_aloft() {
                landed += 1;
                let (x0, y0, x1, y1) = s.bounds();
                let least = (x0 - room.0).min(y0 - room.1).min(room.2 - x1).min(room.3 - y1);
                assert!(least >= 14, "seed {seed}, tick {t}: {least} cells left by a wall");
            }
            was = s.is_aloft();
        }
        assert!(landed > 5, "seed {seed}: {landed} landings");
    }
}
