// SPDX-License-Identifier: GPL-3.0-or-later
//! A game told in chapters: what the music would hear of it.

use music::{Accent, Boss, BossState, Color, Moment, Music, Ringing, Scene};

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
    /// What rings with the waves, and how worn it is.
    pub ringing: Option<(Color, (f32, f32))>,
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
    ringing: None,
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

/// The short one: each danger once.
pub fn demo() -> Vec<Chapter> {
    use Accent::*;
    let boss = |title, seconds, state, near, wear| Chapter {
        title,
        seconds,
        boss: Some((CRAB, Fight::Still(state))),
        near,
        wear: (wear, wear),
        ..QUIET
    };
    vec![
        Chapter { title: "calm: exploring, nothing around", seconds: 12.0, ..QUIET },
        Chapter { title: "one enemy comes near", seconds: 9.0, enemies: (0.09, 0.21), ..QUIET },
        Chapter { title: "three enemies come near", seconds: 10.0, enemies: (0.35, 0.53), ..QUIET },
        Chapter {
            title: "many, and both cannons firing",
            seconds: 13.0,
            enemies: (0.7, 0.92),
            fires: &[Color::Green],
            accents: &[
                (4.0, Broken { color: Color::Red, size: 0.3 }),
                (7.0, Hit),
                (10.0, Broken { color: Color::Blue, size: 0.3 }),
            ],
            ..QUIET
        },
        Chapter { title: "all gone: calm again", seconds: 8.0, ..QUIET },
        boss("a boss asleep, nearer and nearer", 6.0, BossState::Asleep, (0.1, 1.0), 0.0),
        boss("it wakes: a breath, then its beat drops", 10.0, BossState::Fighting, (1.0, 1.0), 0.1),
        boss("about to strike", 1.1, BossState::Warning, (1.0, 1.0), 0.3),
        boss("the strike, and the fight goes on", 3.6, BossState::Striking, (1.0, 1.0), 0.3),
        Chapter {
            title: "with blue shots, held",
            fires: &[Color::Blue],
            ..boss("", 4.0, BossState::Fighting, (1.0, 1.0), 0.5)
        },
        boss("about to strike again", 1.1, BossState::Warning, (1.0, 1.0), 0.7),
        boss("the strike", 2.5, BossState::Striking, (1.0, 1.0), 0.7),
        boss("stunned: half as fast", 4.5, BossState::Stunned, (1.0, 1.0), 0.8),
        Chapter { title: "beaten", accents: &[(0.1, Completed)], ..boss("", 7.0, BossState::Beaten, (1.0, 1.0), 1.0) },
    ]
}

/// Every event, one after the other over the calm; then a fight with all of
/// them; then the bomb.
pub fn sounds() -> Vec<Chapter> {
    use Accent::*;
    use Color::*;
    let calm = |title, seconds, accents| Chapter { title, seconds, accents, ..QUIET };
    let fight = |state| Some((CRAB, Fight::Still(state)));
    vec![
        calm("the calm beat, nothing happens", 3.5, &[]),
        calm(
            "1. single shots: blue, green, red, violet",
            5.0,
            &[(0.1, Shot(Blue)), (1.2, Shot(Green)), (2.3, Shot(Red)), (3.4, Shot(Violet))],
        ),
        Chapter {
            ringing: Some((Blue, (0.0, 1.0))),
            ..calm("2. waves landing on something small and blue, more and more worn...", 2.6, &[])
        },
        calm("   ...which breaks", 1.8, &[(0.0, Broken { color: Blue, size: 0.2 })]),
        Chapter { ringing: Some((Red, (0.0, 1.0))), ..calm("3. the same on something large and red...", 2.6, &[]) },
        calm("   ...which breaks", 2.2, &[(0.0, Broken { color: Red, size: 1.0 })]),
        calm("4. an enemy destroyed: green, then blue", 3.2, &[(0.1, Destroyed(Green)), (1.6, Destroyed(Blue))]),
        calm(
            "5. five enemies destroyed in half a second: a roll that climbs",
            3.0,
            &[
                (0.1, Destroyed(Green)),
                (0.2, Destroyed(Red)),
                (0.35, Destroyed(Blue)),
                (0.45, Destroyed(Green)),
                (0.6, Destroyed(Blue)),
            ],
        ),
        calm(
            "6. projectiles broken in flight",
            2.6,
            &[(0.1, ShotDown(Blue)), (0.8, ShotDown(Green)), (1.5, ShotDown(Red))],
        ),
        calm(
            "7. an exchanger: blue into red, then red into blue",
            3.4,
            &[(0.1, Exchanged { from: Blue, to: Red }), (1.7, Exchanged { from: Red, to: Blue })],
        ),
        calm("8. a trigger, then the door it opens", 5.0, &[(0.1, Trigger), (1.1, Opened)]),
        calm("9. a checkpoint", 3.6, &[(0.1, Checkpoint)]),
        calm("10. a wave of enemies is coming", 2.6, &[(0.1, Wave)]),
        calm("11. the hull is hit", 3.4, &[(0.4, Hit)]),
        Chapter { hull: 0.2, ..calm("12. hit again: one point left, thin, with the heart", 4.5, &[(0.4, Hit)]) },
        calm("   the hull is whole again", 1.6, &[]),
        calm("13. a part of a boss breaks", 3.0, &[(0.1, Torn(Green))]),
        Chapter {
            scene: Scene::Menu,
            ..calm(
                "14. a menu: down, down, up, up, up, then the choice",
                3.6,
                &[
                    (0.3, Moved { up: false }),
                    (0.6, Moved { up: false }),
                    (0.9, Moved { up: true }),
                    (1.2, Moved { up: true }),
                    (1.5, Moved { up: true }),
                    (2.2, Chosen),
                ],
            )
        },
        calm("15. the level is completed", 5.5, &[(0.1, Completed)]),
        Chapter { scene: Scene::Lost, hull: 0.0, ..calm("16. the ship is lost", 2.6, &[]) },
        calm("   back at the checkpoint", 2.0, &[]),
        Chapter {
            title: "17. a fight with everything",
            seconds: 14.0,
            enemies: (0.45, 0.75),
            fires: &[Green],
            hull: 0.8,
            ringing: Some((Green, (0.0, 1.0))),
            accents: &[
                (0.1, Wave),
                (1.3, Destroyed(Blue)),
                (2.0, ShotDown(Red)),
                (2.6, Destroyed(Green)),
                (2.7, Destroyed(Green)),
                (3.9, Trigger),
                (4.2, Opened),
                (6.0, Hit),
                (7.2, Exchanged { from: Green, to: Violet }),
                (8.0, Destroyed(Red)),
                (8.1, Destroyed(Blue)),
                (8.2, Destroyed(Blue)),
                (8.3, Destroyed(Green)),
                (9.5, ShotDown(Blue)),
                (9.7, ShotDown(Blue)),
                (11.0, Broken { color: Red, size: 0.8 }),
                (12.6, Destroyed(Green)),
                (13.2, Destroyed(Green)),
            ],
            ..QUIET
        },
        calm("calm again", 2.5, &[]),
        calm("18. the bomb, over the calm: 0.9 s later it goes off", 8.0, &[(0.3, Bomb { lands_in: 0.9 })]),
        Chapter {
            boss: fight(BossState::Fighting),
            near: (1.0, 1.0),
            wear: (0.3, 0.3),
            ..calm("19. a boss wakes, and fights", 6.0, &[])
        },
        Chapter {
            boss: fight(BossState::Fighting),
            near: (1.0, 1.0),
            wear: (0.3, 0.6),
            fires: &[Blue],
            ..calm(
                "    the bomb, over the fight; a part of it breaks",
                7.0,
                &[(0.5, Bomb { lands_in: 0.9 }), (1.5, Torn(Green))],
            )
        },
    ]
}

/// The long one: every color, every accent, two bosses, a loss, a pause.
pub fn tour() -> Vec<Chapter> {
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
            accents: &[(2.0, Broken { color: Blue, size: 0.3 }), (5.0, Trigger), (8.0, Opened), (12.0, Checkpoint)],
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
            accents: &[(3.0, Broken { color: Red, size: 0.3 }), (7.0, Hit), (10.0, Broken { color: Green, size: 0.3 })],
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
            accents: &[(9.0, Hit), (17.0, Broken { color: Blue, size: 0.3 })],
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
        let ringing = c.ringing.map(|(color, wear)| Ringing { color, strength: 1.0, wear: between(wear) });
        // Never given up here.
        Moment {
            scene: c.scene,
            level: c.level,
            fire,
            enemies: between(c.enemies),
            hull: c.hull,
            boss,
            ringing,
            bomb: true,
            song: [1.0; 4],
        }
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
