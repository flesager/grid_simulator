// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hut on Hen's Legs, level 19.

use super::*;
use crate::boss::{Act, Mood};

#[test]
fn one_can_go_round_the_hut_wherever_it_sits() {
    for seed in 1..4 {
        let (mut a, _) = facing_boss(seed, 19);
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        // Drawn into each corner in turn, then it sits there.
        for (k, corner) in [(end.0, end.1), (end.2, end.1), (end.0, end.3), (end.2, end.3)].into_iter().enumerate() {
            for _ in 0..180 * 6 {
                let p = *a.arena.player();
                let way = (corner.0 as f32 - p.x, corner.1 as f32 - p.y);
                a.step(Input { move_dir: way, ..Input::default() });
                a.arena.add_hull(1);
            }
            if k == 3 {
                break_named(&mut a, &["left leg", "right leg"]);
            }
            let (x0, y0, x1, y1) = boss_box(&a);
            let spare = [x0 - end.0, y0 - end.1, end.2 - x1, end.3 - y1];
            assert!(k < 3 || spare.iter().all(|&s| s >= 14), "seed {seed}: {spare:?} cells left round it");
        }
        // It turns as they go round it, and shuts them in nowhere.
        let (mut turned, mut before) = (0.0f32, None);
        for _ in 0..180 * 14 {
            let ((cx, cy), p) = (middle_of(boss_box(&a)), *a.arena.player());
            let (dx, dy) = (p.x - cx, p.y - cy);
            let far = dx.hypot(dy).max(1.0);
            let back = (76.0 - far) * 0.05;
            let way = ((-dy + dx * back) / far, (dx + dy * back) / far);
            a.step(Input { move_dir: way, ..Input::default() });
            a.arena.add_hull(1);
            let angle = dy.atan2(dx);
            let by = before.map_or(0.0, |b: f32| {
                (angle - b + 3.0 * std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
            });
            (turned, before) = (turned + by, Some(angle));
        }
        assert!(turned > std::f32::consts::TAU, "seed {seed}: round by {turned} only");
    }
}

#[test]
fn the_hut_keeps_its_door_away_from_who_goes_round_it_and_shut_while_it_has_a_leg() {
    let (mut a, _) = facing_boss(2, 19);
    let (door, body) = (named(&a, "door")[0], named(&a, "body")[0]);
    let legs = ["left leg", "right leg"].map(|leg| named(&a, leg)[0]);
    // On this side, away; on its legs, then sitting.
    let mut seen = [[0, 0], [0, 0]];
    for t in 0..180 * 40 {
        if t == 180 * 24 {
            break_named(&mut a, &["left leg", "right leg"]);
        }
        let ((cx, cy), p) = (middle_of(boss_box(&a)), *a.arena.player());
        let (dx, dy) = (p.x - cx, p.y - cy);
        let far = dx.hypot(dy).max(1.0);
        // Round it while it stands; then they stop, and it has the time to turn.
        let back = (84.0 - far) * 0.05;
        let round = ((-dy + dx * back) / far, (dx + dy * back) / far);
        a.step(Input { move_dir: if t < 180 * 24 { round } else { (0.0, 0.0) }, ..Input::default() });
        a.arena.add_hull(1);
        let st = a.arena.structures();
        let sits = legs.iter().all(|&l| st[l].is_broken());
        assert!(sits || a.arena.is_sheltered(door), "tick {t}: its door is open");
        let Mood::Fighting(Act::Kit(play)) = a.arena.boss().unwrap().mood else { continue };
        let turns = if sits { play.step == 0 && t > 180 * 28 } else { [0, 4].contains(&play.step) };
        if turns && a.arena.tick() > play.from + 120 {
            let (x, y) = st[door].center();
            // The way its front points: from its walls and roof to its door.
            let (bx, by) = st[body].center();
            let away = (x - bx) * (p.x - bx) + (y - by) * (p.y - by) < 0.0;
            seen[sits as usize][away as usize] += 1;
        }
    }
    for ([near, away], when) in seen.into_iter().zip(["on its legs", "sitting"]) {
        assert!(away > 200 && away > 3 * near, "{when}: its door away {away} ticks, on this side {near}");
    }
}

#[test]
fn nobody_waits_against_the_hut_once_it_sits() {
    let (mut a, _) = facing_boss(2, 19);
    a.step(Input::default());
    break_named(&mut a, &["left leg", "right leg"]);
    let mut hits = 0;
    for _ in 0..180 * 20 {
        let ((x, y), p) = (middle_of(boss_box(&a)), *a.arena.player());
        hits += a.step(Input { move_dir: (x - p.x, y - p.y), ..Input::default() }).0.hit as u32;
        a.arena.add_hull(1);
    }
    assert!(hits >= 3, "{hits} hits in 20 s");
}
