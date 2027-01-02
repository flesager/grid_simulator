// SPDX-License-Identifier: GPL-3.0-or-later
//! What the music hears of the game: the rules that turn its state and its
//! events into the music's `Moment` and `Accent`s. No sound here (see
//! `audio`), so that they can be tested. What is drawn with the mood of the game asks it too: the
//! waves (`Soundtrack::tension`), the decor of the last land (`Soundtrack::returns`).
//!
//! Fire and enemies are smoothed, just enough for the music not to stop at each
//! lull: it takes them up on its own beats, and must not be late.

use music::{Accent, Boss, BossState, Color, Moment, Ringing, Scene};
use sim::TICKS_PER_SECOND;
use sim::adventure::{LEVELS_A_CHAPTER, Progress, boss_of};
use sim::arena::{Arena, Events};
use sim::boss::Role;
use sim::structure::{Kind, Structure};
use sim::tuning::{BOMB_GROWS, PLAYER_HULL, SHOT_LEVELS, VIOLET};

use crate::play::Play;
use crate::returns::{Returns, recalled, song_of};

/// How much a shot adds to the fire's intensity, by cannon (left, right): red
/// fires three times less often than blue, and counts more. Either, held,
/// settles near 0.6; both, near 0.75.
const SHOT_WEIGHTS: [f32; 2] = [0.12, 0.28];
/// Seconds the fire's intensity takes to fall by two thirds.
const FIRE_FALLS: f32 = 1.5;
/// The same for the enemies' pressure, and for it to rise: an enemy is heard at
/// the next beat, and the beat goes a bar or so after the last one.
const ENEMIES_RISE: f32 = 0.08;
const ENEMIES_FALL: f32 = 0.5;
/// Under this, there is none left.
const ENEMIES_GONE: f32 = 0.015;

/// How tense a fight is, from 0 to 1, for what shows it (see `Soundtrack::tension`): the share of the enemies,
/// of a boss that fights and of how worn it is, and of one's own fire, that is not a fight by itself.
const TENSE_ENEMIES: f32 = 0.85;
const TENSE_BOSS: f32 = 0.35;
const TENSE_STRIKE: f32 = 0.2;
const TENSE_WEAR: f32 = 0.3;
const TENSE_FIRE: f32 = 0.15;
/// It rises with a fight, and lasts a little after it, in seconds.
const TENSION_RISES: f32 = 0.4;
const TENSION_FALLS: f32 = 2.5;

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
/// The least time between two notes of ice that changes.
const ICE_TICKS: u64 = 45;

/// How long the player must be out of the boss's room for the fight to be over
/// for the music, in ticks (1 s): a strike often throws them out.
const LEFT_TICKS: u32 = 180;

/// A structure hit less hard than this does not ring (see `Structure::stress`).
const RINGS_FROM: f32 = 0.15;
/// A structure as large as this, in cells, is as large as can be when it breaks.
const LARGE: f32 = 3600.0;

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
    tension: f32,
    tick: u64,
    /// The tick each cannon fired last at.
    fired: [Option<u64>; 2],
    /// The boss was about to strike at the last tick; it strikes until this one.
    warned: bool,
    strikes_until: u64,
    /// Ticks the player has been out of its room, in a row.
    outside: u32,
    lost: bool,
    /// What of the colors and of the song came back, in the last chapter.
    returns: Returns,
    /// When ice was last heard to change.
    ice_heard_at: u64,
    /// When glass was last heard to break.
    glass_heard_at: u64,
}

impl Soundtrack {
    /// Before the first tick of a game: whether its land is gray, already.
    pub fn of(play: &Play) -> Self {
        Self { returns: Returns::of(play.adventure()), ..Self::default() }
    }

    /// Hears a tick of the game: its state after it, and what happened.
    pub fn tick(&mut self, play: &Play, events: &Events, progress: &Progress) {
        let arena = play.arena();
        if let Some(a) = play.adventure() {
            self.returns.watch(a);
            self.game.song = self.returns.song(a);
        }
        if let Some(s) = play.survival() {
            self.game.song = song_of(s.land(), s.wave());
        }
        self.tick = play.tick();
        self.lost = arena.is_over();
        self.hear_shots(arena, events);
        self.hear_events(play, events, progress);
        self.game.ringing = ringing(arena);
        self.game.enemies = enemies_after(self.game.enemies, pressure(arena));
        self.game.bomb = arena.bomb().is_some();
        self.game.hull = arena.player().hull() as f32 / PLAYER_HULL as f32;
        self.game.level = match play.survival() {
            // The songs of the land, one after the other with the waves; in the pit, that of its boss.
            Some(s) if arena.is_a_field() => {
                (s.land() - 1) * LEVELS_A_CHAPTER + 1 + (s.wave().max(1) - 1) % LEVELS_A_CHAPTER
            }
            _ => play.level().map_or_else(|| arena.waves().map_or(0, |w| w.number()), recalled),
        };
        // The first boss, the second...
        let level = play.level().unwrap_or(0);
        let number = (1..=level).filter(|&l| boss_of(l).is_some()).count() as u32;
        self.game.boss = self.boss(arena, number);
        self.tension = toward(self.tension, tension(&self.game), TENSION_RISES, TENSION_FALLS);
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

    /// How tense the fight is, from 0 (none) to 1: it rises fast and falls slowly.
    pub fn tension(&self) -> f32 {
        self.tension
    }

    /// What of the colors and of the song came back so far.
    pub fn returns(&self) -> &Returns {
        &self.returns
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
        // Those of who does again what one did, and of one's image.
        for shot in events.fired_late.iter().chain(&events.fired_beyond) {
            self.accents.push(Accent::Echoed(color_of(shot.wavelength)));
        }
        for &i in &events.exchanged {
            if let Kind::Exchanger(e) = arena.structures()[i].kind() {
                self.accents.push(Accent::Exchanged { from: color_of(e.input), to: color_of(e.output) });
            }
        }
    }

    fn hear_events(&mut self, play: &Play, events: &Events, progress: &Progress) {
        let (arena, tally) = (play.arena(), play.survival().map(|s| *s.tally()).unwrap_or_default());
        let cleared = tally.cleared == Some(true);
        self.accents.extend(events.broken.iter().filter_map(|&i| breaks(&arena.structures()[i])));
        self.accents.extend(events.shot_down.iter().map(|p| Accent::ShotDown(color_of(p.color))));
        // As its door wants it now, or not any more.
        let tempered = |rightly: bool| {
            let mut now = arena.embers().filter(|e| events.tempered.iter().any(|(body, _)| *body == e.body));
            now.any(|e| e.is_right == rightly)
        };
        // Ice that grows, or that goes, is heard now and then: not each block. So is sand that melts, and
        // rain, or what it left that dries.
        let turned = events.froze + events.melted + events.melted_sand + events.rained + events.dried;
        let ice = turned > 0 && self.tick >= self.ice_heard_at + ICE_TICKS;
        if ice {
            self.ice_heard_at = self.tick;
        }
        // A crack that runs through glass is one sound.
        if events.shattered > 0 && self.tick >= self.glass_heard_at + ICE_TICKS {
            self.glass_heard_at = self.tick;
            self.accents.push(Accent::Broken { color: color_of(SHOT_LEVELS[0]), size: 0.6 });
        }
        // Lightning is one crack, dry: the thunder is gone.
        if events.bolts > 0 {
            self.accents.push(Accent::Broken { color: Color::Violet, size: 1.0 });
        }
        let happened = [
            (!events.triggered.is_empty(), Accent::Trigger),
            (!events.opened.is_empty(), Accent::Opened),
            (
                !events.spilled.is_empty()
                    || tempered(true)
                    || !events.choked.is_empty()
                    || !events.thrown.is_empty()
                    || !events.sung.is_empty()
                    || !events.horns.is_empty()
                    || events.stepped.iter().any(|(_, down)| *down)
                    || events.knocked > 0,
                Accent::Trigger,
            ),
            (
                !events.landed.is_empty()
                    || !events.shut.is_empty()
                    || events.spat
                    || tempered(false)
                    || events.stepped.iter().any(|(_, down)| !*down),
                Accent::Moved { up: false },
            ),
            (progress.checkpoint.is_some() || progress.gift.is_some() || cleared, Accent::Checkpoint),
            // A note for each hull point that comes back.
            (progress.mended, Accent::Moved { up: true }),
            (ice, Accent::Moved { up: events.froze + events.melted_sand + events.rained > 0 }),
            (events.called > 0, Accent::Moved { up: true }),
            (events.hollows_called > 0, Accent::Moved { up: false }),
            (events.leaves_turned > 0, Accent::Chosen),
            (events.crickets_sang > 0, Accent::Echoed(Color::Blue)),
            (events.wave.is_some(), Accent::Wave),
            (events.hit, Accent::Hit),
            (events.bomb_dropped, Accent::Bomb { lands_in: BOMB_GROWS as f32 / TICKS_PER_SECOND as f32 }),
            (events.bomb_burst, Accent::BombBurst),
            (progress.completed || tally.beaten.is_some(), Accent::Completed),
        ];
        self.accents.extend(happened.into_iter().filter(|h| h.0).map(|h| h.1));
    }

    fn boss(&mut self, arena: &Arena, number: u32) -> Option<Boss> {
        let boss = arena.boss()?;
        let warned = std::mem::replace(&mut self.warned, boss.warning_part().is_some());
        self.outside = if arena.in_the_lair() { 0 } else { self.outside.saturating_add(1) };
        let state = if boss.is_beaten() {
            BossState::Beaten
        } else if boss.waking(arena.tick()).is_some() {
            // Its introduction: the music holds its breath.
            BossState::Warning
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
        // The nearest core: it may have several.
        let far = boss.parts(Role::Core).map(|i| distance(arena, part(i).center())).fold(f32::INFINITY, f32::min);
        let near = 1.0 - (far - BOSS_NEAR) / (BOSS_FAR - BOSS_NEAR);
        let breakable = || boss.that_count();
        let worn = |i: usize| if part(i).is_destroyed() { 1.0 } else { part(i).damage() };
        let wear = breakable().map(worn).sum::<f32>() / breakable().count().max(1) as f32;
        Some(Boss { number, state, near: near.clamp(0.0, 1.0), wear })
    }
}

/// How tense it is right now.
fn tension(game: &Moment) -> f32 {
    let boss = game.boss.map_or(0.0, |boss| match boss.state {
        BossState::Asleep | BossState::Beaten => 0.0,
        BossState::Striking => TENSE_BOSS + TENSE_STRIKE + TENSE_WEAR * boss.wear,
        _ => TENSE_BOSS + TENSE_WEAR * boss.wear,
    });
    let fight = TENSE_ENEMIES * game.enemies + boss;
    // One's own fire only adds to a fight.
    (fight + TENSE_FIRE * game.fire * (fight / TENSE_FIRE).min(1.0)).min(1.0)
}

/// How something that breaks is heard.
fn breaks(s: &Structure) -> Option<Accent> {
    let color = color_of(s.color()?);
    if s.is_of_a_boss() {
        return Some(Accent::Torn(color));
    }
    if s.is_enemy() && s.spawner().is_none() {
        return Some(Accent::Destroyed(color));
    }
    let (left, top, right, bottom) = s.bounds();
    let size = ((right - left) * (bottom - top)) as f32 / LARGE;
    Some(Accent::Broken { color, size: size.sqrt().min(1.0) })
}

/// What rings with the waves now: of all that is hit, the nearest to giving
/// way.
fn ringing(arena: &Arena) -> Option<Ringing> {
    let hit = arena.structures().iter().filter(|s| !s.is_broken() && s.stress() > RINGS_FROM).filter_map(|s| {
        let (color, wear) = match s.kind() {
            Kind::Breakable { color, .. } => (color, s.damage()),
            Kind::Trigger(t) if !s.is_on() => (t.color, s.charge()),
            Kind::Trigger(_) | Kind::Exchanger(_) | Kind::Door { .. } | Kind::Gong | Kind::Vat | Kind::Scenery => {
                return None;
            }
        };
        Some(Ringing { color: color_of(color), strength: s.stress(), wear })
    });
    hit.max_by(|a, b| a.wear.total_cmp(&b.wear))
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
    let enemies = arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken());
    // Of an eye, only who is in its room knows.
    let enemies = enemies.filter(|s| !arena.is_of_another_room(s)).map(|s| {
        if s.spawner().is_some() {
            return GENERATOR;
        }
        let near = 1.0 - (distance(arena, s.center()) / FAR).min(1.0);
        ENEMY_FAR + (ENEMY_CLOSE - ENEMY_FAR) * near
    });
    let sum = enemies.sum::<f32>() + PROJECTILE * arena.projectiles().len() as f32;
    1.0 - (-sum / PRESSING).exp()
}

/// The enemies' pressure as heard a tick later, `pressure` being what it is.
fn enemies_after(heard: f32, pressure: f32) -> f32 {
    let after = toward(heard, pressure, ENEMIES_RISE, ENEMIES_FALL);
    if pressure == 0.0 && after < ENEMIES_GONE { 0.0 } else { after }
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
        Play::OpenMap(Box::new(Arena::with_layout((100.0, 150.0), &[block])))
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
    fn a_fight_is_tense_not_ones_own_fire() {
        let calm = Moment { fire: 1.0, ..Moment::default() };
        assert_eq!(tension(&calm), 0.0);
        let few = Moment { enemies: 0.3, ..calm };
        let many = Moment { enemies: 0.9, ..calm };
        assert!(0.1 < tension(&few) && tension(&few) < 0.5 && tension(&many) > 0.8);
        let boss = |state, wear| {
            tension(&Moment { boss: Some(Boss { number: 1, state, near: 1.0, wear }), fire: 0.6, ..calm })
        };
        assert_eq!((boss(BossState::Asleep, 0.0), boss(BossState::Beaten, 1.0)), (0.0, 0.0));
        let (at_first, in_the_end) = (boss(BossState::Fighting, 0.0), boss(BossState::Fighting, 0.9));
        assert!(0.3 < at_first && at_first < in_the_end && in_the_end < boss(BossState::Striking, 0.9));
    }

    #[test]
    fn tension_rises_fast_and_falls_slowly() {
        let ships: Vec<Structure> =
            (0..8).map(|k| Structure::breakable((60 + 40 * k, 20, 71 + 40 * k, 31), 15.0).as_enemy()).collect();
        let mut play = Play::OpenMap(Box::new(Arena::with_layout((30.0, 200.0), &ships)));
        let mut s = Soundtrack::default();
        hold(&mut s, &mut play, [false; 2], TICKS_PER_SECOND as u64);
        let tense = s.tension();
        assert!(tense > 0.4, "{tense}");
        let mut play = open_ground();
        hold(&mut s, &mut play, [false; 2], TICKS_PER_SECOND as u64);
        assert!(s.tension() > 0.5 * tense && s.tension() < tense, "it lasts a little: {}", s.tension());
        hold(&mut s, &mut play, [false; 2], 12 * TICKS_PER_SECOND as u64);
        assert!(s.tension() < 0.02, "{}", s.tension());
    }

    #[test]
    fn the_first_enemy_is_heard_at_once_and_the_last_forgotten_soon() {
        let far = 1.0 - (-ENEMY_FAR / PRESSING).exp();
        let mut heard = 0.0;
        let ticks = |heard: &mut f32, pressure, until: &dyn Fn(f32) -> bool| {
            (0..)
                .take_while(|_| {
                    *heard = enemies_after(*heard, pressure);
                    !until(*heard)
                })
                .count() as f32
                / TICKS_PER_SECOND as f32
        };
        // The beat comes in from 0.02 on.
        let seconds = ticks(&mut heard, far, &|h| h > 0.02);
        assert!(seconds < 0.05, "one far away, after {seconds} s");
        ticks(&mut heard, 0.9, &|h| h > 0.85);
        let seconds = ticks(&mut heard, 0.0, &|h| h == 0.0);
        assert!((0.5..2.5).contains(&seconds), "gone after {seconds} s");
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
        a.skip_introduction();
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
    fn what_breaks_is_heard_for_what_it_is() {
        let block = |side: usize| Structure::breakable((40, 40, 40 + side, 40 + side), SHOT_LEVELS[2]);
        assert_eq!(breaks(&block(12)), Some(Accent::Broken { color: Color::Red, size: 0.2 }));
        assert_eq!(breaks(&block(90)), Some(Accent::Broken { color: Color::Red, size: 1.0 }));
        assert_eq!(breaks(&block(12).as_enemy()), Some(Accent::Destroyed(Color::Red)));
        assert_eq!(breaks(&Structure::scenery((40, 40, 50, 50))), None);
        let play = MapSource::Adventure { seed: 3, level: 2 }.start();
        let arena = play.arena();
        let limb = arena.boss().expect("a boss").parts(Role::Limb).next().expect("a limb");
        assert_eq!(breaks(&arena.structures()[limb]), Some(Accent::Torn(Color::Blue)));
    }

    #[test]
    fn what_is_shot_at_rings_more_and_more_worn_until_it_breaks() {
        let play = |color| {
            let block = Structure::breakable((180, 90, 204, 114), color);
            Play::OpenMap(Box::new(Arena::with_layout((100.0, 102.0), &[block])))
        };
        let shoot = |play: &mut Play, s: &mut Soundtrack| {
            let (events, progress) = play.step(Input { fire: [true, false], aim: (400.0, 102.0), ..Input::default() });
            s.tick(play, &events, &progress);
            s.moment(Scene::Play).ringing
        };
        let (mut blue, mut s) = (play(SHOT_LEVELS[0]), Soundtrack::default());
        let mut worn = Vec::new();
        for _ in 0..1800 {
            worn.extend(shoot(&mut blue, &mut s).map(|r| (r.color, r.wear)));
            if s.accents().any(|a| matches!(a, Accent::Broken { .. })) {
                break;
            }
        }
        assert!(worn.len() > 60 && worn.iter().all(|w| w.0 == Color::Blue), "{} ticks", worn.len());
        assert!(worn.windows(2).all(|w| w[1].1 >= w[0].1) && worn.last().unwrap().1 > 0.8, "more and more");
        assert_eq!(shoot(&mut blue, &mut s), None, "broken, it rings no more");
        // Blue waves on something violet: hardly a sound.
        let (mut violet, mut s) = (play(VIOLET), Soundtrack::default());
        assert!((0..540).all(|_| shoot(&mut violet, &mut s).is_none()));
    }

    #[test]
    fn what_happens_is_told_once() {
        let play = open_ground();
        let mut s = Soundtrack::default();
        let events = Events { hit: true, broken: vec![0], wave: Some(2), ..Events::default() };
        let progress = Progress { checkpoint: Some(1), ..Progress::default() };
        s.tick(&play, &events, &progress);
        let heard: Vec<Accent> = s.accents().collect();
        let broken = Accent::Broken { color: Color::Blue, size: 0.4 };
        assert_eq!(heard, [broken, Accent::Checkpoint, Accent::Wave, Accent::Hit]);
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
        a.skip_introduction();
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
    fn the_music_builds_up_while_a_boss_wakes_then_the_fight_is_on() {
        let mut play = MapSource::Adventure { seed: 3, level: 2 }.start();
        let mut s = Soundtrack::default();
        let Play::Adventure(a) = &mut play else { unreachable!() };
        assert!(a.go_to_boss());
        let mut states = Vec::new();
        for _ in 0..180 * 4 {
            hold(&mut s, &mut play, [false; 2], 1);
            let state = s.moment(Scene::Play).boss.expect("a boss").state;
            if states.last() != Some(&state) {
                states.push(state);
            }
        }
        assert_eq!(states[..2], [BossState::Warning, BossState::Fighting]);
    }

    #[test]
    fn bosses_are_numbered_in_the_order_they_are_met() {
        let number = |level| {
            let mut play = MapSource::Adventure { seed: 3, level }.start();
            let mut s = Soundtrack::default();
            hold(&mut s, &mut play, [false; 2], 1);
            s.moment(Scene::Play).boss.map(|b| b.number)
        };
        assert_eq!([1, 2, 3, 4].map(number), [Some(1), Some(2), Some(3), Some(4)]);
    }
}
