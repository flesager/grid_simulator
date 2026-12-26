// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kite and its Reel, level 24.

use super::*;

const LEVEL: u32 = 24;
const KNOTS: [&str; 3] = ["first knot", "second knot", "third knot"];

#[test]
fn its_knots_hang_on_its_line_and_it_never_leaves_it() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let (mut off, mut seen, mut farthest) = (0, 0, 0.0f32);
    for t in 0..180 * 40 {
        stay(&mut a, start);
        if t < 900 {
            continue;
        }
        let (kite, reel) = (a.arena.boss_body(0).unwrap().0, a.arena.reel().unwrap());
        farthest = farthest.max((kite.0 - reel.0).hypot(kite.1 - reel.1));
        for (k, name) in KNOTS.iter().enumerate() {
            let (x, y) = a.arena.boss_body(k + 1).unwrap().0;
            let line = a.arena.line(40);
            let far = line.iter().map(|p| (p.0 - x).hypot(p.1 - y)).fold(f32::MAX, f32::min);
            seen += 1;
            off += usize::from(far > 30.0);
            assert!(a.arena.boss_has(name));
        }
    }
    println!("off the line {off} times of {seen}; at most {farthest:.0} cells from its reel");
    assert!(off * 10 < seen && farthest < 230.0, "{off} of {seen}, {farthest}");
}

/// Its lesson: the reel only once nothing hangs on the line any more, from before or behind.
#[test]
fn its_reel_can_be_broken_once_the_knots_are_gone() {
    let harm = |knots: bool| {
        let (mut a, _) = facing_boss(3, LEVEL);
        a.step(Input::default());
        // Once it fights: its stages change in the air.
        (0..400).for_each(|_| drop(a.step(Input::default())));
        if !knots {
            KNOTS.into_iter().for_each(|name| {
                let i = named(&a, name)[0];
                a.arena.break_part(i);
            });
        }
        let reel = named(&a, "reel")[0];
        for t in 0..180 * 6 {
            let (x, y) = a.arena.structures()[reel].center();
            a.arena.move_player_to((x, y + 60.0));
            a.arena.add_hull(1);
            a.step(Input { fire: [t > 300; 2], aim: (0.0, -1.0), ..Input::default() });
        }
        a.arena.structures()[reel].damage()
    };
    let (held, free) = (harm(true), harm(false));
    println!("the reel, its knots there: {held}, gone: {free}");
    assert!(held == 0.0 && free > 0.05, "{held}, {free}");
}

/// Whoever stands still is moved aside by the knots, never into them nor into the rock.
#[test]
fn its_knots_never_leave_the_ship_in_what_is_solid() {
    for seed in 1..=4 {
        let (mut a, _) = facing_boss(seed, LEVEL);
        a.arena.still_the_waves();
        let (mut shut, mut longest) = (0, 0);
        for _ in 0..180 * 60 {
            a.arena.add_hull(1);
            a.step(Input::default());
            let p = a.arena.player();
            shut = if a.arena.fits(p.x, p.y) { 0 } else { shut + 1 };
            longest = longest.max(shut);
        }
        println!("seed {seed}: {longest} ticks");
        assert!(longest < 20, "seed {seed}: {longest} ticks in something");
    }
}
