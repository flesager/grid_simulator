// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses told as data: what each one is about.

use super::*;
use crate::arena::Zone;
use crate::boss::{Act, Mood};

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
fn the_squall_of_the_weathercock_goes_where_its_arrow_points_and_pushes() {
    let (mut a, _) = facing_boss(3, 3);
    let (mut struck, mut blown) = (0, false);
    for _ in 0..180 * 20 {
        let before = a.arena.strikes().len();
        a.step(Input::default());
        a.arena.add_hull(1);
        let p = *a.arena.player();
        if a.arena.strikes().len() > before {
            let Zone::Lane { .. } = a.arena.strikes()[0].zone else { panic!("a lane") };
            struck += (a.arena.strikes()[0].zone.depth((p.x, p.y)) > 0.0) as u32;
        }
        blown |= a.arena.winds().iter().any(|w| w.push.0.hypot(w.push.1) > 0.5);
        assert!(a.arena.fits(p.x, p.y) && a.arena.in_the_lair());
    }
    assert!(struck >= 2 && blown, "{struck} squalls on who does not move, wind: {blown}");
}

#[test]
fn the_tail_of_the_weathercock_is_only_open_while_it_is_still() {
    let (mut a, _) = facing_boss(3, 3);
    let (tail, comb) = (named(&a, "tail")[0], named(&a, "comb")[0]);
    let (mut open, mut shut) = (0, 0);
    let mut was = a.arena.structures()[tail].position();
    for _ in 0..180 * 20 {
        a.step(Input::default());
        a.arena.add_hull(1);
        let now = a.arena.structures()[tail].position();
        if a.arena.is_sheltered(tail) {
            shut += 1;
        } else {
            open += 1;
            assert_eq!(now, was, "it turns with its tail open");
        }
        was = now;
        assert!(a.arena.is_sheltered(comb), "its tail first");
    }
    assert!(open > 180 * 5 && shut > 180 * 5, "open {open}, shut {shut}");
}

#[test]
fn the_first_boss_can_be_beaten_by_who_takes_their_time() {
    // 0.6 s to react: a beginner.
    let fights: Vec<_> = (1..7).map(|seed| trial::fight_with(seed, 1, 90, 108)).collect();
    let won = fights.iter().filter(|f| f.is_won_at_once()).count();
    assert!(won >= 5, "{won} of 6: {fights:?}");
}

#[test]
fn the_claw_comes_down_every_time_whatever_its_pace_and_is_only_hurt_there() {
    for prongs in [true, false] {
        let (mut a, _) = facing_boss(2, 11);
        if !prongs {
            break_named(&mut a, &["left prong", "right prong", "front prong"]);
        }
        let at = (a.arena.player().x, a.arena.player().y);
        let part = named(&a, if prongs { "front prong" } else { "motor" })[0];
        let (mut landed, mut was) = (0, false);
        for _ in 0..180 * 30 {
            stay(&mut a, at);
            let aloft = a.arena.structures()[part].is_aloft();
            landed += (was && !aloft) as u32;
            was = aloft;
            let (x, y) = a.arena.structures()[part].center();
            assert!(!aloft || (a.arena.is_sheltered(part) && !a.arena.is_wall(x as usize, y as usize)));
            let p = *a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "in a wall");
        }
        assert!(landed >= 4, "prongs {prongs}: down {landed} times in 30 s");
    }
}

#[test]
fn whoever_is_under_the_claw_as_it_lands_is_hit_wherever_they_stand() {
    for k in 0..16 {
        let (mut a, _) = facing_boss(2, 11);
        let motor = named(&a, "motor")[0];
        // In the disc, near its edge, as it comes down.
        let (sin, cos) = (k as f32 * 0.39).sin_cos();
        let mut hit = false;
        for _ in 0..180 * 8 {
            let under = a.arena.strikes().first().map(|s| (s.zone.center(), s.progress(a.arena.tick())));
            if let Some(((x, y), _)) = under.filter(|u| u.1 > 0.98 && u.1 < 1.0) {
                let at = (x + 42.0 * cos, y + 42.0 * sin);
                if a.arena.fits(at.0, at.1) {
                    a.arena.move_player_to(at);
                }
            }
            hit |= a.step(Input::default()).0.hit;
            a.arena.add_hull(1);
            if hit && !a.arena.structures()[motor].is_aloft() {
                break;
            }
        }
        assert!(hit, "{k}");
    }
}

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

#[test]
fn no_wall_is_left_where_nothing_stands() {
    for (level, _) in crate::boss::kit::KIT {
        let (mut a, _) = facing_boss(4, level);
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let at = middle_of(end);
        for t in 0..180 * 24u64 {
            // Colors in turn, at whatever is there, from here and there.
            let fire = [[true, false], [true, true], [false, true]][(t / 200 % 3) as usize];
            let ((x, y), p) = (middle_of(boss_box(&a)), *a.arena.player());
            a.step(Input { fire, aim: (x - p.x, y - p.y), move_dir: (at.0 - p.x, at.1 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            if a.arena.boss().unwrap().is_beaten() {
                break;
            }
            if t % 60 == 0 {
                for (x, y) in (end.1..end.3).step_by(3).flat_map(|y| (end.0..end.2).step_by(3).map(move |x| (x, y))) {
                    let there = |s: &Structure| !s.is_broken() && !s.is_aloft() && s.covers_any((x, y, x + 1, y + 1));
                    let stands = a.arena.structures().iter().any(there);
                    assert_eq!(a.arena.is_wall(x, y), stands, "level {level}, tick {t}, at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn a_lit_lamp_draws_the_moth_that_settles_by_it_and_can_be_hurt_then_only() {
    let (mut a, _) = facing_boss(2, 7);
    a.step(Input::default());
    let (lamp, body) = (a.arena.lamps()[0], named(&a, "body")[0]);
    let (x, y) = a.arena.structures()[lamp].center();
    let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    let (cx, cy) = middle_of(end);
    let far = (cx - x).hypot(cy - y);
    let at = (x + 70.0 * (cx - x) / far, y + 70.0 * (cy - y) / far);
    let (mut lit, mut settled) = (false, 0);
    for _ in 0..180 * 12 {
        if !lit && a.arena.fits(at.0, at.1) {
            a.arena.move_player_to(at);
        }
        a.step(Input { fire: [!lit, false], aim: (x - at.0, y - at.1), ..Input::default() });
        a.arena.add_hull(1);
        lit |= a.arena.structures()[lamp].is_on();
        let open = !a.arena.is_sheltered(named(&a, "left wing")[0]);
        assert!(!open || !a.arena.structures()[body].is_aloft());
        if open {
            settled += 1;
            let (mx, my) = a.arena.boss_at();
            assert!((mx - x).hypot(my - y) < 110.0, "not by its lamp");
        }
    }
    assert!(lit && settled > 400, "lit {lit}, settled for {settled} ticks");
    assert!(!a.arena.structures()[lamp].is_on(), "its lamp goes out as it leaves");
}

#[test]
fn holding_both_cannons_does_little_to_blue_and_to_red() {
    for (level, name) in [(1, "lip"), (1, "shoulder"), (3, "comb"), (11, "front prong"), (13, "tail")] {
        let hurt = |fire: [bool; 2]| {
            let (mut a, _) = facing_boss(2, level);
            a.step(Input::default());
            if level == 3 {
                break_named(&mut a, &["tail"]);
            }
            let part = named(&a, name)[0];
            for _ in 0..180 * 14 {
                let ((x, y), p) = (a.arena.structures()[part].center(), *a.arena.player());
                a.step(Input { fire, aim: (x - p.x, y - p.y), ..Input::default() });
                a.arena.add_hull(1);
            }
            a.arena.structures()[part].damage()
        };
        let own = if name == "shoulder" { [false, true] } else { [true, false] };
        let (alone, both) = (hurt(own), hurt([true, true]));
        // The tail is mostly turned away: red, with it, is what shows it.
        assert!(level == 13 || both < 0.6 * alone, "{name}: {both} with both, {alone} with its own");
    }
}

#[test]
fn the_moth_comes_down_where_the_ground_showed_it() {
    for seed in 1..4 {
        let (mut a, _) = facing_boss(seed, 7);
        a.step(Input::default());
        let body = named(&a, "body")[0];
        for lamp in a.arena.lamps() {
            a.arena.light(lamp);
            let (mut shown, mut was) = (None, false);
            for _ in 0..180 * 9 {
                a.step(Input::default());
                a.arena.add_hull(1);
                let aloft = a.arena.structures()[body].is_aloft();
                let falls =
                    a.arena.strikes().iter().find(|s| matches!(s.zone, Zone::Disc { radius, .. } if radius == 44.0));
                shown = falls.map(|s| s.zone.center()).or(shown);
                if was && !aloft {
                    let ((x, y), (sx, sy)) = (a.arena.boss_at(), shown.expect("shown first"));
                    assert!((x - sx).hypot(y - sy) < 4.0, "seed {seed}: down at {x}, {y}, shown at {sx}, {sy}");
                }
                was = aloft;
            }
            assert!(!a.arena.structures()[lamp].is_on(), "seed {seed}: its own lamp goes out");
        }
    }
}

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
fn nothing_called_before_the_room_was_left_strikes_who_comes_back() {
    for level in [11, 13, 15, 19] {
        let (mut a, _) = facing_boss(3, level);
        let inside = (a.arena.player().x, a.arena.player().y);
        let away = middle_of(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
        while a.arena.strikes().is_empty() {
            a.step(Input::default());
            assert!(a.arena.tick() < 180 * 30, "level {level}: it never strikes the ground");
        }
        a.arena.move_player_to(away);
        a.step(Input::default());
        a.arena.move_player_to(inside);
        assert!(a.arena.strikes().is_empty() && a.arena.winds().is_empty(), "level {level}");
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
            let p = a.arena.player();
            let (mut seen, mut todo, mut out) = (std::collections::BTreeSet::from([(0, 0)]), vec![(0i32, 0i32)], false);
            while let Some((i, j)) = todo.pop() {
                out |= i * i + j * j >= 400;
                if out {
                    break;
                }
                for next in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                    let free = a.arena.fits(p.x + 3.0 * next.0 as f32, p.y + 3.0 * next.1 as f32);
                    if free && seen.insert(next) {
                        todo.push(next);
                    }
                }
            }
            shut_in = if out { 0 } else { shut_in + 4 };
            assert!(shut_in < 240, "seed {seed}, tick {t}: shut in for {shut_in} ticks");
        }
    }
}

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

#[test]
fn every_boss_moves_again_when_one_comes_back_to_its_room() {
    for (level, _) in crate::boss::kit::KIT {
        let (mut a, _) = facing_boss(3, level);
        let wait = |a: &mut Adventure, ticks: u32| {
            (0..ticks).for_each(|_| {
                a.step(Input::default());
                a.arena.add_hull(1);
            })
        };
        let places = |a: &Adventure| {
            let parts = a.arena.boss().unwrap().every_part().map(|i| &a.arena.structures()[i]);
            parts.filter(|s| !s.is_broken()).map(|s| (s.bounds(), s.is_aloft())).collect::<Vec<_>>()
        };
        let inside = (a.arena.player().x, a.arena.player().y);
        let away = middle_of(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
        wait(&mut a, 400);
        // A limb gone, and the time for what may grow in its place.
        let limb = a.arena.boss().unwrap().parts(Role::Limb).next();
        limb.into_iter().for_each(|i| a.arena.break_part(i));
        for after in [1500, 500, 730] {
            wait(&mut a, after);
            a.arena.move_player_to(away);
            wait(&mut a, 300);
            let home = places(&a);
            a.arena.move_player_to(inside);
            let mut moved = false;
            for _ in 0..1200 {
                wait(&mut a, 1);
                moved |= places(&a) != home;
            }
            // The Cracked Bell and the others: all of them move.
            assert!(moved, "level {level}: it does not move any more");
        }
    }
}

/// Whether the player can fly so many cells away from where they are.
fn has_a_way(a: &Adventure, cells: i32) -> bool {
    let p = a.arena.player();
    let (mut seen, mut todo) = (std::collections::BTreeSet::from([(0, 0)]), vec![(0i32, 0i32)]);
    while let Some((i, j)) = todo.pop() {
        if 9 * (i * i + j * j) >= cells * cells {
            return true;
        }
        for next in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
            let free = a.arena.fits(p.x + 3.0 * next.0 as f32, p.y + 3.0 * next.1 as f32);
            if free && seen.insert(next) {
                todo.push(next);
            }
        }
    }
    false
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
