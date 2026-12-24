// SPDX-License-Identifier: GPL-3.0-or-later
//! The Weathercock, level 3.

use super::*;
use crate::arena::Zone;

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
