use super::*;
use crate::arena::Pack;
use crate::arena::Tempo;
use crate::tuning::{BOMBS_AT_START, SHOT_LEVELS};
use std::collections::HashSet;

mod bot;

/// Where the ship is.
fn ship(a: &Arena) -> (f32, f32) {
    (a.player().x, a.player().y)
}

fn game(land: u32, seed: u64) -> Survival {
    Survival::new(land, seed, 101).expect("a field")
}

/// The same, where nothing one fires goes anywhere: many times faster.
fn still_game(land: u32, seed: u64, reached: u32) -> Survival {
    let mut s = Survival::new(land, seed, reached).expect("a field");
    s.field.still_the_waves();
    s
}

impl Survival {
    /// Breaks all that is alive on the field, as waves would.
    fn break_all(&mut self) {
        for i in 0..self.field.structures().len() {
            let s = &self.field.structures()[i];
            if s.is_enemy() && !s.is_broken() {
                self.field.break_part(i);
            }
        }
    }

    /// Plays without a wound, all enemies dead as they come, until that holds.
    fn play_until(&mut self, done: impl Fn(&Self, &Tally) -> bool) -> Tally {
        for _ in 0..180 * 400 {
            self.step(Input::default());
            let tally = self.tally;
            if done(self, &tally) {
                return tally;
            }
            if self.pit.is_none() {
                self.break_all();
            }
        }
        panic!("never, at wave {} in {:?}", self.wave, self.phase);
    }

    /// Breaks all but one, that never gets to the ship.
    fn keep_one_away(&mut self) {
        let alive: Vec<usize> = (0..self.field.structures().len())
            .filter(|&i| self.field.structures()[i].is_enemy() && !self.field.structures()[i].is_broken())
            .collect();
        for (n, &i) in alive.iter().enumerate() {
            if n > 0 {
                self.field.break_part(i);
            } else {
                self.field.still(i);
            }
        }
    }

    /// Beats the boss of the pit at once, having taken so many hits.
    fn win_the_pit(&mut self, hits: u32) {
        let pit = self.pit.as_mut().expect("in the pit");
        pit.wound_player(hits);
        if !pit.is_over() {
            pit.beat_the_boss();
        }
    }
}

#[test]
fn every_field_keeps_its_laws_in_its_four_positions() {
    for land in lands() {
        let mut grounds = HashSet::new();
        for seed in 0..60 {
            let map = path_gen::field(land, seed).unwrap();
            if !grounds.insert(format!("{:?}", map.structures)) {
                continue;
            }
            map.check().unwrap_or_else(|e| panic!("land {land}: {e}"));
            let a = Arena::from_map(&map);
            let (x, y) = ship(&a);
            // Its middle is free, and large.
            let middle = (map.width as f32 / 2.0, map.height as f32 / 2.0);
            assert!((x - middle.0).hypot(y - middle.1) < 40.0, "it starts at {x}, {y} in land {land}");
            assert_eq!(a.burrows().count(), 8, "land {land}");
            for (burrow, _) in a.burrows() {
                let (dx, dy) = crate::structure::outward(burrow.out);
                for far in (8..54).step_by(6) {
                    let at = (burrow.at.0 + dx * far as f32, burrow.at.1 + dy * far as f32);
                    let is_free = [-12.0, 0.0, 12.0].iter().all(|s| a.fits(at.0 + s * dy, at.1 + s * dx));
                    assert!(is_free, "something stands before the burrow at {:?} of land {land}", burrow.at);
                }
            }
        }
        assert_eq!(grounds.len(), 4, "land {land}");
    }
    assert!(!path_gen::has_a_field(0) && !path_gen::has_a_field(11) && path_gen::field(0, 1).is_none());
}

#[test]
fn a_wave_comes_after_a_warning_from_one_burrow_away_from_the_ship() {
    let mut s = still_game(1, 4, 101);
    let mut glows = None;
    let mut came = None;
    for t in 0..180 * 12 {
        s.step(Input::default());
        let lit: Vec<(f32, f32)> = s.arena().burrows().filter(|b| b.1.is_some()).map(|b| b.0.at).collect();
        assert!(lit.len() <= 1, "one at a time");
        if let Some(&at) = lit.first() {
            glows.get_or_insert((t, at));
        }
        if s.arena().enemies_left() > 0 {
            came = Some(t);
            break;
        }
    }
    let ((glows, at), came) = (glows.expect("it glows"), came.expect("they come"));
    assert!((240..300).contains(&(came - glows)), "{} ticks ahead", came - glows);
    let p = s.arena().player();
    assert!((at.0 - p.x).hypot(at.1 - p.y) > 150.0);
}

#[test]
fn a_wave_without_a_wound_gives_a_hull_point_back() {
    let mut s = still_game(1, 2, 101);
    s.field.wound_player(2);
    let tally = s.play_until(|_, t| t.cleared.is_some());
    assert_eq!((tally.cleared, tally.mended, s.arena().player().hull()), (Some(true), true, PLAYER_HULL - 1));
    s.play_until(|s, _| s.field.enemies_left() > 0);
    s.hurt = true;
    let tally = s.play_until(|_, t| t.cleared.is_some());
    assert_eq!((tally.cleared, tally.mended), (Some(false), false));
}

#[test]
fn a_boss_comes_back_and_the_field_waits_as_it_was() {
    let mut s = still_game(4, 3, 101);
    s.play_until(|s, t| s.wave == 10 && t.cleared.is_some());
    let bombs = s.arena().bombs();
    assert_eq!(bombs, BOMBS_AT_START + 1, "that of wave 5");
    let (_, level) = s.medal().expect("its medal shows");
    assert!((31..=34).contains(&level), "one of the first of the land: {level}");
    let field = s.field.tick();
    s.play_until(|_, t| t.moved);
    assert!(matches!(s.phase(), Phase::Pit { level: l } if l == level) && s.level() == level);
    assert!(s.arena().boss().is_some() && s.medal().is_none());
    let score = s.score();
    s.field.wound_player(1);
    s.win_the_pit(2);
    let tally = s.play_until(|_, t| t.beaten.is_some());
    assert_eq!((tally.beaten, s.score()), (Some(level), score + 500));
    let tally = s.play_until(|_, t| t.moved);
    assert_eq!(tally.wave, None);
    assert_eq!((s.arena().player().hull(), s.level()), (PLAYER_HULL - 2, 40), "what happened there is kept");
    assert!(s.arena().is_a_field() && s.field.tick() < field + 3000);
    assert_eq!(s.bosses(), (10, &[level][..]));
    s.play_until(|s, _| s.wave == 11);
}

#[test]
fn the_wave_after_one_that_lasts_is_announced_too() {
    let mut s = still_game(1, 4, 101);
    s.field.add_hull(1000);
    let (mut lit_for, mut waves) = (0, 0);
    for _ in 0..180 * 150 {
        let before = s.field.enemies_left();
        s.step(Input::default());
        waves += u32::from(s.tally().wave.is_some());
        // One of them out of reach never dies: nobody comes unannounced all the same.
        if s.field.enemies_left() > before {
            assert!(lit_for >= 260, "in wave {waves}, lit for {lit_for} ticks");
        }
        lit_for = if s.field.burrows().any(|b| b.1.is_some()) { lit_for + 1 } else { 0 };
        s.keep_one_away();
    }
    assert!(waves >= 2, "{waves}");
}

#[test]
fn who_moves_or_comes_back_from_the_pit_has_not_stayed_in_one_place() {
    let mut s = still_game(1, 3, 101);
    let (x, y) = ship(&s.field);
    let rest = |s: &mut Survival, ticks: u32| (0..ticks).for_each(|_| drop(s.field.step(Input::default())));
    rest(&mut s, 1700);
    s.field.move_player_to((x + 200.0, y));
    rest(&mut s, 2);
    s.field.move_player_to((x, y));
    rest(&mut s, 1000);
    assert!(!s.field.camps());
    rest(&mut s, 1000);
    assert!(s.field.camps());
    s.skip_to_the_boss();
    s.play_until(|_, t| t.moved);
    s.win_the_pit(0);
    s.play_until(|_, t| t.moved);
    assert!(!s.field.camps());
}

#[test]
fn bosses_come_in_the_order_of_the_land() {
    let mut s = game(6, 9);
    for (wave, levels) in [(10, 51..=54), (20, 55..=57), (30, 58..=59), (40, 60..=60), (50, 51..=60)] {
        s.wave = wave;
        let level = s.who_comes_back();
        assert!(levels.contains(&level) && !s.came_back.contains(&level), "{level} after wave {wave}");
        s.came_back.push(level);
    }
    // Those one never beat do not.
    let mut s = Survival::new(6, 9, 53).unwrap();
    s.wave = 40;
    assert!([51, 52].contains(&s.who_comes_back()));
}

#[test]
fn a_crowd_stands_for_a_boss_nobody_beat() {
    let mut s = still_game(1, 3, 1);
    s.skip_to(10);
    let tally = s.play_until(|_, t| t.wave.is_some());
    assert!(tally.no_boss && s.counts_double());
    s.play_until(|_, t| t.cleared.is_some());
    assert!(matches!(s.phase(), Phase::Rest { .. }));
}

#[test]
fn what_breaks_in_a_row_counts_more_and_more() {
    let mut s = still_game(1, 2, 101);
    s.play_until(|s, _| s.field.enemies_left() >= 4);
    let sprats: Vec<usize> = (0..s.field.structures().len())
        .filter(|&i| s.field.structures()[i].is_enemy() && !s.field.structures()[i].is_broken())
        .collect();
    let before = s.score();
    // Two at once, then one soon, then one late.
    for (group, wait) in [(&sprats[..2], 100), (&sprats[2..3], CHAIN_LASTS + 10), (&sprats[3..4], 0)] {
        let events = Events { broken: group.to_vec(), ..Events::default() };
        s.count(&events);
        s.tick += wait;
    }
    assert_eq!(s.score() - before, 10 + 20 + 30 + 10);
    assert_eq!(s.longest_chain(), 3);
    // A bomb counts once each, and stops it.
    let events = Events { broken: sprats[..2].to_vec(), bombed: sprats[..2].to_vec(), ..Events::default() };
    let before = s.score();
    s.count(&events);
    assert_eq!((s.score() - before, s.chain().0), (20, 1));
}

#[test]
fn ice_of_the_field_freezes_again() {
    let mut s = game(4, 5);
    let lake = s.field.ice().map(|b| b.bounds).collect::<Vec<_>>();
    let near = |a: &Arena| a.ice().filter(|b| !b.frozen).count();
    let to = crate::structure::middle(lake[lake.len() / 2]);
    s.field.move_player_to(to);
    let red = Input { fire: [false, true], ..Input::default() };
    for t in 0..180 * 6 {
        let angle = t as f32 / 90.0;
        s.field.step(Input { aim: (angle.cos(), angle.sin()), ..red });
    }
    assert!(near(&s.field) > 100, "{} blocks melt round it", near(&s.field));
    (0..180 * 4).for_each(|_| drop(s.field.step(Input::default())));
    s.field.still_the_waves();
    // Nobody hunts: it freezes again by itself, but not before.
    (0..180 * 8).for_each(|_| drop(s.field.step(Input::default())));
    assert!(near(&s.field) > 60);
    (0..180 * 14).for_each(|_| drop(s.field.step(Input::default())));
    assert_eq!(near(&s.field), 0);
}

#[test]
fn a_lit_lamp_helps_and_a_blue_enemy_blows_it_out() {
    let mut s = game(1, 5);
    let lamp = s.field.lamplights().next().expect("two burn");
    let weasel = |at: (f32, f32), color: f32| {
        crate::waves::enemy(EnemyKind::Weasel, (at.0 as usize, at.1 as usize), color, 1, 0).with_speed(0.001)
    };
    // As far from the ship, by the lamp and away from it.
    let takes = |by_the_lamp: bool| {
        let mut a = Arena::from_map(&Survival::field_of(1, 5).unwrap());
        a.make_a_field(1);
        let at = (lamp.0 - 4.0, lamp.1 + if by_the_lamp { 30.0 } else { 80.0 });
        a.move_player_to((at.0 + 5.0, at.1 + 80.0));
        a.add_structure(weasel(at, SHOT_LEVELS[1]));
        let i = a.structures().len() - 1;
        let both = Input { fire: [true, true], aim: (0.0, -1.0), ..Input::default() };
        (0..180 * 20).find(|_| {
            a.step(both);
            a.structures()[i].is_broken()
        })
    };
    let (lit, dark) = (takes(true).expect("it breaks"), takes(false).expect("it breaks"));
    assert!((lit as f32) < 0.85 * dark as f32, "{lit} ticks by the lamp, {dark} away from it");
    s.field.add_structure(weasel((lamp.0 - 5.0, lamp.1 + 13.0), SHOT_LEVELS[0]));
    s.field.step(Input::default());
    assert!(!s.field.lamplights().any(|l| l == lamp), "blown out");
}

#[test]
fn both_keys_at_once_do_not_do_for_blue() {
    let takes = |fire: fn(u32) -> [bool; 2]| {
        let mut s = game(6, 1);
        let (x, y) = ship(&s.field);
        let weasel = crate::waves::enemy(EnemyKind::Weasel, (x as usize + 80, y as usize - 5), SHOT_LEVELS[0], 1, 0);
        s.field.add_structure(weasel.with_speed(0.001));
        let i = s.field.structures().len() - 1;
        (0..180 * 20).find(|&t| {
            s.field.step(Input { fire: fire(t), aim: (1.0, 0.0), ..Input::default() });
            s.field.structures()[i].is_broken()
        })
    };
    let (blue, both) = (takes(|_| [true, false]).expect("blue breaks blue"), takes(|_| [true, true]).unwrap_or(3600));
    assert!(both > 2 * blue, "{blue} ticks of blue, {both} of both");
    // Nor with one held and the other tapped; but going from a color to the next costs nothing.
    let tapped = takes(|t| [true, t % 90 < 10]).unwrap_or(3600);
    assert!(tapped > 2 * blue, "{blue} ticks of blue, {tapped} with red tapped");
    let after_red = takes(|t| if t < 90 { [false, true] } else { [true, false] }).expect("blue breaks blue");
    assert!(after_red < 90 + blue + 40, "{after_red} ticks after red, {blue} without");
}

#[test]
fn a_shielded_one_comes_with_two_sprats() {
    let mut s = still_game(1, 7, 101);
    let pack = Pack::Guarded(SHOT_LEVELS[2], SHOT_LEVELS[0]);
    s.field.deal_a_wave(&[pack], Tempo::default());
    (0..500).for_each(|_| drop(s.field.step(Input::default())));
    let shields = s.field.structures().iter().filter(|s| s.is_enemy() && s.color() == Some(SHOT_LEVELS[2])).count();
    assert_eq!((s.field.enemies_left(), shields), (3, 1));
}

/// One of each land; all of them in the long tests.
#[test]
fn a_boss_of_each_land_comes_back_in_the_pit() {
    [3, 12, 25, 37, 48, 59, 66, 71, 90, 100].into_iter().for_each(comes_back);
}

#[test]
#[ignore = "a hundred rooms"]
fn every_boss_comes_back_in_the_pit() {
    (1..=LEVELS).for_each(comes_back);
}

/// It is dug, and wakes up as one comes in.
fn comes_back(level: u32) {
    let mut a = pit_of(level);
    a.still_the_waves();
    let to = crate::structure::middle(a.lair_room().expect("a room"));
    let woke = (0..180 * 12).any(|_| {
        let p = ship(&a);
        a.add_hull(1);
        a.step(Input { move_dir: (to.0 - p.0, to.1 - p.1), ..Input::default() }).boss_woke
    });
    assert!(woke, "the boss of level {level} sleeps");
}
