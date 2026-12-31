// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses told as data: what each one is about.

use super::*;

#[test]
fn no_wall_is_left_where_nothing_stands() {
    for level in levels_of_the_kit() {
        let (mut a, _) = facing_boss(4, level);
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let at = middle(end);
        for t in 0..180 * 24u64 {
            // Colors in turn, at whatever is there, from here and there.
            let fire = [[true, false], [true, true], [false, true]][(t / 200 % 3) as usize];
            let ((x, y), p) = (middle(boss_box(&a)), *a.arena.player());
            a.step(Input { fire, aim: (x - p.x, y - p.y), move_dir: (at.0 - p.x, at.1 - p.y), ..Input::default() });
            a.arena.add_hull(1);
            if a.arena.boss().unwrap().is_beaten() {
                break;
            }
            if t % 60 == 0 {
                for (x, y) in (end.1..end.3).step_by(3).flat_map(|y| (end.0..end.2).step_by(3).map(move |x| (x, y))) {
                    // Waves go over a ditch, and over the horns, that are laid as one.
                    let there = |s: &Structure| !s.is_broken() && s.stops_waves() && s.covers_any((x, y, x + 1, y + 1));
                    let stands = a.arena.structures().iter().any(there);
                    assert_eq!(a.arena.is_wall(x, y), stands, "level {level}, tick {t}, at ({x}, {y})");
                }
            }
        }
    }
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
fn nothing_called_before_the_room_was_left_strikes_who_comes_back() {
    for level in [11, 13, 15, 19] {
        let (mut a, _) = facing_boss(3, level);
        let inside = (a.arena.player().x, a.arena.player().y);
        let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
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
fn every_boss_moves_again_when_one_comes_back_to_its_room() {
    for level in levels_of_the_kit() {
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
        // The Love Tester only holds a hand out to who is on its side.
        let inside =
            if level == 66 { before_the_core(&a, 75.0, 40.0) } else { (a.arena.player().x, a.arena.player().y) };
        let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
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
            let (mut moved, mut open) = (false, false);
            // Diogenes only leans out once in a round, and the Huldra's waits while she is gone.
            for _ in 0..1600 {
                if moved && open {
                    break;
                }
                wait(&mut a, 1);
                moved |= places(&a) != home;
                open |= a.arena.boss().unwrap().to_break().any(|i| {
                    let s = &a.arena.structures()[i];
                    !s.is_broken() && !s.is_aloft() && !a.arena.is_sheltered(i)
                });
            }
            // The Moth, that nothing draws down, stays in the air; the Organ only plays, the
            // Snowman stays on his isle, the Magic Lantern against its wall, the Hourglass stands
            // where it is until it turns over; the Leyden Jar is shut until it is full, or emptied, and the
            // Storm Cloud never comes down;
            // and Arachne is safe until one breaks her knots, the Simoom until red heats its sand.
            // The Spirit Photographer is shut to who only waits in its frame, and the Magpie as long as she
            // struts about with a voice.
            // The Candle burns where it stands, and nothing else hurts it; the planks of the Ship of Theseus are
            // to be hit in the air; the frogs of the Chord stay on their leaves, bare when all of them ring; the
            // Silence has no body.
            assert!(
                (moved || [25, 37, 44, 47, 94, 98, 100].contains(&level))
                    && (open || [7, 29, 49, 58, 60, 68, 89, 94, 95, 98, 100].contains(&level)),
                "level {level}: moves {moved}, can be hurt {open}"
            );
        }
    }
}

/// Whether the player can fly so many cells away from where they are.
pub(super) fn has_a_way(a: &Adventure, cells: i32) -> bool {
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
