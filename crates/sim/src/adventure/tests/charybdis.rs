// SPDX-License-Identifier: GPL-3.0-or-later
//! Charybdis, level 27.

use super::*;

const LEVEL: u32 = 27;

/// She turns all the time the same way, pulls in while her throat is open, and only then.
#[test]
fn she_pulls_while_her_throat_is_open_and_turns_the_way_the_water_does() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let throat = named(&a, "throat")[0];
    let (mut pulled, mut out, mut turned, mut was) = (0, 0, 0.0f32, a.arena.boss_body(0).unwrap().1);
    for _ in 0..180 * 20 {
        stay(&mut a, start);
        let angle = a.arena.boss_body(0).unwrap().1;
        turned += (angle - was + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        was = angle;
        let Some(whirl) = a.arena.whirlpool() else { continue };
        assert!(whirl.round > 0.0);
        if whirl.inward > 0.0 {
            pulled += 1;
            assert!(!a.arena.is_sheltered(throat), "open while she swallows");
        } else if whirl.inward < 0.0 {
            out += 1;
            assert!(a.arena.is_sheltered(throat));
        }
    }
    println!("pulls {pulled} ticks, gives back {out}, turned {turned} rad");
    assert!(pulled > 900 && out > 700 && turned > 4.0);
}

/// An eddy broken, its crest is gone, and nothing else.
#[test]
fn a_crest_falls_with_its_eddy() {
    for (eddy, crest) in [("low eddy", "low crest"), ("left eddy", "left crest"), ("right eddy", "right crest")] {
        let (mut a, _) = facing_boss(1, LEVEL);
        assert!(a.arena.stands(crest));
        let i = named(&a, eddy)[0];
        a.arena.break_part(i);
        a.step(Input::default());
        let left = ["low crest", "left crest", "right crest"].into_iter().filter(|c| a.arena.stands(c)).count();
        assert!(!a.arena.stands(crest) && left == 2, "{eddy}: {left} left");
    }
}

/// One gets away from her pull, straight away or with the water.
#[test]
fn one_can_leave_her() {
    let (mut a, _) = facing_boss(1, LEVEL);
    a.arena.still_the_waves();
    while a.arena.whirlpool().is_none_or(|w| w.inward < 0.4) {
        a.step(Input::default());
    }
    let (x, y) = a.arena.boss_body(0).unwrap().0;
    a.arena.move_player_to((x + 78.0, y));
    let far = |a: &Adventure| (a.arena.player().x - x).hypot(a.arena.player().y - y);
    let before = far(&a);
    for _ in 0..180 {
        let p = a.arena.player();
        a.step(Input { move_dir: (p.x - x, p.y - y), ..Input::default() });
    }
    println!("from {before} to {} cells", far(&a));
    assert!(far(&a) > before + 15.0);
}
