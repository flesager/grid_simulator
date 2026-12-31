// SPDX-License-Identifier: GPL-3.0-or-later
//! A hand for each thing a room can hold: it does what a player who knows how would, put at
//! the right place at once.

use super::*;
use crate::arena::{Conch, Gusts, Load, Shell, VaneKind};
use crate::tuning::SPARROWS_TIGHT;

/// Does all that a room asks for, but for its triggers, its stones and its weasels.
pub(super) fn work_the_machines(a: &mut Adventure, room: usize) {
    let bounds = a.path.rooms[room].bounds;
    a.add_hull(30);
    choke_the_furnaces(a, bounds);
    stop_the_trains(a, bounds);
    set_the_pads_with_stones(a, bounds);
    set_the_hammers(a, bounds);
    mix_the_vats(a, bounds);
    burn_the_vines(a, bounds);
    see_the_birds_from_behind(a, bounds);
    bring_the_flocks_down(a, bounds);
    run_behind_the_huts(a, bounds);
    frighten_the_lions(a, bounds);
}

fn is_in(bounds: Rect, b: Rect) -> bool {
    b.0 >= bounds.0 && b.0 < bounds.2 && b.1 >= bounds.1 && b.1 < bounds.3
}

fn toward(a: &Adventure, at: (f32, f32)) -> (f32, f32) {
    (at.0 - a.arena.player().x, at.1 - a.arena.player().y)
}

fn fires(color: Option<f32>) -> [bool; 2] {
    [color == Some(SHOT_LEVELS[0]), color == Some(SHOT_LEVELS[2])]
}

/// Breaks the stones of a room, each from one side or another, while it burns: what is
/// behind them comes after.
pub(super) fn break_the_stones(a: &mut Adventure, room: usize) {
    let bounds = a.path.rooms[room].bounds;
    a.add_hull(30);
    for stone in a.path.map.stones.clone().into_iter().filter(|s| s.room == bounds) {
        let ((x0, y0, x1, y1), (x, y)) =
            (a.arena.structures()[stone.body].bounds(), a.arena.structures()[stone.body].center());
        let far = ((x1 - x0) as f32 / 2.0 + 40.0, (y1 - y0) as f32 / 2.0 + 40.0);
        let beside = [(-far.0, 0.0), (0.0, far.1), (far.0, 0.0), (0.0, -far.1)].map(|d| (x + d.0, y + d.1));
        let from = beside.into_iter().filter(|p| a.arena.fits(p.0, p.1)).collect::<Vec<_>>();
        let broken = from.into_iter().any(|p| {
            a.arena.move_player_to(p);
            (0..3000).any(|_| {
                a.step(Input { fire: [false, true], aim: (x - p.0, y - p.1), ..Input::default() });
                a.arena.structures()[stone.body].is_broken()
            })
        });
        assert!(broken, "seed {}, level {}: a stone never breaks", a.seed, a.level);
        println!("level {}: a stone, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// What a fight left in the conches goes out first: a pearl more, until each has thrown. From
/// right before it, or the one beside it would hear as well.
pub(super) fn empty_the_conches(a: &mut Adventure, room: usize) {
    let bounds = a.path.rooms[room].bounds;
    let mut left = 180 * 60;
    loop {
        let here = |body: usize| is_in(bounds, a.arena.structures()[body].bounds());
        // Nor with one that half formed, of what was fired at another.
        let is_empty = |c: Conch, pearls: &[f32]| pearls.is_empty() && a.arena.forming_pearl(c).1 < 0.2;
        let waits =
            |(c, pearls, s): &(Conch, &[f32], Shell)| here(c.body) && !(is_empty(*c, pearls) && *s == Shell::Open);
        let Some((conch, shell)) = a.arena.conches().find(waits).map(|(c, _, s)| (c, s)) else {
            break;
        };
        let (at, (ox, oy)) = (a.arena.structures()[conch.body].center(), outward(conch.mouth));
        a.arena.move_player_to((at.0 - 40.0 * ox, at.1 - 40.0 * oy));
        let fire = [false, shell == Shell::Open];
        a.step(Input { fire, aim: toward(a, at), ..Input::default() });
        left -= 1;
        assert!(left > 0, "seed {}, level {}: a conch never empty", a.seed, a.level);
    }
    let center = a.path.rooms[room].center;
    a.arena.move_player_to(center);
    // What is still in the air goes nowhere.
    (0..360).for_each(|_| drop(a.step(Input::default())));
}

/// Breaks what the furnaces spit, and whoever comes near first.
fn choke_the_furnaces(a: &mut Adventure, bounds: Rect) {
    let furnaces: Vec<_> = a.path.map.furnaces.iter().enumerate().filter(|(_, f)| f.room == bounds).collect();
    for (k, furnace) in furnaces.into_iter().map(|(k, f)| (k, f.clone())).collect::<Vec<_>>() {
        let (mouth, (ux, uy)) = (a.arena.structures()[furnace.body].center(), outward(furnace.spits));
        let stand = (mouth.0 + 125.0 * ux, mouth.1 + 125.0 * uy);
        let mut left = 180 * 60;
        while a.arena.furnaces().nth(k).unwrap().lit < furnace.colors.len() {
            a.arena.move_player_to(stand);
            let ball = a.arena.projectiles().iter().find(|p| p.of_a_furnace() == Some(k)).map(|p| p.color);
            let input = fires_at_who_comes(a, stand).unwrap_or_else(|| Input {
                fire: fires(ball),
                aim: (-ux, -uy),
                ..Input::default()
            });
            a.step(input);
            left -= 1;
            assert!(left > 0, "seed {}, level {}: a furnace never chokes", a.seed, a.level);
        }
    }
}

/// From behind each wagon.
fn stop_the_trains(a: &mut Adventure, bounds: Rect) {
    // But those of iron, that nothing stops and that hold no door.
    let structures = &a.path.map.structures;
    let stops = |k: &usize| {
        let train = &a.path.map.trains[*k];
        train.room == bounds && train.wagons.iter().any(|w| !structures[w.trigger].is_broken())
    };
    for k in (0..a.path.map.trains.len()).filter(stops).collect::<Vec<_>>() {
        for _ in 0..180 * 60 {
            let look = a.arena.trains().nth(k).unwrap();
            let Some(&((x, y), way)) = look.wagons.first() else { break };
            let gone = a.path.map.trains[k].wagons.len() - look.wagons.len();
            let color = a.arena.structures()[a.path.map.trains[k].wagons[gone].trigger].as_trigger().map(|t| t.color);
            let behind = (x - 46.0 * way.cos(), y - 46.0 * way.sin());
            if a.arena.fits(behind.0, behind.1) {
                a.arena.move_player_to(behind);
            }
            a.step(Input { fire: fires(color), aim: toward(a, (x, y)), ..Input::default() });
        }
        assert!(
            a.arena.trains().nth(k).unwrap().wagons.is_empty(),
            "seed {}, level {}: a train keeps its wagons",
            a.seed,
            a.level
        );
    }
}

/// On each pad until the shadow stops, then a little away.
fn set_the_pads_with_stones(a: &mut Adventure, bounds: Rect) {
    for k in (0..a.path.map.cranes.len()).filter(|&k| a.path.map.cranes[k].room == bounds).collect::<Vec<_>>() {
        let pads = a.path.map.cranes[k].pads.clone();
        for (p, (pad, _)) in pads.into_iter().enumerate() {
            let at = middle(pad);
            let mut left = 180 * 60;
            while !a.arena.cranes().nth(k).unwrap().2[p] {
                // On the pad until the shadow stops, then a little away.
                let leaves = matches!(a.arena.cranes().nth(k).unwrap().1, Load::Falls { .. } | Load::Stands { .. });
                let aside = [(40.0, 0.0), (-40.0, 0.0), (0.0, 40.0), (0.0, -40.0)].map(|d| (at.0 + d.0, at.1 + d.1));
                let aside = aside.into_iter().find(|p| a.arena.fits(p.0, p.1));
                a.arena.move_player_to(aside.filter(|_| leaves).unwrap_or(at));
                a.step(Input::default());
                left -= 1;
                assert!(left > 0, "seed {}, level {}: no stone on pad {p}", a.seed, a.level);
            }
        }
        println!("level {}: the pads, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// At the nearest of those who come near where one stands: they would be in the way of the waves, or push one
/// away.
fn fires_at_who_comes(a: &Adventure, stand: (f32, f32)) -> Option<Input> {
    let far = |s: &Structure| (s.center().0 - stand.0).hypot(s.center().1 - stand.1);
    let alive = a.arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken() && far(s) < 100.0);
    let near = alive.min_by(|s, o| far(s).total_cmp(&far(o)))?;
    let fire = if near.color() == Some(SHOT_LEVELS[1]) { [true; 2] } else { fires(near.color()) };
    Some(Input { fire, aim: toward(a, near.center()), ..Input::default() })
}

/// Each from one side of it or the other, while it is down.
fn set_the_hammers(a: &mut Adventure, bounds: Rect) {
    for heads in a.path.map.hammers.clone().into_iter().filter(|h| h.room == bounds).map(|h| h.heads) {
        for i in heads {
            // By what was fired at another.
            if a.arena.structures()[i].is_on() {
                continue;
            }
            let ((x0, y0, x1, y1), (x, y)) = (a.arena.structures()[i].bounds(), a.arena.structures()[i].center());
            let color = a.arena.structures()[i].as_trigger().unwrap().color;
            let far = ((x1 - x0) as f32 / 2.0 + 26.0, (y1 - y0) as f32 / 2.0 + 26.0);
            let beside = [(-far.0, 0.0), (far.0, 0.0), (0.0, -far.1), (0.0, far.1)].map(|d| (x + d.0, y + d.1));
            let beside: Vec<_> = beside.into_iter().filter(|p| a.arena.fits(p.0, p.1)).collect();
            // From one side of it or the other, while it is down; if those who live there push one away, again,
            // firing at them while it is up.
            let set = [false, true].into_iter().flat_map(|minds| beside.iter().map(move |&p| (p, minds))).any(
                |(p, minds)| {
                    a.arena.move_player_to(p);
                    (0..900).any(|_| {
                        let is_down = !a.arena.structures()[i].is_broken();
                        let input = if is_down {
                            Input { fire: fires(Some(color)), aim: toward(a, (x, y)), ..Input::default() }
                        } else {
                            fires_at_who_comes(a, p).filter(|_| minds).unwrap_or_default()
                        };
                        if minds {
                            a.arena.move_player_to(p);
                        }
                        a.step(input).0.triggered.contains(&i)
                    })
                },
            );
            assert!(set, "seed {}, level {}: a hammer is never set", a.seed, a.level);
        }
        println!("level {}: two hammers, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// From where one comes in, by short presses.
fn mix_the_vats(a: &mut Adventure, bounds: Rect) {
    let center = a.path.rooms.iter().find(|r| r.bounds == bounds).expect("a room").center;
    for vat in a.path.map.vats.clone() {
        let at = a.arena.structures()[vat.body].center();
        if !is_in(bounds, a.arena.structures()[vat.body].bounds()) {
            continue;
        }
        a.arena.move_player_to(center);
        let Some(marks) = vat.marks else {
            // One that only spills: blue, red, then both, until it does; from near, the side
            // one comes from, or what is left of a color would mix with the next.
            let (x0, y0, x1, y1) = a.arena.structures()[vat.body].bounds();
            let far = ((x1 - x0) as f32 / 2.0 + 40.0, (y1 - y0) as f32 / 2.0 + 40.0);
            let sides = [(-far.0, 0.0), (far.0, 0.0), (0.0, -far.1), (0.0, far.1)].map(|d| (at.0 + d.0, at.1 + d.1));
            let off = |p: &(f32, f32)| (p.0 - center.0).hypot(p.1 - center.1);
            let near = sides.into_iter().filter(|p| a.arena.fits(p.0, p.1)).min_by(|p, q| off(p).total_cmp(&off(q)));
            a.arena.move_player_to(near.expect("a side of it"));
            for fire in [[true, false], [false, true], [true, true]] {
                let mut left = 180 * 60;
                while a.step(Input { fire, aim: toward(a, at), ..Input::default() }).0.spilled.is_empty() {
                    left -= 1;
                    assert!(left > 0, "seed {}, level {}: it never spills {fire:?}", a.seed, a.level);
                }
                (0..800).for_each(|_| drop(a.step(Input::default())));
            }
            continue;
        };
        let mut presses = 0;
        while !a.arena.structures()[vat.body].is_on() {
            let held = a.arena.structures()[vat.body].columns().unwrap();
            let lacks = [0, 1].map(|k| held[k] < marks[k] - 0.05);
            let fire = [lacks[0], lacks[1] && !lacks[0]];
            a.step(Input { fire, aim: toward(a, at), ..Input::default() });
            (0..300).for_each(|_| drop(a.step(Input::default())));
            presses += 1;
            assert!(presses < 30, "seed {}, level {}: a vat never right, {held:?}", a.seed, a.level);
        }
        println!("level {}: the vat, in {presses} presses", a.level);
    }
}

/// Blue, then red in time.
fn burn_the_vines(a: &mut Adventure, bounds: Rect) {
    for vine in a.path.map.vines.clone().into_iter().filter(|v| v.room == bounds) {
        let lock = a.arena.structures()[vine.root].as_trigger().map(|t| t.lock);
        if !a.arena.structures().iter().any(|s| s.door_lock() == lock) {
            // It opens nothing, once it is cut.
            continue;
        }
        // From before it, or from before its root: whichever sees it.
        let (body, root) = (a.arena.structures()[vine.body].bounds(), a.arena.structures()[vine.root].center());
        let middle = ((body.0 + body.2) as f32 / 2.0, (body.1 + body.3) as f32 / 2.0);
        let far = (root.0 - middle.0).hypot(root.1 - middle.1);
        let before = |by: f32| (middle.0 - by * (root.0 - middle.0) / far, middle.1 - by * (root.1 - middle.1) / far);
        a.arena.move_player_to(before(46.0));
        let mut left = 180 * 60;
        while !a.arena.structures()[vine.root].is_on() {
            let cut = a.arena.structures()[vine.body].is_broken();
            a.step(Input { fire: [!cut, cut], aim: toward(a, root), ..Input::default() });
            left -= 1;
            assert!(left > 0, "seed {}, level {}: a vine never burnt", a.seed, a.level);
        }
    }
}

/// From a place or another, one aim after the other: a mirror sees its back.
fn see_the_birds_from_behind(a: &mut Adventure, bounds: Rect) {
    for bird in a.path.map.vanes.clone().into_iter().filter(|v| v.kind == VaneKind::Bird && v.room == bounds) {
        // From a place or another round it, one aim after the other: a mirror sees its back.
        let aims = (0..32).cycle().take(96).map(|k| (k * 13 % 32) as f32 * std::f32::consts::TAU / 32.0);
        let round = |k: i32| {
            let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            (bird.at.0 + 62.0 * cos, bird.at.1 + 62.0 * sin)
        };
        let found = aims.into_iter().enumerate().any(|(n, angle)| {
            if n % 16 == 0 {
                let mut places = (n as i32 / 16..).map(round);
                let there = places.find(|&(x, y)| a.arena.fits(x, y)).expect("a place");
                a.arena.move_player_to(there);
            }
            let input = Input { fire: [true, false], aim: (angle.cos(), angle.sin()), ..Input::default() };
            (0..270).any(|_| {
                a.step(input);
                a.arena.structures()[bird.tail].is_on()
            })
        });
        assert!(found, "seed {}, level {}: no mirror sees the back of the bird", a.seed, a.level);
        println!("level {}: the bird, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// From 80 cells away, when they draw together.
fn bring_the_flocks_down(a: &mut Adventure, bounds: Rect) {
    for flock in a.path.map.flocks.clone().into_iter().filter(|f| f.room == bounds) {
        let color = a.arena.structures()[flock.first].color();
        let round = (0..16).map(|n| (n as f32 * std::f32::consts::TAU / 16.0).sin_cos());
        let mut places = round.map(|(sin, cos)| (flock.at.0 + 80.0 * cos, flock.at.1 + 80.0 * sin));
        let there = places
            .find(|&(x, y)| is_in(bounds, (x as usize, y as usize, 0, 0)) && a.arena.fits(x, y))
            .expect("a place");
        let mut left = 180 * 120;
        loop {
            let flies = a.arena.flocks().find(|(f, ..)| f.first == flock.first).map(|(_, far, _)| far);
            let Some(far) = flies else { break };
            a.arena.move_player_to(there);
            let fire = if far < SPARROWS_TIGHT + 8.0 { fires(color) } else { [false; 2] };
            a.step(Input { fire, aim: toward(a, flock.at), ..Input::default() });
            left -= 1;
            assert!(left > 0, "seed {}, level {}: a flock never falls", a.seed, a.level);
        }
        println!("level {}: a flock, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// Always behind each, now that it limps.
fn run_behind_the_huts(a: &mut Adventure, bounds: Rect) {
    let huts = a.path.map.vanes.clone().into_iter().enumerate();
    for (k, hut) in huts.filter(|(_, v)| matches!(v.kind, VaneKind::Hut { .. }) && v.room == bounds) {
        // Always behind it, now that it limps.
        let mut left = 180 * 60;
        while !a.arena.structures()[hut.tail].is_on() {
            let now = a.arena.vanes().nth(k).unwrap().0.angle;
            let behind = (hut.at.0 - 80.0 * now.cos(), hut.at.1 - 80.0 * now.sin());
            if a.arena.fits(behind.0, behind.1) {
                a.arena.move_player_to(behind);
            }
            let color = a.arena.structures()[hut.tail].as_trigger().map(|t| t.color);
            a.step(Input { fire: fires(color), aim: toward(a, hut.at), ..Input::default() });
            left -= 1;
            assert!(left > 0, "seed {}, level {}: the hut never shows its door", a.seed, a.level);
        }
        println!("level {}: the hut, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

/// Red until its back is turned, then its own color.
fn frighten_the_lions(a: &mut Adventure, bounds: Rect) {
    let is_a_lion = |k: &usize| a.path.map.vanes[*k].kind == VaneKind::Lion && a.path.map.vanes[*k].room == bounds;
    for k in (0..a.path.map.vanes.len()).filter(is_a_lion).collect::<Vec<_>>() {
        let lion = a.path.map.vanes[k];
        let round = (0..16).map(|n| (n as f32 * std::f32::consts::TAU / 16.0).sin_cos());
        let mut places = round.map(|(sin, cos)| (lion.at.0 + 90.0 * cos, lion.at.1 + 90.0 * sin));
        let there = places
            .find(|&(x, y)| is_in(bounds, (x as usize, y as usize, 0, 0)) && a.arena.fits(x, y))
            .expect("a place");
        let mut left = 180 * 60;
        while !a.arena.structures()[lion.tail].is_on() {
            a.arena.move_player_to(there);
            let flees = a.arena.vanes().nth(k).unwrap().1 == Gusts::Flees;
            a.step(Input { fire: [flees, !flees], aim: toward(a, lion.at), ..Input::default() });
            left -= 1;
            assert!(left > 0, "seed {}, level {}: the lion never shows its tail", a.seed, a.level);
        }
        println!("level {}: the lion, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}
