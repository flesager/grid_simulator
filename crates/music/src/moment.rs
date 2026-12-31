// SPDX-License-Identifier: GPL-3.0-or-later
//! What the music is told of the game: where it stands (`Moment`), and what
//! just happened (`Accent`). Plain values, in the music's own words: it knows
//! nothing of maps, structures or ticks.

/// How things stand. Told as often as one likes; the music takes it up on its
/// own beats and bars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub scene: Scene,
    /// Chooses the key and the mood of the calm parts: a level, a wave.
    pub level: u32,
    /// How intense the player's fire is, from 0 to 1.
    pub fire: f32,
    /// How pressing the enemies are, from 0 (none) to 1.
    pub enemies: f32,
    /// What is left of the hull, from 1 (whole) to 0.
    pub hull: f32,
    pub boss: Option<Boss>,
    /// What the waves are making ring.
    pub ringing: Option<Ringing>,
    /// A bomb is under way, gathering or going off.
    pub bomb: bool,
    /// How much there is of the calm's own layers, from 0 to 1: chords, bass, beat, tune. A song that comes back.
    pub song: [f32; 4],
}

impl Default for Moment {
    /// The menu, before any game.
    fn default() -> Self {
        Self {
            scene: Scene::Menu,
            level: 0,
            fire: 0.0,
            enemies: 0.0,
            hull: 1.0,
            boss: None,
            ringing: None,
            bomb: false,
            song: [1.0; 4],
        }
    }
}

impl Moment {
    /// The same, every number within its range (a NaN counts as 0).
    pub(crate) fn sane(self) -> Self {
        let within = |v: f32| if v > 0.0 { v.min(1.0) } else { 0.0 };
        Self {
            fire: within(self.fire),
            enemies: within(self.enemies),
            hull: within(self.hull),
            song: self.song.map(within),
            boss: self.boss.map(|b| Boss { near: within(b.near), wear: within(b.wear), ..b }),
            ringing: self
                .ringing
                .map(|r| Ringing { strength: within(r.strength), wear: within(r.wear), ..r })
                .filter(|r| r.strength > 0.0),
            ..self
        }
    }
}

/// Something that takes in the waves of its color, more and more worn: it will
/// break, or go off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ringing {
    pub color: Color,
    /// How hard it is hit, from 0 to 1.
    pub strength: f32,
    /// How near it is to giving way, from 0 to 1.
    pub wear: f32,
}

/// What the player is in front of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// A menu.
    Menu,
    /// A game under way.
    Play,
    /// A game that waits.
    Paused,
    /// The ship is lost.
    Lost,
}

/// A boss on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boss {
    /// Its place in the order the bosses are met: its scale, drum, voice and
    /// theme come from it. Two that follow each other share none of them.
    pub number: u32,
    pub state: BossState,
    /// How near the player it is, from 0 (far) to 1: heard while it sleeps.
    pub near: f32,
    /// How worn it is, from 0 (whole) to 1 (beaten).
    pub wear: f32,
}

/// What a boss is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossState {
    Asleep,
    Fighting,
    /// About to strike.
    Warning,
    Striking,
    Stunned,
    Beaten,
}

/// The colors of the shots, from short to long waves: from high to low notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Blue,
    Green,
    Red,
    Violet,
}

impl Color {
    pub const ALL: [Color; 4] = [Color::Blue, Color::Green, Color::Red, Color::Violet];
}

/// Something that just happened. What the player does is felt at once, by a
/// touch of sound; the rest of it is played on the beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Accent {
    /// A shot of this color.
    Shot(Color),
    /// The same shot, fired again by somebody else: softer, on the other side, and no part of the tune.
    Echoed(Color),
    /// Something broke: how large it was, from 0 to 1.
    Broken { color: Color, size: f32 },
    /// An enemy was destroyed.
    Destroyed(Color),
    /// A projectile was broken in flight.
    ShotDown(Color),
    /// A part of a boss broke.
    Torn(Color),
    /// An exchanger turned a wave of a color into another.
    Exchanged { from: Color, to: Color },
    /// A trigger went on.
    Trigger,
    /// A door opened.
    Opened,
    /// A checkpoint was passed.
    Checkpoint,
    /// A wave of enemies comes.
    Wave,
    /// The player was hit.
    Hit,
    /// The level is completed.
    Completed,
    /// A bomb was dropped: it gathers for so many seconds, then goes off. The
    /// music is there at that very time.
    Bomb { lands_in: f32 },
    /// It goes off now. Nothing more is heard if the music just went off with
    /// it, as it should.
    BombBurst,
    /// In a menu: another line, upward or not.
    Moved { up: bool },
    /// In a menu: a choice was made.
    Chosen,
}
