// SPDX-License-Identifier: GPL-3.0-or-later
//! The Moth, level 7.

use super::*;
use crate::arena::Zone;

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
