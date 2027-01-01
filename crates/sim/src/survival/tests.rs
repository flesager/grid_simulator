use super::*;
use crate::arena::Pack;
use crate::arena::Tempo;
use crate::structure::Rect;
use crate::tuning::{BOMBS_AT_START, SHIELD_MOVING, SHIELD_RESTING, SHOT_LEVELS};
use std::collections::HashSet;

mod bot;

/// Where the ship is.
fn ship(a: &Arena) -> (f32, f32) {
    (a.player().x, a.player().y)
}

/// A game on the first drawing of a land.
fn game(land: u32, seed: u64) -> Survival {
    Survival::on(&path_gen::first_field(land, seed).expect("a land"), land, seed, 101)
}

/// The same, where nothing one fires goes anywhere: many times faster.
fn still_game(land: u32, seed: u64, reached: u32) -> Survival {
    let mut s = Survival::on(&path_gen::first_field(land, seed).expect("a land"), land, seed, reached);
    s.field.still_the_waves();
    s
}

/// Every field of a land: each drawing, in each position.
fn grounds_of(land: u32) -> impl Iterator<Item = Map> {
    (0..path_gen::DRAWINGS).flat_map(move |drawing| {
        let poses = [(false, false), (false, true), (true, false), (true, true)];
        poses.map(|(turned, mirrored)| path_gen::ground(land, drawing, turned, mirrored).expect("a land"))
    })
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

/// The heaps of sand of the field, each whole.
fn heaps(s: &Survival) -> Vec<Rect> {
    let mut left: Vec<_> = s.field.sand().map(|b| b.bounds).collect();
    let mut all = Vec::new();
    while let Some(mut heap) = left.pop() {
        while let Some(k) = left.iter().position(|b| b.0 <= heap.2 && b.2 >= heap.0 && b.1 <= heap.3 && b.3 >= heap.1) {
            let b = left.swap_remove(k);
            heap = (heap.0.min(b.0), heap.1.min(b.1), heap.2.max(b.2), heap.3.max(b.3));
        }
        all.push(heap);
    }
    all
}

/// Whoever comes out of a burrow, up to the largest, gets everywhere the ship does, for all that stands
/// there, or may: what stops them leaves gaps.
#[test]
fn in_every_field_there_is_a_way_from_each_burrow_to_everywhere() {
    const SQUARE: usize = 6;
    // Half the width and the height of the largest, the beast of the water.
    const WIDE: (f32, f32) = (9.0, 15.0);
    for (land, map) in lands().flat_map(|land| grounds_of(land).map(move |map| (land, map))) {
        let mut s = Survival::on(&map, land, 1, 101);
        s.field.still_the_waves();
        let a = &s.field;
        let heaps: Vec<Rect> = a.sand().map(|b| b.bounds).collect();
        let lakes: Vec<Rect> = a.ice().map(|b| b.bounds).collect();
        let forgotten: Vec<Rect> = a.forgotten().map(|f| a.structures()[f.body].bounds()).collect();
        let (across, down) = (a.width() / SQUARE, a.height() / SQUARE);
        let place = |k: usize| ((k % across * SQUARE + 3) as f32, (k / across * SQUARE + 3) as f32);
        // They keep that far from what stands there, the water of a melted lake, sand and what comes back too.
        let is_open = |k: usize, (wide, high): (f32, f32)| {
            let (x, y) = place(k);
            let off = |b: &Rect| {
                x + wide <= b.0 as f32 || x - wide >= b.2 as f32 || y + high <= b.1 as f32 || y - high >= b.3 as f32
            };
            let round = [(-wide, -high), (0.0, 0.0), (wide, high), (-wide, high), (wide, -high)];
            round.iter().all(|(dx, dy)| a.fits(x + dx, y + dy)) && heaps.iter().chain(&lakes).chain(&forgotten).all(off)
        };
        let ways: Vec<bool> = (0..across * down).map(|k| is_open(k, WIDE)).collect();
        let start = s.home.1 as usize / SQUARE * across + s.home.0 as usize / SQUARE;
        let (mut reached, mut next) = (vec![false; ways.len()], vec![start]);
        while let Some(k) = next.pop() {
            if ways[k] && !std::mem::replace(&mut reached[k], true) {
                next.extend([k - 1, k + 1, k - across, k + across]);
            }
        }
        // A train does not stay there.
        let hulls: Vec<_> = a.trains().flat_map(|t| t.wagons.into_iter().chain([t.engine])).map(|w| w.0).collect();
        let is_by_a_train = |k: usize| hulls.iter().any(|h| (h.0 - place(k).0).hypot(h.1 - place(k).1) < 30.0);
        let alone = (0..ways.len()).filter(|&k| ways[k] && !reached[k] && !is_by_a_train(k)).count();
        assert_eq!(alone, 0, "places nobody gets to, in land {land}");
        for (burrow, _) in a.burrows() {
            let (dx, dy) = crate::structure::outward(burrow.out);
            let (x, y) = (burrow.at.0 + 20.0 * dx, burrow.at.1 + 20.0 * dy);
            assert!(reached[y as usize / SQUARE * across + x as usize / SQUARE], "land {land}, {:?}", burrow.at);
        }
    }
}

#[test]
fn every_field_keeps_its_laws_in_its_four_positions() {
    for land in lands() {
        let mut all = HashSet::new();
        for map in grounds_of(land) {
            all.insert(format!("{:?}", map.structures));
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
        assert_eq!(all.len(), 4 * path_gen::DRAWINGS, "land {land}: two are alike");
    }
    // Who stands in a heap is as far from its ends as `FIELD_HEAPS_UP` at most.
    let long = |(x0, y0, x1, y1): Rect| ((x1 - x0) as f32).hypot((y1 - y0) as f32);
    for map in grounds_of(5) {
        let longest = heaps(&Survival::on(&map, 5, 1, 101)).into_iter().map(long).fold(0.0, f32::max);
        assert!(longest > 50.0 && longest < crate::tuning::FIELD_HEAPS_UP, "{longest}");
    }
    // And a game may be on any of them.
    let drawn: HashSet<String> =
        (0..60).map(|seed| format!("{:?}", path_gen::field(3, seed).expect("the shore").structures)).collect();
    assert_eq!(drawn.len(), 4 * path_gen::DRAWINGS);
    assert!(path_gen::field(0, 1).is_none() && path_gen::field(11, 1).is_none());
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
        let mut a = Arena::from_map(&path_gen::first_field(1, 5).expect("the village"));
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

/// Those that are alive on the field, by number.
fn alive(s: &Survival) -> Vec<usize> {
    let all = s.field.structures().iter().enumerate();
    all.filter(|(_, e)| e.is_enemy() && !e.is_broken()).map(|(i, _)| i).collect()
}

/// What a land is about is there in each of its drawings: lightning gets to the horns of the storm, and a
/// red lantern is not far from where one starts on the shore.
#[test]
fn each_drawing_has_what_its_land_is_about() {
    for map in grounds_of(6) {
        let (storm, a) = (&map.storms[0], Arena::from_map(&map));
        assert_eq!(storm.horns.len(), 2);
        for &(horn, _) in &storm.horns {
            let (x0, y0, x1, y1) = map.structures[horn].bounds();
            let sides = [(x0 - 1, y0, x1 + 1, y1), (x0, y0 - 1, x1, y1 + 1)];
            let mut blocks = a.leads().map(|lead| lead.bounds);
            assert!(blocks.any(|b| sides.iter().any(|&s| crate::structure::rects_overlap(b, s))), "a dumb horn");
        }
    }
    for map in grounds_of(3) {
        let red = map.lanterns.iter().filter(|l| l.color == SHOT_LEVELS[2]);
        let nearest = red.map(|l| (l.at.0 - map.start.0).hypot(l.at.1 - map.start.1)).fold(f32::MAX, f32::min);
        assert!(nearest < 200.0, "{nearest} cells");
    }
}

/// From where one starts on the shore, blue breaks a green one on the way to the nearest red lantern.
#[test]
fn blue_breaks_green_toward_a_red_lantern_in_both_drawings() {
    for drawing in 0..path_gen::DRAWINGS {
        let map = path_gen::ground(3, drawing, false, false).expect("the shore");
        let home = map.start;
        let ways = [(-90.0, 0.0), (90.0, 0.0), (0.0, -90.0), (0.0, 90.0)];
        let took = ways.map(|(dx, dy)| {
            let mut s = Survival::on(&map, 3, 1, 101);
            let at = ((home.0 + dx - 6.0) as usize, (home.1 + dy - 6.0) as usize);
            let weasel = crate::waves::enemy(EnemyKind::Weasel, at, SHOT_LEVELS[1], 1, 0);
            s.field.add_structure(weasel.with_speed(0.001));
            let i = s.field.structures().len() - 1;
            (0..180 * 8).find(|_| {
                s.field.step(Input { fire: [true, false], aim: (dx, dy), ..Input::default() });
                s.field.structures()[i].is_broken()
            })
        });
        println!("drawing {drawing}: left, right, up, down: {took:?} ticks");
        assert!(took.iter().flatten().count() >= 2, "drawing {drawing}: {took:?}");
    }
}

/// Two that are alive, one in the box of the other.
fn hooked(s: &Survival) -> Option<(usize, usize)> {
    let all = alive(s);
    let boxed = |i: usize| s.field.structures()[i].bounds();
    let with =
        |&(k, i): &(usize, usize)| all[..k].iter().find(|&&o| crate::structure::rects_overlap(boxed(i), boxed(o)));
    all.iter().copied().enumerate().find_map(|one| Some((one.1, *with(&one)?)))
}

/// Sprats, shielded ones and weasels, all in a crowd on one that stays: no shape gets into another, where
/// neither could move any more.
#[test]
fn nobody_hooks_on_another() {
    let all = [
        Pack::Sprats(SHOT_LEVELS[0]),
        Pack::Same(SHOT_LEVELS[1]),
        Pack::Guarded(SHOT_LEVELS[2], SHOT_LEVELS[1]),
        Pack::Toad(SHOT_LEVELS[0]),
        Pack::Sprats(SHOT_LEVELS[2]),
        Pack::Ermines(SHOT_LEVELS[1]),
    ];
    for land in [1, 2] {
        let mut s = still_game(land, 1, 101);
        s.field.add_hull(1000);
        s.field.deal_a_wave(&all, packs::tempo(12));
        for t in 0..180 * 60 {
            s.field.step(Input::default());
            assert_eq!(hooked(&s), None, "land {land}, after {t} ticks");
        }
    }
}

#[test]
fn a_bell_toad_rings_for_those_of_its_color_near_it() {
    for (k, color) in SHOT_LEVELS.into_iter().enumerate() {
        let mut s = game(6, 1);
        s.field.deal_a_wave(&[Pack::Toad(color)], Tempo::default());
        assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 4).1));
        let is_the_toad = |i: &usize| s.field.who_is(*i) == Some((EnemyKind::Toad, false));
        let (toads, weasels): (Vec<usize>, Vec<usize>) = alive(&s).into_iter().partition(is_the_toad);
        let ((x, y), (hx, hy)) = (s.field.structures()[toads[0]].center(), s.home);
        s.field.move_player_to(((x + hx) / 2.0, (y + hy) / 2.0));
        s.field.step(Input::default());
        // One more of its color, far from it, on the way to the middle.
        let far = (hx - x).hypot(hy - y) / 110.0;
        let at = ((x + (hx - x) / far) as usize, (y + (hy - y) / far) as usize);
        s.field.add_structure(crate::waves::enemy(EnemyKind::Weasel, at, color, 1, 0).with_speed(0.0001));
        let last = s.field.structures().len() - 1;
        s.field.break_part(toads[0]);
        (0..180).for_each(|_| drop(s.field.step(Input::default())));
        let took: Vec<f32> = weasels.iter().chain([&last]).map(|&i| s.field.structures()[i].damage()).collect();
        println!("color {k}: {took:?}");
        assert!(took[..3].iter().filter(|&&t| t > 0.9).count() >= 2 && took[3] < 0.7, "color {k}: {took:?}");
    }
}

#[test]
fn the_weasels_of_a_toad_run_once_it_is_dead() {
    let mut s = still_game(6, 1, 101);
    s.field.deal_a_wave(&[Pack::Toad(SHOT_LEVELS[0])], Tempo::default());
    assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 4).1));
    let speed = |s: &Survival, i: usize| match s.field.structures()[i].motion() {
        crate::structure::Motion::Seek { speed } => speed,
        _ => panic!("it seeks"),
    };
    let is_the_toad = |i: &usize| s.field.who_is(*i) == Some((EnemyKind::Toad, false));
    let (toads, weasels): (Vec<usize>, Vec<usize>) = alive(&s).into_iter().partition(is_the_toad);
    assert_eq!((toads.len(), weasels.len()), (1, 3));
    let walks = speed(&s, toads[0]);
    assert!(weasels.iter().all(|&i| speed(&s, i) == walks), "they walk with it");
    s.field.break_part(toads[0]);
    assert!(weasels.iter().all(|&i| speed(&s, i) > 1.3 * walks));
}

#[test]
fn they_run_too_once_it_is_drowned() {
    let mut s = still_game(4, 1, 101);
    s.field.deal_a_wave(&[Pack::Toad(SHOT_LEVELS[0])], Tempo::default());
    assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 4).1));
    let is_the_toad = |i: &usize| s.field.who_is(*i) == Some((EnemyKind::Toad, false));
    let (toads, weasels): (Vec<usize>, Vec<usize>) = alive(&s).into_iter().partition(is_the_toad);
    let speed = |s: &Survival, i: usize| match s.field.structures()[i].motion() {
        crate::structure::Motion::Seek { speed } => speed,
        _ => panic!("it seeks"),
    };
    let walks = speed(&s, toads[0]);
    s.field.sink(toads[0]);
    assert!(s.field.structures()[toads[0]].is_broken());
    assert!(weasels.iter().filter(|&&i| alive(&s).contains(&i)).all(|&i| speed(&s, i) > 1.3 * walks));
}

#[test]
fn an_ermine_changes_its_coat_and_stays_as_hurt() {
    let mut s = still_game(6, 1, 101);
    s.field.add_hull(100);
    s.field.deal_a_wave(&[Pack::Ermines(SHOT_LEVELS[1])], Tempo::default());
    assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 2).1));
    let one = alive(&s)[0];
    s.field.still(one);
    s.field.wound_structure(one, 0.6);
    let mut coats = vec![s.field.structures()[one].color().unwrap()];
    let mut told = None;
    for _ in 0..180 * 16 {
        s.field.step(Input::default());
        let e = &s.field.structures()[one];
        let color = e.color().unwrap();
        if Some(&color) != coats.last() {
            assert_eq!(told, Some(color), "it says which one comes");
            coats.push(color);
        }
        assert!((e.damage() - 0.6).abs() < 1e-3, "{}", e.damage());
        told = s.field.changing_ermines().find(|e| e.body == one).map(|e| e.next);
    }
    let [blue, green, red] = SHOT_LEVELS;
    assert_eq!(coats, [green, red, blue, green]);
}

#[test]
fn two_ermines_never_change_together() {
    let mut s = still_game(6, 1, 101);
    s.field.add_hull(100);
    s.field.deal_a_wave(&[Pack::Ermines(SHOT_LEVELS[0])], Tempo::default());
    assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 2).1));
    let both = alive(&s);
    both.iter().for_each(|&i| s.field.still(i));
    let mut changed = Vec::new();
    for _ in 0..180 * 11 {
        s.field.step(Input::default());
        let now: Vec<_> = s.field.changing_ermines().map(|e| e.body).collect();
        assert!(now.len() < 2);
        changed.extend(now);
    }
    assert!(both.iter().all(|i| changed.contains(i)));
}

#[test]
fn the_sand_heaps_up_again_and_shuts_nobody_in() {
    let mut s = still_game(5, 1, 101);
    s.field.add_hull(1000);
    let heap = crate::structure::middle(s.field.sand().next().expect("a heap").bounds);
    let count = |s: &Survival| s.field.sand().filter(|b| b.state == crate::arena::SandState::Heap).count();
    let all = count(&s);
    // A slot no enemy gets into: it does not last.
    let slot = |a: &mut Arena, half: f32| a.lay_flat(|p| (p.0 - heap.0).abs() < half && (p.1 - heap.1).abs() < 200.0);
    slot(&mut s.field, 5.0);
    assert!(count(&s) < all);
    s.field.move_player_to(heap);
    let hit = |s: &mut Survival| (0..180 * 40).any(|_| s.step(Input::default()).hit);
    assert!(hit(&mut s), "somebody gets there");
    // Between two waves it is as it was, but round the ship.
    s.break_all();
    s.field.heap_up_again();
    assert!(count(&s) < all && s.field.fits(heap.0, heap.1));
    let start = s.home;
    s.field.move_player_to((start.0 + 60.0 * (start.0 - heap.0).signum(), start.1));
    s.field.heap_up_again();
    assert_eq!(count(&s), all);
}

/// A hole in the middle of a heap, with sand or glass all round it, is no fort.
#[test]
fn nobody_digs_in_for_long() {
    for (half, is_glass) in [(6.0, false), (6.0, true), (18.0, false)] {
        let mut s = still_game(5, 1, 101);
        s.field.add_hull(1000);
        let heap = heap_near(&s, s.home);
        if is_glass {
            s.field.turn_to_glass();
        }
        s.field.lay_flat(|p| (p.0 - heap.0).abs() < half && (p.1 - heap.1).abs() < half);
        s.field.move_player_to(heap);
        let flat = |s: &Survival| s.field.sand().filter(|b| b.state == crate::arena::SandState::Litter).count();
        let dug = flat(&s);
        assert!(dug > 0 && s.field.fits(heap.0, heap.1));
        let hit = (0..180 * 40).any(|_| s.step(Input::default()).hit);
        assert!(hit && flat(&s) > 2 * dug, "{half} {is_glass}: {} from {dug}, {hit}", flat(&s));
    }
}

/// The middle of the whole heap nearest to there.
fn heap_near(s: &Survival, there: (f32, f32)) -> (f32, f32) {
    let far = |at: &(f32, f32)| (at.0 - there.0).hypot(at.1 - there.1);
    heaps(s).into_iter().map(crate::structure::middle).min_by(|a, b| far(a).total_cmp(&far(b))).expect("a heap")
}

/// One stands on the rails behind its shield: elsewhere, a train waits for it to go.
#[test]
fn a_train_of_the_forge_shoves_who_is_behind_a_shield() {
    let mut s = still_game(2, 1, 101);
    let engine = |s: &Survival| s.field.trains().next().unwrap().engine;
    let ((x, y), way) = engine(&s);
    // Right before it, shielded from the start.
    let at = ((x + 24.0 * way.cos() - 7.0) as usize, (y + 24.0 * way.sin() - 7.0) as usize);
    let shielded = crate::waves::enemy(EnemyKind::Shielded, at, SHOT_LEVELS[0], 1, SHIELD_MOVING);
    s.field.add_structure(shielded.with_speed(0.001));
    let i = s.field.structures().len() - 1;
    let was = s.field.structures()[i].center();
    let (mut at, mut gone) = ((x, y), 0.0);
    for _ in 0..SHIELD_RESTING - 10 {
        s.field.step(Input::default());
        assert!(s.field.structures()[i].is_shielded());
        let now = engine(&s).0;
        gone += (now.0 - at.0).hypot(now.1 - at.1);
        at = now;
    }
    let one = s.field.structures()[i].center();
    assert!(gone > 60.0, "it waits: {gone} cells");
    assert!((one.0 - was.0).hypot(one.1 - was.1) > 5.0, "nobody shoved it");
}

/// Penned in by a crowd at the edge of the rails, the ship is put wherever there is room: a train does not wait.
#[test]
fn a_train_of_the_forge_finds_room_for_a_ship_that_is_penned_in() {
    let mut s = still_game(2, 1, 101);
    s.field.add_hull(100_000);
    let engine =
        |s: &Survival| s.field.trains().map(|t| t.engine.0).find(|at| at.1 == 297.0 && (618.0..623.0).contains(&at.0));
    assert!((0..180 * 60).any(|_| (s.field.step(Input::default()), engine(&s).is_some()).1), "none comes by");
    // As a long game left them: no room the ways it is shoved first.
    for at in [(628, 270), (617, 277), (614, 255), (615, 266), (627, 259), (639, 264)] {
        let one = crate::waves::enemy(EnemyKind::Weasel, at, SHOT_LEVELS[0], 1, 0);
        s.field.add_structure(one.with_speed(0.001));
    }
    s.field.move_player_to((632.7, 285.0));
    let from = engine(&s).expect("it is there");
    let mut leaps = 0.0f32;
    for _ in 0..60 {
        let was = ship(&s.field);
        s.field.step(Input::default());
        let now = ship(&s.field);
        leaps = leaps.max((now.0 - was.0).hypot(now.1 - was.1));
    }
    assert!(leaps > 5.0, "it was not penned in: {leaps} cells at once");
    let gone = s.field.trains().map(|t| (t.engine.0.0 - from.0).hypot(t.engine.0.1 - from.1)).fold(f32::MAX, f32::min);
    println!("{gone} cells in 60 ticks");
    assert!(gone > 50.0 * crate::tuning::TRAIN_SPEED, "it waits: {gone} cells");
}

#[test]
fn nothing_stops_the_trains_of_the_forge_nor_is_caught_by_them() {
    (0..path_gen::DRAWINGS).for_each(|drawing| trains_go_on(drawing, 1, 2));
}

#[test]
#[ignore = "half an hour of crowds"]
fn nothing_stops_the_trains_for_half_an_hour() {
    (0..path_gen::DRAWINGS).for_each(|drawing| (1..=2).for_each(|seed| trains_go_on(drawing, seed, 15)));
}

/// Crowds as at wave 12, on a ship that goes round with them, then stays: the trains go on through all of it.
fn trains_go_on(drawing: usize, seed: u64, minutes: u32) {
    use crate::tuning::TRAIN_SPEED;
    let map = path_gen::ground(2, drawing, seed.is_multiple_of(2), false).expect("the forge");
    let mut s = Survival::on(&map, 2, seed, 101);
    s.field.still_the_waves();
    s.field.add_hull(100_000);
    let engines = |s: &Survival| s.field.trains().map(|t| t.engine.0).collect::<Vec<_>>();
    assert_eq!(engines(&s).len(), 2);
    let (mut were, mut waits, mut longest) = (engines(&s), [0u32; 2], 0);
    let mut stay: Vec<(usize, (f32, f32), u32)> = Vec::new();
    for t in 0..180 * 60 * minutes {
        let home = s.home;
        // Round and round, over the rails, then still for a while.
        let (sin, cos) = (t as f32 / 900.0).sin_cos();
        let to = (home.0 + 250.0 * cos, home.1 + 130.0 * sin);
        let p = ship(&s.field);
        let goes = if t / 5400 % 2 == 0 { (to.0 - p.0, to.1 - p.1) } else { (0.0, 0.0) };
        s.field.step(Input { move_dir: goes, ..Input::default() });
        if s.field.enemies_left() < 6 && t % 720 == 0 {
            s.field.deal_a_wave(
                &[Pack::Guarded(SHOT_LEVELS[0], SHOT_LEVELS[1]), Pack::Same(SHOT_LEVELS[2])],
                packs::tempo(12),
            );
        }
        if t % 8 == 0 {
            let now = engines(&s);
            for k in 0..2 {
                let gone = (now[k].0 - were[k].0).hypot(now[k].1 - were[k].1);
                waits[k] = if gone < TRAIN_SPEED { waits[k] + 8 } else { 0 };
                longest = longest.max(waits[k]);
            }
            were = now;
        }
        // Who does not get anywhere for long is caught.
        if t % 360 == 0 {
            let near = ship(&s.field);
            let one = |i: usize| (i, s.field.structures()[i].center());
            stay = alive(&s)
                .into_iter()
                .map(one)
                .map(|(i, at)| {
                    let was = stay.iter().find(|w| w.0 == i && (w.1.0 - at.0).hypot(w.1.1 - at.1) < 6.0);
                    let far = (at.0 - near.0).hypot(at.1 - near.1) > 40.0;
                    (i, at, was.filter(|_| far).map_or(0, |w| w.2 + 1))
                })
                .collect();
            assert!(stay.iter().all(|w| w.2 < 5), "drawing {drawing}, seed {seed}, caught for 10 s: {stay:?}");
        }
    }
    println!("drawing {drawing}, seed {seed}: a train waited {longest} ticks at most");
    assert!(longest < 60, "drawing {drawing}, seed {seed}: a train stood for {longest} ticks");
}

/// Nor does a train put one into the box of another, in a late crowd.
#[test]
fn a_train_hooks_nobody_on_another() {
    let map = path_gen::ground(2, 1, false, false).expect("the forge");
    let mut s = Survival::on(&map, 2, 1, 101);
    s.field.still_the_waves();
    s.field.add_hull(100_000);
    for t in 0..180 * 180 {
        // Between two rails, then still.
        let (home, p) = (s.home, ship(&s.field));
        let to = home.0 + 220.0 * (t as f32 / 900.0).sin();
        let goes = if t / 5400 % 2 == 0 { (to - p.0, home.1 - p.1) } else { (0.0, 0.0) };
        s.field.step(Input { move_dir: goes, ..Input::default() });
        if s.field.enemies_left() < 8 && t % 720 == 0 {
            // The next layer of an egg comes out where it was.
            let packs = packs::packs(33, 2, &mut Rng::new(t)).into_iter().filter(|p| *p != Pack::Eggs);
            s.field.deal_a_wave(&packs.collect::<Vec<_>>(), packs::tempo(33));
        }
        assert_eq!(hooked(&s), None, "after {t} ticks");
    }
}

/// The strength of the violet one of a wave.
fn violet_strength(wave: u32) -> f32 {
    let mut s = still_game(2, 1, 101);
    s.field.deal_a_wave(&[Pack::Alone(crate::tuning::VIOLET)], packs::tempo(wave));
    assert!((0..600).any(|_| (s.field.step(Input::default()), alive(&s).len() == 1).1));
    s.field.structures()[alive(&s)[0]].strength().expect("it breaks")
}

#[test]
fn only_what_a_plate_sends_breaks_the_violet_one() {
    use crate::tuning::{VIOLET, VIOLET_ONE};
    let strength = violet_strength(20);
    let any = crate::waves::enemy(EnemyKind::Weasel, (0, 0), VIOLET, 1, 0).strength().expect("it breaks");
    assert!((strength / any - VIOLET_ONE * packs::tempo(20).tough).abs() < 1e-3, "{strength} next to {any}");
    let forge = |drawing: usize| {
        let map = path_gen::ground(2, drawing, true, false).expect("the forge");
        Survival::on(&map, 2, 1, 101)
    };
    let plates = |drawing: usize| -> Vec<_> {
        let s = forge(drawing);
        s.field.structures().iter().filter_map(|p| Some((p.bounds(), p.exchange()?.face))).collect()
    };
    assert_eq!([0, 1].map(|d| plates(d).len()), [4, 4]);
    // Whether it breaks there, and when: aimed at from here, by what `fire` says.
    let breaks = |drawing, ship_at: (f32, f32), one: (f32, f32), aim_at: (f32, f32), fire: fn(u32) -> [bool; 2]| {
        let mut s = forge(drawing);
        s.field.move_player_to(ship_at);
        let weasel = crate::waves::enemy(EnemyKind::Weasel, (one.0 as usize, one.1 as usize), VIOLET, 1, 0);
        s.field.add_structure(weasel.with_speed(0.001).with_strength(strength));
        let i = s.field.structures().len() - 1;
        assert!(s.field.strangers().any(|other| other == (i, VIOLET)));
        let aim = (aim_at.0 - ship_at.0, aim_at.1 - ship_at.1);
        (0..180 * 8).find(|&t| {
            s.field.step(Input { fire: fire(t), aim, ..Input::default() });
            s.field.structures()[i].is_broken()
        })
    };
    // All of the first drawing, and of the second one that looks at the middle and one at the rails.
    let second = plates(1);
    let some = [second[0], second[2]];
    for (drawing, (rect, face)) in plates(0).into_iter().map(|p| (0, p)).chain(some.map(|p| (1, p))) {
        let ((x, y), (dx, dy)) = (crate::structure::middle(rect), crate::structure::outward(face));
        // The ship so far ahead of the plate and aside, the weasel so far ahead of it.
        let places = [(110.0, -40.0, 60.0), (60.0, 0.0, 100.0), (150.0, 30.0, 90.0)];
        for (ahead, aside, one) in places.into_iter().take(if drawing == 0 { 3 } else { 2 }) {
            let from = (x + ahead * dx + aside * dy, y + ahead * dy + aside * dx);
            let took = breaks(drawing, from, (x + one * dx - 6.0, y + one * dy - 6.0), (x, y), |_| [false, true]);
            println!("{drawing} {face:?} {ahead} {aside} {one}: {took:?} ticks");
            assert!(took.is_some_and(|t| t < 180 * 7), "{face:?} {ahead} {aside} {one}: {took:?}");
        }
    }
    let (x, y) = game(2, 1).home;
    let in_turn = |t| [t % 540 < 360, t % 540 >= 180];
    assert_eq!(breaks(0, (x, y), (x + 60.0, y - 6.0), (x + 66.0, y), in_turn), None, "away from them, no key does");
}

#[test]
fn by_night_and_by_the_lamps_of_the_fair() {
    assert_eq!(game(8, 1).field.nights().len(), 1);
    let mut s = still_game(7, 1, 101);
    (0..700).for_each(|_| drop(s.step(Input::default())));
    assert!(s.field.late().is_some());
    // Nothing done before the pit is done again after it.
    s.skip_to_the_boss();
    s.play_until(|_, t| t.moved);
    s.win_the_pit(0);
    s.play_until(|_, t| t.moved);
    assert!(s.field.late().is_none() && s.field.late_track().len() == 0);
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
