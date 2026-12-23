// SPDX-License-Identifier: GPL-3.0-or-later
//! A game told in chapters: what the music would hear of it.

use music::{Accent, Boss, BossState, Color, Moment, Music, Scene};

/// A while of the game. Numbers go from their first value to the second over
/// the chapter.
#[derive(Clone, Debug)]
pub struct Chapter {
    pub title: &'static str,
    pub seconds: f32,
    pub scene: Scene,
    pub level: u32,
    pub enemies: (f32, f32),
    pub hull: f32,
    /// The colors fired, held for the whole chapter.
    pub fires: &'static [Color],
    pub boss: Option<(u32, Fight)>,
    /// How near it is, how worn.
    pub near: (f32, f32),
    pub wear: (f32, f32),
    /// What happens, and when, in seconds.
    pub accents: &'static [(f32, Accent)],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fight {
    /// The same state all along.
    Still(BossState),
    /// It rests, warns, strikes, again and again.
    Strikes,
}

pub const QUIET: Chapter = Chapter {
    title: "",
    seconds: 10.0,
    scene: Scene::Play,
    level: 2,
    enemies: (0.0, 0.0),
    hull: 1.0,
    fires: &[],
    boss: None,
    near: (0.0, 0.0),
    wear: (0.0, 0.0),
    accents: &[],
};

/// The first and the third of the game's bosses.
const CRAB: u32 = 1;
const DEVOURER: u32 = 3;

/// Seconds between two shots of each cannon, held: as in the game.
fn reload(color: Color) -> f32 {
    match color {
        Color::Blue | Color::Green => 1.0 / 6.0,
        Color::Red => 0.49,
        Color::Violet => 1.2,
    }
}

/// How intense that fire is, once held for a while: about what the game says.
fn intensity(fires: &[Color]) -> f32 {
    match fires.len() {
        0 => 0.0,
        1 => 0.6,
        _ => 0.8,
    }
}

pub fn chapters() -> Vec<Chapter> {
    use Accent::*;
    use Color::*;
    let asleep = Some((CRAB, Fight::Still(BossState::Asleep)));
    let fight = Some((CRAB, Fight::Strikes));
    vec![
        Chapter { title: "the menu", seconds: 14.0, scene: Scene::Menu, level: 0, ..QUIET },
        Chapter { title: "calm: exploring, nothing around", seconds: 40.0, ..QUIET },
        Chapter { title: "blue shots, held", seconds: 8.0, fires: &[Blue], ..QUIET },
        Chapter { title: "calm", seconds: 4.0, ..QUIET },
        Chapter { title: "green shots, both cannons held", seconds: 8.0, fires: &[Green], ..QUIET },
        Chapter { title: "calm", seconds: 4.0, ..QUIET },
        Chapter { title: "red shots, held", seconds: 8.0, fires: &[Red], ..QUIET },
        Chapter { title: "calm", seconds: 4.0, ..QUIET },
        Chapter { title: "violet, from an exchanger", seconds: 8.0, fires: &[Violet], ..QUIET },
        Chapter {
            title: "calm: something breaks at +2 s, a trigger at +5, a door opens at +8, a checkpoint at +12",
            seconds: 18.0,
            accents: &[(2.0, Broken(Blue)), (5.0, Trigger), (8.0, Opened), (12.0, Checkpoint)],
            ..QUIET
        },
        Chapter {
            title: "enemies, no shot: from none to as many as can be",
            seconds: 45.0,
            enemies: (0.0, 1.0),
            accents: &[(0.5, Wave)],
            ..QUIET
        },
        Chapter {
            title: "as many enemies, and both cannons; hit at +7 s",
            seconds: 14.0,
            enemies: (1.0, 1.0),
            fires: &[Green],
            hull: 0.8,
            accents: &[(3.0, Broken(Red)), (7.0, Hit), (10.0, Broken(Green))],
            ..QUIET
        },
        Chapter { title: "the enemies gone, calm comes back", seconds: 14.0, enemies: (0.4, 0.0), ..QUIET },
        Chapter { title: "a sleeping boss gets near", seconds: 16.0, boss: asleep, near: (0.0, 1.0), ..QUIET },
        Chapter {
            title: "it wakes, and strikes every 5 s; no shot",
            seconds: 26.0,
            boss: fight,
            near: (1.0, 1.0),
            ..QUIET
        },
        Chapter {
            title: "the fight, with shots; it wears down",
            seconds: 26.0,
            boss: fight,
            near: (1.0, 1.0),
            wear: (0.2, 0.9),
            fires: &[Blue],
            accents: &[(9.0, Hit), (17.0, Broken(Blue))],
            hull: 0.8,
            ..QUIET
        },
        Chapter {
            title: "stunned",
            seconds: 5.0,
            boss: Some((CRAB, Fight::Still(BossState::Stunned))),
            near: (1.0, 1.0),
            wear: (0.9, 0.9),
            ..QUIET
        },
        Chapter {
            title: "beaten: the level is completed",
            seconds: 22.0,
            boss: Some((CRAB, Fight::Still(BossState::Beaten))),
            wear: (1.0, 1.0),
            accents: &[(0.0, Completed)],
            ..QUIET
        },
        Chapter {
            title: "another level, another boss, awake at once",
            seconds: 30.0,
            level: 6,
            boss: Some((DEVOURER, Fight::Strikes)),
            near: (1.0, 1.0),
            wear: (0.0, 0.6),
            ..QUIET
        },
        Chapter {
            title: "a hull almost gone: the heart",
            seconds: 10.0,
            level: 6,
            hull: 0.2,
            boss: Some((DEVOURER, Fight::Strikes)),
            near: (1.0, 1.0),
            wear: (0.6, 0.6),
            fires: &[Red],
            ..QUIET
        },
        Chapter {
            title: "dead",
            seconds: 7.0,
            scene: Scene::Lost,
            level: 6,
            hull: 0.0,
            boss: Some((DEVOURER, Fight::Still(BossState::Asleep))),
            ..QUIET
        },
        Chapter { title: "back at the checkpoint: calm", seconds: 16.0, level: 6, ..QUIET },
        Chapter { title: "paused", seconds: 6.0, scene: Scene::Paused, level: 6, ..QUIET },
        Chapter { title: "calm again", seconds: 8.0, level: 6, ..QUIET },
    ]
}

/// A chapter being played.
pub struct Story<'a> {
    chapter: &'a Chapter,
}

impl<'a> Story<'a> {
    pub fn new(chapter: &'a Chapter) -> Self {
        Self { chapter }
    }

    /// How things stand, `t` seconds in.
    fn moment(&self, t: f32) -> Moment {
        let c = self.chapter;
        let way = (t / c.seconds).min(1.0);
        let between = |(from, to): (f32, f32)| from + (to - from) * way;
        let boss = c.boss.map(|(number, fight)| {
            // As in the game: a warning of a second, a strike, some rest.
            let state = match (fight, t % 5.0) {
                (Fight::Still(state), _) => state,
                (_, ..3.4) => BossState::Fighting,
                (_, ..4.3) => BossState::Warning,
                _ => BossState::Striking,
            };
            Boss { number, state, near: between(c.near), wear: between(c.wear) }
        });
        // Fire builds up in about a second.
        let fire = intensity(c.fires) * (t / 0.8).min(1.0);
        Moment { scene: c.scene, level: c.level, fire, enemies: between(c.enemies), hull: c.hull, boss }
    }

    /// Plays the chapter, `rate` samples a second, sixty looks at the game a
    /// second.
    pub fn play(&self, music: &mut Music, rate: u32, mut heard: impl FnMut(&Music, [f32; 2])) {
        let mut next_shot = [0.0f32; 4];
        let mut accents = self.chapter.accents.iter().peekable();
        let frames = (self.chapter.seconds * 60.0) as usize;
        for frame in 0..frames {
            let t = frame as f32 / 60.0;
            music.hear(self.moment(t));
            for &color in self.chapter.fires {
                if t >= next_shot[color as usize] {
                    next_shot[color as usize] += reload(color);
                    music.accent(Accent::Shot(color));
                }
            }
            while let Some((_, accent)) = accents.next_if(|(at, _)| t >= *at) {
                music.accent(*accent);
            }
            for _ in 0..rate / 60 {
                let sample = music.next_frame();
                heard(music, sample);
            }
        }
    }
}
