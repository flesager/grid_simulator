// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hermit Crab, level 39.

use super::*;

const LEVEL: u32 = 39;

/// How long it is naked once its shell breaks, the doors of the others shut by ice or not.
fn naked_for(shut: bool) -> f32 {
    let (mut a, inside) = facing_boss(2, LEVEL);
    (0..300).for_each(|_| stay(&mut a, inside));
    let worn = named(&a, "snail")[0];
    a.arena.break_part(worn);
    let mut naked = 0;
    for t in 0..180 * 12 {
        if shut && t < 60 {
            a.arena.turn_the_waters(true, |_| true);
        }
        stay(&mut a, inside);
        a.arena.add_hull(1);
        naked += !a.arena.is_sheltered(named(&a, "belly")[0]) as u32;
    }
    naked as f32 / 180.0
}

#[test]
fn ice_before_a_door_keeps_it_out_for_a_while() {
    let (open, shut) = (naked_for(false), naked_for(true));
    println!("{open} s, {shut} s with ice");
    assert!(open > 0.8 && open < 3.5 && shut > open + 2.0, "{open} s, {shut} s with ice");
}

/// From in front, before one of its doors, blue shuts it in time.
#[test]
fn blue_shuts_a_door_from_across_the_room() {
    let (mut a, _) = facing_boss(2, LEVEL);
    a.step(Input::default());
    let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    let from = middle(room);
    a.arena.move_player_to(from);
    let door = |a: &Adventure, k: usize| a.arena.sill_of(k);
    let at = door(&a, 1);
    let mut shut = None;
    for t in 0..180 * 6 {
        let p = *a.arena.player();
        let aim = (at.0 - p.x, at.1 - p.y);
        a.step(Input { fire: [true, false], aim, ..Input::default() });
        a.arena.add_hull(1);
        if shut.is_none() && a.arena.is_shut_by_ice(1) {
            shut = Some(t as f32 / 180.0);
        }
    }
    println!("{shut:?}");
    assert!(shut.is_some_and(|s| s < 4.0), "{shut:?}");
}
