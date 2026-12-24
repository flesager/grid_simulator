// SPDX-License-Identifier: GPL-3.0-or-later
//! The Night Train, level 5.

use super::*;
use crate::boss::{Act, Mood};

#[test]
fn only_the_last_carriage_of_the_train_can_be_broken_then_the_engine_runs_backward() {
    let (mut a, _) = facing_boss(3, 5);
    a.step(Input::default());
    let order = ["tail", "second carriage", "third carriage", "firebox"].map(|name| named(&a, name)[0]);
    let engine = named(&a, "engine")[0];
    for (k, &last) in order.iter().enumerate() {
        let mut open = [false; 4];
        let (mut first, mut firebox_first) = (true, 0);
        for _ in 0..180 * 8 {
            let was = a.arena.structures()[engine].center();
            a.step(Input::default());
            a.arena.add_hull(1);
            (0..4).for_each(|i| open[i] |= !a.arena.is_sheltered(order[i]));
            let ((x, y), (fx, fy)) = (a.arena.structures()[engine].center(), a.arena.structures()[order[3]].center());
            let way = (x - was.0, y - was.1);
            if way.0.hypot(way.1) > 0.1 && !std::mem::take(&mut first) {
                firebox_first += if way.0 * (fx - x) + way.1 * (fy - y) > 0.0 { 1 } else { -1 };
            }
        }
        assert_eq!(open, std::array::from_fn(|i| i == k), "{k} gone");
        assert_eq!(firebox_first > 0, k == 3, "{k} gone: which end goes first");
        if k < 3 {
            a.arena.break_part(last);
        }
    }
}

#[test]
fn the_train_never_stops_but_in_a_station_nor_touches_a_wall() {
    for seed in 1..6 {
        let (mut a, _) = facing_boss(seed, 5);
        a.step(Input::default());
        let engine = named(&a, "engine")[0];
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let (mut still, mut longest) = (0, 0);
        for t in 0..180 * 60 {
            // Here and there in the room, for the rails to go everywhere.
            let k = (t / 400) as usize % 4;
            let goal = [
                (room.0 + 10, room.1 + 10),
                (room.2 - 10, room.1 + 10),
                (room.2 - 10, room.3 - 10),
                (room.0 + 10, room.3 - 10),
            ][k];
            let p = *a.arena.player();
            let was = a.arena.structures()[engine].position();
            a.step(Input { move_dir: (goal.0 as f32 - p.x, goal.1 as f32 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            still = if a.arena.structures()[engine].position() == was { still + 1 } else { 0 };
            longest = longest.max(still);
            let b = boss_box(&a);
            assert!(b.0 >= room.0 && b.1 >= room.1 && b.2 <= room.2 && b.3 <= room.3, "seed {seed}, tick {t}: {b:?}");
        }
        assert!(longest < 640, "seed {seed}: still for {longest} ticks");
    }
}

#[test]
fn someone_the_train_holds_on_all_sides_is_spat_out() {
    for part in ["engine", "third carriage", "second carriage", "tail"] {
        let (mut a, _) = facing_boss(3, 5);
        while a.arena.rails_ahead().is_empty() {
            a.step(Input::default());
        }
        // Deeper than any push goes: in the middle of it.
        let i = named(&a, part)[0];
        let ((x, y), was) = (a.arena.structures()[i].center(), a.arena.structures()[i].position());
        a.arena.move_player_to((x, y));
        for _ in 0..12 {
            a.step(Input::default());
        }
        let p = *a.arena.player();
        assert!(a.arena.fits(p.x, p.y), "{part}: still in it");
        assert_ne!(a.arena.structures()[i].position(), was, "{part}: the train is held");
    }
}

#[test]
fn nobody_holds_the_train_nor_is_held_between_two_carriages() {
    for seed in 1..13 {
        let (mut a, _) = facing_boss(seed, 5);
        a.step(Input::default());
        let (engine, carriage) = (named(&a, "engine")[0], named(&a, "third carriage")[0]);
        let (mut still, mut hits) = (0, Vec::new());
        for t in 0..180 * 60 {
            // In the hollow behind the engine, on the side they are on, whatever it costs.
            let (p, st) = (*a.arena.player(), a.arena.structures());
            let ((ex, ey), (cx, cy)) = (st[engine].center(), st[carriage].center());
            let (mx, my) = ((ex + cx) / 2.0, (ey + cy) / 2.0);
            let (dx, dy) = (p.x - mx, p.y - my);
            let far = dx.hypot(dy).max(1.0);
            let goal = (mx + 14.0 * dx / far, my + 14.0 * dy / far);
            let was = st[engine].position();
            let hit = a.step(Input { move_dir: (goal.0 - p.x, goal.1 - p.y), ..Input::default() }).0.hit;
            a.arena.add_hull(1);
            if hit {
                hits.push(t);
            }
            let runs = matches!(a.arena.boss().unwrap().mood, Mood::Fighting(Act::Kit(play)) if play.step == 0);
            still = if runs && a.arena.structures()[engine].position() == was { still + 1 } else { 0 };
            assert!(still < 60, "seed {seed}, tick {t}: the train is held");
            let lately = hits.iter().filter(|&&h| h + 180 * 8 > t).count();
            assert!(lately < 5, "seed {seed}, tick {t}: hit {lately} times in 8 s");
        }
    }
}
