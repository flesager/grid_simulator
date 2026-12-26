// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sea Urchin, level 23.

use super::*;

const LEVEL: u32 = 23;

fn spines(a: &Adventure) -> usize {
    named(a, "spines").iter().filter(|&&i| !a.arena.structures()[i].is_broken()).count()
}

#[test]
fn it_is_bare_where_it_shot_from_until_its_spines_grow_again() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let start = (a.arena.player().x, a.arena.player().y);
    let (mut seen, mut bare_toward) = (vec![spines(&a)], Vec::new());
    for _ in 0..180 * 45 {
        stay(&mut a, start);
        let now = spines(&a);
        if *seen.last().unwrap() != now {
            seen.push(now);
            if now < 12 && now > 0 {
                // The nearest tuft left is not toward the player.
                let ((x, y), p) = (a.arena.boss_body(0).unwrap().0, a.arena.player());
                let toward = (p.y - y).atan2(p.x - x);
                let off = named(&a, "spines").into_iter().filter(|&i| !a.arena.structures()[i].is_broken()).map(|i| {
                    let c = a.arena.structures()[i].center();
                    let off = (c.1 - y).atan2(c.0 - x) - toward;
                    (off.sin().atan2(off.cos())).abs()
                });
                bare_toward.push(off.fold(f32::MAX, f32::min));
            }
        }
    }
    println!("{seen:?}, bare for {bare_toward:?} rad on each side");
    assert!(seen.starts_with(&[12, 8, 12, 8, 12, 0, 12]), "{seen:?}");
    assert!(bare_toward.iter().all(|&off| off > 0.7), "{bare_toward:?}");
}

/// Its lesson: green does nothing to it while it has its spines.
#[test]
fn green_only_hurts_its_bare_side() {
    let harm = |sheds: bool| {
        let (mut a, _) = facing_boss(3, LEVEL);
        let shell = named(&a, "shell")[0];
        if sheds {
            named(&a, "spines").into_iter().for_each(|i| a.arena.break_part(i));
        }
        // Until it rolls, from the same place.
        for t in 0..180 + 100 {
            let (x, y) = a.arena.boss_body(0).unwrap().0;
            a.arena.move_player_to((x, y + 90.0));
            a.step(Input { fire: [t > 100; 2], aim: (0.0, -1.0), ..Input::default() });
        }
        a.arena.structures()[shell].damage()
    };
    let (bare, bristling) = (harm(true), harm(false));
    println!("bare: {bare}, bristling: {bristling}");
    assert!(bare > 5.0 * bristling && bare > 0.008, "{bare}, {bristling}");
}

#[test]
fn no_wave_breaks_its_spines() {
    let (mut a, _) = facing_boss(3, LEVEL);
    let (mut most, mut broken) = (0, 0);
    for _ in 0..180 * 14 {
        let (x, y) = a.arena.boss_body(0).unwrap().0;
        let p = a.arena.player();
        let aim = (x - p.x, y - p.y);
        let events = a.step(Input { fire: [true, true], aim, ..Input::default() }).0;
        a.arena.add_hull(1);
        most = most.max(a.arena.projectiles().iter().filter(|p| p.is_bone()).count());
        broken += events.shot_down.iter().filter(|p| p.is_bone()).count();
    }
    assert!(most >= 8 && broken == 0, "{most} in flight, {broken} broken");
}
