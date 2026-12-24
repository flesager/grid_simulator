// SPDX-License-Identifier: GPL-3.0-or-later
//! Nian, level 13.

use super::*;

/// How far Nian's back is turned to the player: 1, all of it shows; -1, none.
fn shows_its_back(a: &Adventure) -> f32 {
    let center = |name| a.arena.structures()[named(a, name)[0]].center();
    let ((bx, by), (hx, hy), p) = (center("back"), middle_of(boss_box(a)), a.arena.player());
    let ((ux, uy), (vx, vy)) = ((bx - hx, by - hy), (p.x - hx, p.y - hy));
    (ux * vx + uy * vy) / (ux.hypot(uy) * vx.hypot(vy)).max(0.01)
}

#[test]
fn nian_faces_the_player_until_red_frightens_it() {
    let fight = |fire: [bool; 2]| {
        let (mut a, _) = facing_boss(2, 13);
        let mut back = 0;
        for _ in 0..180 * 24 {
            let (x, y) = middle_of(boss_box(&a));
            let p = *a.arena.player();
            a.step(Input { fire, aim: (x - p.x, y - p.y), ..Input::default() });
            a.arena.add_hull(1);
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "in a wall");
            back += (shows_its_back(&a) > 0.6) as u32;
        }
        back
    };
    let (blue, red) = (fight([true, false]), fight([false, true]));
    assert!(red > 180 * 2 && red > 4 * blue, "its back shown for {red} ticks to red, {blue} to blue");
}

#[test]
fn nian_reaches_the_corners_and_who_goes_round_it() {
    for k in 0..4 {
        let (mut a, _) = facing_boss(1, 13);
        let b = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let corner = [(b.0, b.1), (b.2, b.1), (b.0, b.3), (b.2, b.3)][k];
        let mut hits = 0;
        for _ in 0..180 * 20 {
            let p = *a.arena.player();
            let (dx, dy) = (corner.0 as f32 - p.x, corner.1 as f32 - p.y);
            let far = dx.hypot(dy).max(1.0);
            hits += a.step(Input { move_dir: (dx / far, dy / far), ..Input::default() }).0.hit as u32;
            a.arena.add_hull(1);
        }
        assert!(hits >= 2, "corner {k}: {hits}");
    }
}

#[test]
fn nian_runs_away_once_beaten() {
    let (mut a, _) = facing_boss(1, 13);
    a.step(Input::default());
    break_named(&mut a, &["tail", "back"]);
    let body = named(&a, "body")[0];
    assert!(a.step(Input::default()).1.completed);
    let far = |a: &Adventure| {
        let ((x, y), p) = (a.arena.structures()[body].center(), a.arena.player());
        (x - p.x).hypot(y - p.y)
    };
    let from = far(&a);
    for _ in 0..100 {
        a.step(Input::default());
    }
    assert!(!a.arena.structures()[body].is_broken() && far(&a) > from + 100.0);
    for _ in 0..200 {
        a.step(Input::default());
    }
    assert!(a.arena.structures()[body].is_broken());
}

/// Whether it is in the air on a step where something of it is open, or walks.
fn is_lost_in_the_air(a: &Adventure) -> bool {
    let boss = a.arena.boss().unwrap();
    let (BossKind::Kit(recipe), crate::boss::Mood::Fighting(crate::boss::Act::Kit(play))) = (boss.kind(), boss.mood())
    else {
        return false;
    };
    let aloft = boss.every_part().any(|i| a.arena.structures()[i].is_aloft());
    aloft && recipe.step(play).is_some_and(|s| !s.open.is_empty())
}

#[test]
fn nothing_keeps_nian_in_the_air() {
    // Red held all along, in both stages.
    for tail in [true, false] {
        let (mut a, _) = facing_boss(2, 13);
        a.step(Input::default());
        if !tail {
            break_named(&mut a, &["tail"]);
        }
        for t in 0..180 * 30 {
            let (x, y) = middle_of(boss_box(&a));
            let p = *a.arena.player();
            a.step(Input { fire: [false, true], aim: (x - p.x, y - p.y), ..Input::default() });
            a.arena.add_hull(1);
            assert!(!is_lost_in_the_air(&a), "tail {tail}, tick {t}");
        }
    }
    // Its tail broken in mid leap; the room left in mid leap.
    for leaves in [false, true] {
        let (mut a, _) = facing_boss(2, 13);
        let inside = (a.arena.player().x, a.arena.player().y);
        let outside = a.path.rooms[0].center;
        let body = named(&a, "body")[0];
        while !a.arena.structures()[body].is_aloft() {
            a.step(Input::default());
            a.arena.add_hull(1);
        }
        (0..60).for_each(|_| drop(a.step(Input::default())));
        if leaves {
            a.arena.move_player_to(outside);
            a.step(Input::default());
            assert!(!a.arena.structures()[body].is_aloft(), "it waits in the air");
            let p = a.arena.player();
            assert_eq!((p.x, p.y), outside, "brought back");
            (0..60).for_each(|_| drop(a.step(Input::default())));
            a.arena.move_player_to(inside);
        } else {
            break_named(&mut a, &["tail"]);
        }
        for t in 0..180 * 10 {
            a.step(Input::default());
            a.arena.add_hull(1);
            assert!(!is_lost_in_the_air(&a), "leaves {leaves}, tick {t}");
        }
    }
}
