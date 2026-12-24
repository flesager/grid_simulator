// SPDX-License-Identifier: GPL-3.0-or-later
//! The Murmuration, level 17.

use super::kit::has_a_way;
use super::*;
use crate::boss::{Act, Mood};

#[test]
fn the_birds_wound_only_once_their_shape_was_shown() {
    let mut hits = [0, 0];
    for seed in 1..4 {
        let (mut a, _) = facing_boss(seed, 17);
        for _ in 0..180 * 30 {
            // Among them, all the time.
            let ((x, y), p) = (middle_of(boss_box(&a)), *a.arena.player());
            let hit = a.step(Input { move_dir: (x - p.x, y - p.y), ..Input::default() }).0.hit;
            a.arena.add_hull(1);
            if let Mood::Fighting(Act::Kit(play)) = a.arena.boss().unwrap().mood {
                hits[[2, 5, 8].contains(&play.step) as usize] += hit as u32;
            }
        }
    }
    assert!(hits[0] == 0 && hits[1] > 3, "{} hits before, {} as they attack", hits[0], hits[1]);
}

#[test]
fn a_bird_that_breaks_wears_those_beside_it() {
    let (mut a, _) = facing_boss(3, 17);
    // In their ball.
    (0..300).for_each(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
    });
    let birds: Vec<usize> = a.arena.boss().unwrap().to_break().collect();
    let harm = |a: &Adventure| birds.iter().map(|&i| a.arena.structures()[i].damage()).collect::<Vec<_>>();
    let (before, red) = (harm(&a), birds[4]);
    assert_eq!(a.arena.structures()[red].color(), Some(SHOT_LEVELS[2]));
    a.arena.break_part(red);
    (0..60).for_each(|_| {
        a.step(Input::default());
    });
    let worn =
        harm(&a).iter().zip(&before).enumerate().filter(|(k, (now, was))| *k != 4 && *now > &(*was + 0.1)).count();
    assert!(worn >= 1, "none was worn");
}

#[test]
fn the_birds_stay_in_their_room_and_none_is_left_behind() {
    for seed in 1..11 {
        let (mut a, _) = facing_boss(seed, 17);
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        for t in 0..180 * 18u64 {
            let k = (t / 300) as usize % 4;
            let goal = [(room.0, room.1), (room.2, room.3), (room.0, room.3), (room.2, room.1)][k];
            let p = *a.arena.player();
            a.step(Input { move_dir: (goal.0 as f32 - p.x, goal.1 as f32 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            // One that breaks may take the last ones with it.
            if a.arena.boss().unwrap().is_beaten() {
                break;
            }
            // Fewer and fewer.
            if t % 700 == 699 {
                let next = a.arena.boss().unwrap().to_break().filter(|&i| !a.arena.structures()[i].is_broken()).nth(1);
                next.into_iter().for_each(|i| a.arena.break_part(i));
            }
            assert!(a.arena.astray() < 2.0, "seed {seed}, tick {t}: a bird {} cells from its place", a.arena.astray());
            let b = boss_box(&a);
            assert!(b.0 >= room.0 && b.1 >= room.1 && b.2 <= room.2 && b.3 <= room.3, "seed {seed}, tick {t}: {b:?}");
        }
    }
}

#[test]
fn the_birds_never_shut_anyone_in() {
    for seed in 1..7 {
        let (mut a, _) = facing_boss(seed, 17);
        a.step(Input::default());
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        a.arena.move_player_to((middle_of(room).0, middle_of(room).1 + 60.0));
        let mut shut_in = 0;
        for t in 0..180 * 40 {
            // In the middle, where the flock comes back to.
            let ((x, y), p) = (middle_of(room), *a.arena.player());
            let way = if (x - p.x).hypot(y - p.y) < 3.0 { (0.0, 0.0) } else { (x - p.x, y - p.y) };
            a.step(Input { move_dir: way, ..Input::default() });
            a.arena.add_hull(1);
            // Every fourth tick: is there a way 60 cells off, by steps of 3?
            if t % 4 > 0 {
                continue;
            }
            let out = has_a_way(&a, 60);
            shut_in = if out { 0 } else { shut_in + 4 };
            assert!(shut_in < 240, "seed {seed}, tick {t}: shut in for {shut_in} ticks");
        }
    }
}
