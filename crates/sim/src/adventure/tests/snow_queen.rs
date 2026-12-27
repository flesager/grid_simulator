// SPDX-License-Identifier: GPL-3.0-or-later
//! The Snow Queen, level 40.

use super::*;

const LEVEL: u32 = 40;
const FLAKES: [&str; 8] = [
    "first flake",
    "second flake",
    "third flake",
    "fourth flake",
    "fifth flake",
    "sixth flake",
    "seventh flake",
    "eighth flake",
];

/// Only the last of the rank is bare, whatever is left of it.
#[test]
fn each_shield_covers_the_next_one_but_the_last() {
    let (mut a, inside) = facing_boss(2, LEVEL);
    (0..240).for_each(|_| stay(&mut a, inside));
    for gone in 0..7 {
        let bare: Vec<&str> = FLAKES.into_iter().filter(|f| !a.arena.is_sheltered(named(&a, f)[0])).collect();
        assert_eq!(bare, [FLAKES[7 - gone]]);
        break_named(&mut a, &[FLAKES[7 - gone]]);
        (0..3).for_each(|_| stay(&mut a, inside));
        a.arena.add_hull(1);
    }
}

/// How worn her heart is after so many seconds of red across the lake, or of ice, then red, by
/// turns of two seconds.
fn heart_after(seconds: u64, frozen: bool) -> f32 {
    let (mut a, _) = facing_boss(2, LEVEL);
    (0..200).for_each(|_| drop(a.step(Input::default())));
    let mut all = FLAKES.to_vec();
    all.push("clasp");
    for name in all {
        let i = named(&a, name)[0];
        a.arena.break_part(i);
    }
    a.arena.add_hull(50);
    let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    let c = middle(room);
    let (mut most, heart) = (0.0f32, named(&a, "heart")[0]);
    for t in 0..180 * (seconds + 2) {
        if t % 720 < 360 && frozen {
            a.arena.turn_the_waters(true, |_| true);
        }
        a.arena.move_player_to((c.0 - 78.0, c.1));
        let (h, p) = (a.arena.structures()[heart].center(), *a.arena.player());
        let fire = [false, t % 720 >= 360 || !frozen && t > 360];
        a.step(Input { fire, aim: (h.0 - p.x, h.1 - p.y), ..Input::default() });
        most = most.max(a.arena.structures()[heart].damage());
    }
    most
}

#[test]
fn only_the_frozen_lake_gathers_enough_red_for_her_heart() {
    let (bare, through) = (heart_after(25, false), heart_after(20, true));
    println!("without ice {bare}, through it {through}");
    assert!(bare < 0.25 && through > 0.9, "without ice {bare}, through it {through}");
}

/// Near a corner, slantwise of it, one is not left in peace either: it wheels right round.
#[test]
fn the_rank_comes_to_whoever_stands_by_a_corner() {
    for at in [(80.0, 80.0), (60.0, 60.0), (116.0, 116.0), (84.0, 80.0), (80.0, 100.0)] {
        let (mut a, _) = facing_boss(1, LEVEL);
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let to = (room.0 as f32 + at.0, room.1 as f32 + at.1);
        let mut hits = 0;
        for _ in 0..180 * 40 {
            let p = a.arena.player();
            let (dx, dy) = (to.0 - p.x, to.1 - p.y);
            let move_dir = if dx.hypot(dy) > 3.0 { (dx, dy) } else { (0.0, 0.0) };
            hits += a.step(Input { move_dir, ..Input::default() }).0.hit as u32;
            a.arena.add_hull(1);
        }
        println!("{at:?}: {hits}");
        assert!(hits >= 3, "{at:?}: {hits} hits in 40 s");
    }
}

/// Who stands against a wall until the rank strikes them still gets away along it.
#[test]
fn the_rank_pins_nobody_against_a_wall() {
    for (side, way) in [
        ((1.0f32, 0.0f32), (0.0f32, -1.0f32)),
        ((1.0, 0.0), (0.0, 1.0)),
        ((0.0, 1.0), (-1.0, 0.0)),
        ((0.0, 1.0), (1.0, 0.0)),
    ] {
        let (mut a, _) = facing_boss(1, LEVEL);
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let (c, half) = (middle(room), ((room.2 - room.0) as f32 / 2.0 - 5.0, (room.3 - room.1) as f32 / 2.0 - 5.0));
        a.arena.add_hull(50);
        a.arena.move_player_to((c.0 + side.0 * half.0, c.1 + side.1 * half.1));
        let first = (0..180 * 60).position(|_| a.step(Input::default()).0.hit);
        let from = *a.arena.player();
        let mut hits = 0;
        // To the corner, not on in it.
        let gone = |a: &Adventure| (a.arena.player().x - from.x).hypot(a.arena.player().y - from.y);
        let out = (0..180 * 8).position(|_| {
            hits += a.step(Input { move_dir: way, ..Input::default() }).0.hit as u32;
            gone(&a) > 90.0
        });
        println!("{side:?} {way:?}: struck after {first:?}, then {hits} times, away after {out:?}");
        assert!(first.is_some() && out.is_some() && hits <= 1, "{side:?}, {way:?}: {hits} times, {out:?}");
    }
}
