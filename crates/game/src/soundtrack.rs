// SPDX-License-Identifier: GPL-3.0-or-later
//! What the music hears of the game: the rules that turn its state and its
//! events into the music's `Moment` and `Accent`s. No sound here (see
//! `audio`), so that they can be tested.
//!
//! Fire and enemies are smoothed: quick to rise, slow to fall, so that the
//! music neither lags behind a fight nor stops at each lull.

use music::{Accent, Boss, BossState, Color, Moment, Scene};
use sim::TICKS_PER_SECOND;
use sim::adventure::Progress;
use sim::arena::{Arena, Events};
use sim::boss::Role;
use sim::structure::Kind;
use sim::tuning::{PLAYER_HULL, SHOT_LEVELS, VIOLET};

use crate::play::Play;

/// How much a shot adds to the fire's intensity, by cannon (left, right): red
/// fires three times less often than blue, and counts more. Either, held,
/// settles near 0.6; both, near 0.75.
const SHOT_WEIGHTS: [f32; 2] = [0.12, 0.28];
/// Seconds the fire's intensity takes to fall by two thirds.
const FIRE_FALLS: f32 = 1.5;
/// The same for the enemies' pressure, and for it to rise.
const ENEMIES_RISE: f32 = 0.5;
const ENEMIES_FALL: f32 = 3.0;

/// How pressing an enemy is, far away and close; a generator, wherever it is;
/// a projectile. Added up, `PRESSING` of it is a pressure of about two thirds.
const ENEMY_FAR: f32 = 0.35;
const ENEMY_CLOSE: f32 = 1.0;
const GENERATOR: f32 = 0.5;
const PROJECTILE: f32 = 0.15;
const PRESSING: f32 = 4.0;
/// An enemy this far, in cells, is far: a screen away.
const FAR: f32 = 480.0;

/// A boss is as near as can be within the first distance, and not heard
/// past the second, in cells.
const BOSS_NEAR: f32 = 120.0;
const BOSS_FAR: f32 = 600.0;
/// How long a strike lasts for the music, once its warning ends, in ticks.
const STRIKE_TICKS: u64 = 110;

/// How long the player must be out of the boss's room for the fight to be over
/// for the music, in ticks (1 s): a strike often throws them out.
const LEFT_TICKS: u32 = 180;

/// Shots of the two cannons this close, in ticks, blend into green: about the
/// red one's reload.
const BLEND_TICKS: u64 = 90;

/// What the music hears of a game, tick after tick: one for each game, so that
/// nothing of the last one is left.
#[derive(Debug, Default)]
pub struct Soundtrack {
    /// How things stand in the game, whatever screen shows.
    game: Moment,
    accents: Vec<Accent>,
    tick: u64,
    /// The tick each cannon fired last at.
    fired: [Option<u64>; 2],
    /// The boss was about to strike at the last tick; it strikes until this one.
    warned: bool,
    strikes_until: u64,
    /// Ticks the player has been out of its room, in a row.
    outside: u32,
    lost: bool,
}

impl Soundtrack {
    /// Hears a tick of the game: its state after it, and what happened.
    pub fn tick(&mut self, play: &Play, events: &Events, progress: &Progress) {
        let arena = play.arena();
        self.tick = arena.tick();
        self.lost = arena.is_over();
        self.hear_shots(arena, events);
        self.hear_events(arena, events, progress);
        self.game.enemies = toward(self.game.enemies, pressure(arena), ENEMIES_RISE, ENEMIES_FALL);
        self.game.hull = arena.player().hull() as f32 / PLAYER_HULL as f32;
        self.game.level = play.adventure().map_or_else(|| arena.waves().map_or(0, |w| w.number()), |a| a.level());
        // Bosses are met every other level: the first, the second...
        self.game.boss = self.boss(arena, self.game.level / 2);
    }

    /// How things stand, on the screen that shows.
    pub fn moment(&self, scene: Scene) -> Moment {
        match scene {
            // The menu is calm, whatever waits behind it; in the same key.
            Scene::Menu => Moment { level: self.game.level, ..Moment::default() },
            Scene::Play if self.lost => Moment { scene: Scene::Lost, ..self.game },
            _ => Moment { scene, ..self.game },
        }
    }

    /// What happened since the last call.
    pub fn accents(&mut self) -> impl Iterator<Item = Accent> + '_ {
        self.accents.drain(..)
    }

    fn hear_shots(&mut self, arena: &Arena, events: &Events) {
        self.game.fire *= falling(FIRE_FALLS);
        for shot in &events.fired {
            self.fired[shot.cannon] = Some(self.tick);
        }
        let blend = self.fired.iter().all(|at| at.is_some_and(|at| self.tick - at < BLEND_TICKS));
        for shot in &events.fired {
            self.game.fire += SHOT_WEIGHTS[shot.cannon] * (1.0 - self.game.fire);
            let color = if blend { Color::Green } else { color_of(shot.wavelength) };
            self.accents.push(Accent::Shot(color));
        }
        for &i in &events.exchanged {
            if let Kind::Exchanger(e) = arena.structures()[i].kind() {
                self.accents.push(Accent::Shot(color_of(e.output)));
            }
        }
    }

    fn hear_events(&mut self, arena: &Arena, events: &Events, progress: &Progress) {
        let broken = events.broken.iter().filter_map(|&i| arena.structures()[i].color());
        let shot_down = events.shot_down.iter().map(|p| p.color);
        self.accents.extend(broken.chain(shot_down).map(|color| Accent::Broken(color_of(color))));
        let happened = [
            (!events.triggered.is_empty(), Accent::Trigger),
            (!events.opened.is_empty(), Accent::Opened),
            (progress.checkpoint.is_some(), Accent::Checkpoint),
            (events.wave.is_some(), Accent::Wave),
            (events.hit, Accent::Hit),
            (progress.completed, Accent::Completed),
        ];
        self.accents.extend(happened.into_iter().filter(|h| h.0).map(|h| h.1));
    }

    fn boss(&mut self, arena: &Arena, number: u32) -> Option<Boss> {
        let boss = arena.boss()?;
        let warned = std::mem::replace(&mut self.warned, boss.warning_part().is_some());
        self.outside = if arena.in_the_lair() { 0 } else { self.outside.saturating_add(1) };
        let state = if boss.is_beaten() {
            BossState::Beaten
        } else if !boss.is_awake() || self.outside > LEFT_TICKS {
            // Awake, but gone home: it only fights in its room.
            BossState::Asleep
        } else if boss.is_stunned() {
            BossState::Stunned
        } else if self.warned {
            BossState::Warning
        } else {
            // Whatever it warned of, it does now: rush, charge, fire.
            if warned {
                self.strikes_until = self.tick + STRIKE_TICKS;
            }
            if self.tick < self.strikes_until { BossState::Striking } else { BossState::Fighting }
        };
        let part = |i: usize| &arena.structures()[i];
        let core = boss.parts(Role::Core).next();
        let near = core.map_or(0.0, |i| 1.0 - (distance(arena, part(i).center()) - BOSS_NEAR) / (BOSS_FAR - BOSS_NEAR));
        let breakable = || boss.parts(Role::Limb).chain(boss.parts(Role::Core));
        let worn = |i: usize| if part(i).is_broken() { 1.0 } else { part(i).damage() };
        let wear = breakable().map(worn).sum::<f32>() / breakable().count().max(1) as f32;
        Some(Boss { number, state, near: near.clamp(0.0, 1.0), wear })
    }
}

/// The color of the music nearest to a wavelength, in cells.
fn color_of(wavelength: f32) -> Color {
    let [blue, green, red] = SHOT_LEVELS;
    let colors = [(blue, Color::Blue), (green, Color::Green), (red, Color::Red), (VIOLET, Color::Violet)];
    let far = |c: &(f32, Color)| (c.0 - wavelength).abs();
    colors.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("four colors").1
}

/// From the player to a point of the map, in cells.
fn distance(arena: &Arena, (x, y): (f32, f32)) -> f32 {
    (x - arena.player().x).hypot(y - arena.player().y)
}

/// How pressing the enemies are, from 0 (none) to 1: how many, how near, and
/// what a boss has in flight.
fn pressure(arena: &Arena) -> f32 {
    let enemies = arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken()).map(|s| {
        if s.spawner().is_some() {
            return GENERATOR;
        }
        let near = 1.0 - (distance(arena, s.center()) / FAR).min(1.0);
        ENEMY_FAR + (ENEMY_CLOSE - ENEMY_FAR) * near
    });
    let sum = enemies.sum::<f32>() + PROJECTILE * arena.projectiles().len() as f32;
    1.0 - (-sum / PRESSING).exp()
}

/// What is left after a tick of what falls by two thirds in `seconds`.
fn falling(seconds: f32) -> f32 {
    (-1.0 / (seconds * TICKS_PER_SECOND as f32)).exp()
}

/// `value`, a tick closer to `goal`.
fn toward(value: f32, goal: f32, rise: f32, fall: f32) -> f32 {
    goal + (value - goal) * falling(if goal > value { rise } else { fall })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MapSource;
    use sim::arena::Input;
    use sim::structure::Structure;

    /// An open map with one structure, hardly in the way.
    fn open_ground() -> Play {
        let block = Structure::breakable((400, 20, 424, 44), SHOT_LEVELS[0]);
        Play::Survival(Box::new(Arena::with_layout((100.0, 150.0), &[block])))
    }

    /// Plays so many ticks, triggers held: what the music heard.
    fn hold(soundtrack: &mut Soundtrack, play: &mut Play, fire: [bool; 2], ticks: u64) -> Vec<Accent> {
        for _ in 0..ticks {
            let (events, progress) = play.step(Input { fire, ..Input::default() });
            soundtrack.tick(play, &events, &progress);
        }
        soundtrack.accents().collect()
    }

    #[test]
    fn each_cannon_plays_its_color_and_both_play_green() {
        let mut play = open_ground();
        let mut s = Soundtrack::default();
        let blue = hold(&mut s, &mut play, [true, false], 180);
        assert!(blue.len() >= 5 && blue.iter().all(|a| *a == Accent::Shot(Color::Blue)), "{blue:?}");
        hold(&mut s, &mut play, [false; 2], 180);
        let red = hold(&mut s, &mut play, [false, true], 180);
        assert!(red.len() >= 2 && red.iter().all(|a| *a == Accent::Shot(Color::Red)), "{red:?}");
        hold(&mut s, &mut play, [false; 2], 180);
        let green = hold(&mut s, &mut play, [true, true], 360);
        assert!(green.len() >= 12 && green.iter().all(|a| *a == Accent::Shot(Color::Green)), "{green:?}");
    }

    #[test]
    fn fire_rises_fast_and_falls_slowly() {
        let mut play = open_ground();
        let mut s = Soundtrack::default();
        let after = |s: &mut Soundtrack, play: &mut Play, fire, seconds: f32| {
            hold(s, play, fire, (seconds * TICKS_PER_SECOND as f32) as u64);
            s.moment(Scene::Play).fire
        };
        assert_eq!(after(&mut s, &mut play, [false; 2], 0.5), 0.0);
        let one = after(&mut s, &mut play, [true, false], 1.0);
        let held = after(&mut s, &mut play, [true, false], 6.0);
        let both = after(&mut s, &mut play, [true, true], 6.0);
        assert!(one > 0.3 && held > one && both > held && both <= 1.0, "{one}, {held}, {both}");
        let lull = after(&mut s, &mut play, [false; 2], 0.5);
        assert!(lull > 0.6 * both, "a lull does not stop it: {lull}");
        assert!(after(&mut s, &mut play, [false; 2], 8.0) < 0.02);
    }

    #[test]
    fn enemies_press_more_the_more_they_are_and_the_nearer() {
        let press = |places: &[usize]| {
            let ships: Vec<Structure> =
                places.iter().map(|&x| Structure::breakable((x, 20, x + 11, 31), 15.0).as_enemy()).collect();
            pressure(&Arena::with_layout((30.0, 80.0), &ships))
        };
        assert_eq!(press(&[]), 0.0);
        assert!(press(&[400]) < press(&[60]));
        assert!(press(&[60]) < press(&[60, 90]));
        assert!(press(&[60, 90, 120, 150, 180, 210, 240, 270, 300, 330]) > 0.7);
    }

    #[test]
    fn a_wave_of_enemies_is_heard_coming() {
        let mut play = MapSource::Random(3).start();
        let mut s = Soundtrack::default();
        let mut heard = Vec::new();
        while !heard.contains(&Accent::Wave) {
            heard.extend(hold(&mut s, &mut play, [false; 2], 60));
            assert!(play.arena().tick() < 60 * 180, "no wave");
        }
        hold(&mut s, &mut play, [false; 2], 180);
        let m = s.moment(Scene::Play);
        assert!(m.enemies > 0.1 && m.level == 1 && m.boss.is_none(), "{m:?}");
        // In the menu, nothing of it; paused, it stays as it was.
        assert_eq!(s.moment(Scene::Menu), Moment { level: 1, ..Moment::default() });
        assert_eq!(s.moment(Scene::Paused), Moment { scene: Scene::Paused, ..m });
    }

    #[test]
    fn a_boss_warns_strikes_and_fights_on() {
        let mut play = MapSource::Adventure { seed: 3, level: 2 }.start();
        let mut s = Soundtrack::default();
        hold(&mut s, &mut play, [false; 2], 1);
        let boss = s.moment(Scene::Play).boss.expect("a boss at level 2");
        assert_eq!((boss.state, boss.near, boss.wear), (BossState::Asleep, 0.0, 0.0), "far away");
        let Play::Adventure(a) = &mut play else { unreachable!() };
        assert!(a.go_to_boss());
        let mut states = vec![BossState::Asleep];
        for _ in 0..20 * 180 {
            hold(&mut s, &mut play, [false; 2], 1);
            let state = s.moment(Scene::Play).boss.expect("still there").state;
            if states.last() != Some(&state) {
                states.push(state);
            }
        }
        use BossState::*;
        assert!(states.starts_with(&[Asleep, Fighting, Warning, Striking, Fighting]), "{states:?}");
    }

    #[test]
    fn what_happens_is_told_once() {
        let play = open_ground();
        let mut s = Soundtrack::default();
        let events = Events { hit: true, broken: vec![0], wave: Some(2), ..Events::default() };
        let progress = Progress { checkpoint: Some(1), ..Progress::default() };
        s.tick(&play, &events, &progress);
        let heard: Vec<Accent> = s.accents().collect();
        assert_eq!(heard, [Accent::Broken(Color::Blue), Accent::Checkpoint, Accent::Wave, Accent::Hit]);
        s.tick(&play, &Events::default(), &Progress::default());
        assert_eq!(s.accents().count(), 0);
    }

    /// At level 2, in front of its boss, then in the first room.
    #[test]
    fn a_boss_left_behind_sleeps_and_fights_again_on_return() {
        let mut play = MapSource::Adventure { seed: 3, level: 2 }.start();
        let state = |s: &Soundtrack| s.moment(Scene::Play).boss.expect("a boss").state;
        let mut s = Soundtrack::default();
        let Play::Adventure(a) = &mut play else { unreachable!() };
        assert!(a.go_to_boss());
        hold(&mut s, &mut play, [false; 2], 2);
        assert_eq!(state(&s), BossState::Fighting);
        // Out by the way in, away from the boss.
        let arena = play.arena();
        let boss = arena.boss().expect("a boss");
        let core = arena.structures()[boss.parts(Role::Core).next().unwrap()].center();
        let (x, y) = (arena.player().x - core.0, arena.player().y - core.1);
        let away = if x.abs() > y.abs() { (x, 0.0) } else { (0.0, y) };
        let go = |s: &mut Soundtrack, play: &mut Play, move_dir, inside: bool| {
            for _ in 0..20 * 180 {
                if play.arena().in_the_lair() == inside {
                    return true;
                }
                let (events, progress) = play.step(Input { move_dir, ..Input::default() });
                s.tick(play, &events, &progress);
            }
            false
        };
        assert!(go(&mut s, &mut play, away, false), "it never got out");
        assert!(play.arena().boss().is_some_and(|b| b.is_awake()));
        assert_eq!(state(&s), BossState::Fighting, "just out: not yet");
        for _ in 0..200 {
            let (events, progress) = play.step(Input { move_dir: away, ..Input::default() });
            s.tick(&play, &events, &progress);
        }
        assert_eq!(state(&s), BossState::Asleep);
        assert!(go(&mut s, &mut play, (-away.0, -away.1), true), "it never got back");
        hold(&mut s, &mut play, [false; 2], 1);
        assert_ne!(state(&s), BossState::Asleep);
    }

    #[test]
    fn bosses_are_numbered_in_the_order_they_are_met() {
        let number = |level| {
            let mut play = MapSource::Adventure { seed: 3, level }.start();
            let mut s = Soundtrack::default();
            hold(&mut s, &mut play, [false; 2], 1);
            s.moment(Scene::Play).boss.map(|b| b.number)
        };
        assert_eq!([2, 4, 6].map(number), [Some(1), Some(2), Some(3)]);
    }
}
