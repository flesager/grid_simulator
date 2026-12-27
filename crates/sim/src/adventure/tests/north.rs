// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the Far North that have no file of their own: what each one is about.

use super::*;
use crate::arena::Zone;
use crate::boss::kit::Play;
use crate::boss::{Act, Mood};

fn lair(a: &Adventure) -> Rect {
    a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds
}

fn play_of(a: &Adventure) -> Option<Play> {
    match a.arena.boss().unwrap().mood {
        Mood::Fighting(Act::Kit(play)) => Some(play),
        _ => None,
    }
}

/// Stays there, alive, until this is so or so many seconds: when it was.
fn until(a: &mut Adventure, at: (f32, f32), seconds: u64, so: impl Fn(&Adventure) -> bool) -> Option<f32> {
    (0..180 * seconds).find_map(|t| {
        a.arena.move_player_to(at);
        a.step(Input::default());
        a.arena.add_hull(1);
        so(a).then_some(t as f32 / 180.0)
    })
}

/// Level 32: all six hold one another; three side by side gone, the others run it into a wall, and
/// its heart is bare.
#[test]
fn three_rats_in_a_row_gone_the_others_run_it_into_a_wall() {
    let stunned = |gone: &[&'static str]| {
        let (mut a, _) = facing_boss(3, 32);
        let room = lair(&a);
        a.step(Input::default());
        break_named(&mut a, gone);
        let corner = (room.0 as f32 + 12.0, room.1 as f32 + 12.0);
        until(&mut a, corner, 20, |a| a.arena.boss_part_is_bare("heart"))
    };
    let row = stunned(&["front rat", "front left rat", "front right rat"]);
    let whole = stunned(&[]);
    println!("three gone: {row:?}, none gone: {whole:?}");
    assert!(row.is_some() && whole.is_none(), "{row:?}, {whole:?}");
}

/// Level 33: ice before her bow holds her, and her planks are bare; not beside her.
#[test]
fn ice_before_her_bow_holds_the_ship_of_nails() {
    let (mut a, _) = facing_boss(3, 33);
    let room = lair(&a);
    let corner = (room.0 as f32 + 10.0, room.1 as f32 + 10.0);
    until(&mut a, corner, 3, |_| false);
    assert!(!a.arena.boss_part_is_bare("left front planks"));
    a.arena.turn_the_waters(true, |_| true);
    let caught = until(&mut a, corner, 3, |a| a.arena.boss_part_is_bare("left front planks"));
    assert!(caught.is_some_and(|s| s < 1.0), "{caught:?}");
}

/// Level 34: over water she goes on; on ice she slides, and lies there, her flank bare.
#[test]
fn on_ice_the_fox_falls_on_her_side() {
    for frozen in [false, true] {
        let (mut a, _) = facing_boss(3, 34);
        let c = middle(lair(&a));
        until(&mut a, c, 1, |_| false);
        if frozen {
            a.arena.turn_the_waters(true, |_| true);
        }
        let falls = until(&mut a, c, 12, |a| a.arena.boss_part_is_bare("flank"));
        assert_eq!(falls.is_some(), frozen, "{falls:?}");
    }
}

/// Level 35: it breaks a hole where a coil comes up; its head strikes a lane, and only then its
/// mouth is bare.
#[test]
fn the_serpent_breaks_the_ice_strikes_and_gapes() {
    let (mut a, _) = facing_boss(3, 35);
    let c = middle(lair(&a));
    let water = |a: &Adventure| a.arena.ice().filter(|b| !b.frozen).count();
    let before = water(&a);
    assert!(until(&mut a, c, 8, |a| water(a) > before + 8).is_some(), "no hole");
    for ridge in ["blue ridge", "green ridge", "red ridge"] {
        break_named(&mut a, &[ridge]);
    }
    let is_a_lane = |a: &Adventure| a.arena.strikes().iter().any(|s| matches!(s.zone, Zone::Lane { .. }));
    let strikes = until(&mut a, c, 20, is_a_lane);
    let gapes = until(&mut a, c, 5, |a| a.arena.boss_part_is_bare("mouth"));
    assert!(strikes.is_some() && gapes.is_some(), "{strikes:?}, {gapes:?}");
}

/// Level 36: with one between them, or not, they meet, and their veins are bare.
#[test]
fn the_halves_of_the_mountain_stick() {
    let (mut a, _) = facing_boss(3, 36);
    let c = middle(lair(&a));
    let bare = until(&mut a, c, 20, |a| a.arena.boss_part_is_bare("blue vein"));
    assert!(bare.is_some() && a.arena.boss_part_is_bare("red vein"), "{bare:?}");
}

/// Level 36: wherever one is, by a wall or in a corner, once their veins are bare they touch.
#[test]
fn nobody_by_a_wall_keeps_the_halves_apart() {
    for seed in 5..8 {
        let (mut a, _) = facing_boss(seed, 36);
        let room = lair(&a);
        for to in [(room.2 as f32 - 6.0, room.1 as f32 + 40.0), (room.0 as f32 + 6.0, room.3 as f32 - 40.0)] {
            // A few times over.
            for _ in 0..180 * 40 {
                let p = a.arena.player();
                a.step(Input { move_dir: (to.0 - p.x, to.1 - p.y), ..Input::default() });
                a.arena.add_hull(1);
                if a.arena.boss_part_is_bare("blue vein") {
                    let [(x0, y0), (x1, y1)] = [0, 1].map(|b| a.arena.boss_body(b).unwrap().0);
                    let apart = (x0 - x1).hypot(y0 - y1);
                    assert!(apart < 48.0, "seed {seed}: bare {apart} cells apart");
                }
            }
        }
    }
}

/// Level 37: a quarter comes back over the bridges, not once they are cut.
#[test]
fn his_children_mend_the_snowman_as_long_as_there_is_a_road() {
    for cut in [false, true] {
        let (mut a, _) = facing_boss(3, 37);
        let room = lair(&a);
        let corner = (room.0 as f32 + 12.0, room.3 as f32 - 12.0);
        until(&mut a, corner, 1, |_| false);
        break_named(&mut a, &["back left"]);
        if cut {
            a.arena.turn_the_waters(false, |_| true);
        }
        let mended = until(&mut a, corner, 20, |a| a.arena.boss_has("back left"));
        assert_eq!(mended.is_none(), cut, "{mended:?}");
    }
}

/// Level 38: he walks over ice to who is on an isle; melted under him, it lets him down.
#[test]
fn ice_bears_the_giant_until_it_melts() {
    let (mut a, _) = facing_boss(3, 38);
    let c = middle(lair(&a));
    // On the first isle, before the mouth of its well.
    let isle = (c.0 - 26.0, c.1);
    // Well over it, not on its edge.
    let on_the_lake = |a: &Adventure| {
        let (x, y) = a.arena.boss_body(0).unwrap().0;
        [-8.0, 8.0].iter().all(|by| a.arena.ice_at((x, y + by)).is_some() && a.arena.ice_at((x + by, y)).is_some())
    };
    assert_eq!(until(&mut a, isle, 20, on_the_lake), None, "over open water");
    // His rocks break it round one: laid again.
    let over = (0..20).any(|_| {
        a.arena.turn_the_waters(true, |_| true);
        until(&mut a, isle, 1, on_the_lake).is_some()
    });
    assert!(over, "not over ice");
    a.arena.turn_the_waters(false, |_| true);
    a.step(Input::default());
    assert!(play_of(&a).unwrap().aside().is_some(), "it still bears him");
}

/// Level 35: it swims away as one leaves, and comes back as worn as it was.
#[test]
fn what_one_broke_of_the_serpent_stays_broken() {
    let (mut a, _) = facing_boss(3, 35);
    let inside = middle(lair(&a));
    let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
    until(&mut a, inside, 3, |_| false);
    break_named(&mut a, &["blue ridge"]);
    until(&mut a, away, 8, |_| false);
    // The next one comes up, and that one never again.
    assert!(until(&mut a, inside, 20, |a| a.arena.boss_has("green ridge")).is_some());
    assert_eq!(until(&mut a, inside, 20, |a| a.arena.boss_has("blue ridge")), None);
}

/// Level 34: on her feet again by a wall, she runs on.
#[test]
fn the_fox_runs_again_after_each_fall() {
    for seed in 1..5 {
        let (mut a, _) = facing_boss(seed, 34);
        let c = middle(lair(&a));
        a.arena.turn_the_waters(true, |_| true);
        until(&mut a, (c.0, c.1 + 60.0), 15, |_| false);
        for _ in 0..6 {
            let was = a.arena.boss_body(0).unwrap().0;
            let far = |a: &Adventure| {
                let at = a.arena.boss_body(0).unwrap().0;
                (at.0 - was.0).hypot(at.1 - was.1) > 20.0
            };
            assert!(until(&mut a, (c.0, c.1 + 60.0), 12, far).is_some(), "seed {seed}: still at {was:?}");
        }
    }
}
