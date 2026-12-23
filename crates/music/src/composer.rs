// SPDX-License-Identifier: GPL-3.0-or-later
//! What is played, and when. Time goes by slots, a thirty-second note each,
//! 32 in a bar of four beats. At each bar the composer looks at the moment,
//! and settles the tempo, the mood and the chord; then each part (melody,
//! enemies, shots, boss, accents) plays its own notes over them. The parts
//! know nothing of one another: each source of intensity is heard for itself.

mod accents;
mod boss;
mod calm;
mod enemies;
mod shots;

use crate::harmony::{AEOLIAN, CALM_SCALES, IONIAN, Key, PHRASE, Voicing, phrase};
use crate::moment::{Accent, BossState, Moment, Scene};
use crate::rng::Rng;
use crate::synth::{Instrument, LAYERS, Layer, Note};
use crate::tuning::{
    BOSS_HURRY, BOSS_TEMPO, CALM_TEMPO, COMES, DARK_FROM, DARK_UNTIL, ENEMIES_COME, ENEMIES_HURRY, LOST_TEMPO,
    LOST_VEIL, MENU_TEMPO, MENU_VEIL, PAUSED_VEIL, PLAY_VEIL, RELIEF_BARS, TEMPO_CHANGE,
};

/// Slots in a bar, in a beat, in a sixteenth.
pub(crate) const BAR: usize = 32;
const BEAT: usize = 8;
const SIXTEENTH: usize = 2;
/// Slots between two echoes: three sixteenths, which never fall on the beat.
pub(crate) const SLOTS_PER_ECHO: usize = 3 * SIXTEENTH;

/// Something for the synth to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cue {
    Play(Note),
    LetGo(Instrument),
}

/// What a slot asks for. Room for far more than a slot ever needs, and no
/// allocation: what is over is left out.
pub(crate) struct Score {
    cues: [Option<Cue>; 64],
    count: usize,
}

impl Score {
    pub(crate) fn new() -> Self {
        Self { cues: [None; 64], count: 0 }
    }

    fn add(&mut self, cue: Cue) {
        if let Some(place) = self.cues.get_mut(self.count) {
            *place = Some(cue);
            self.count += 1;
        }
    }

    fn let_go(&mut self, instrument: Instrument) {
        self.add(Cue::LetGo(instrument));
    }

    fn play(&mut self, instrument: Instrument, pitch: i32, velocity: f32, length: f32, pan: f32) {
        let velocity = velocity.clamp(0.0, 1.0);
        if velocity > 0.01 {
            self.add(Cue::Play(Note { instrument, pitch, velocity, length, pan }));
        }
    }

    pub(crate) fn cues(&self) -> impl Iterator<Item = Cue> + '_ {
        self.cues[..self.count].iter().flatten().copied()
    }

    pub(crate) fn clear(&mut self) {
        self.count = 0;
    }
}

/// The color of the chords.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Calm,
    /// Many enemies.
    Dark,
    /// A boss is awake: in its own scale.
    Boss,
    /// It has just been beaten, or the level completed.
    Relief,
    Lost,
}

/// What every part needs to know of the bar under way.
struct Now {
    moment: Moment,
    mood: Mood,
    key: Key,
    /// The degree the chord is built on.
    chord: i32,
    /// The slot in the bar, and the bar since the mood last changed.
    slot: usize,
    bar: usize,
    /// How long a sixteenth lasts, in seconds.
    sixteenth: f32,
}

impl Now {
    fn on(&self, slots: usize) -> bool {
        self.slot.is_multiple_of(slots)
    }

    /// The sixteenth of the bar, if this slot starts one.
    fn at_sixteenth(&self) -> Option<usize> {
        self.on(SIXTEENTH).then_some(self.slot / SIXTEENTH)
    }

    fn playing(&self) -> bool {
        self.moment.scene == Scene::Play
    }

    /// The boss's state, once it has a part to play.
    fn boss_state(&self) -> Option<BossState> {
        self.moment.boss.map(|b| b.state)
    }

    fn boss_awake(&self) -> bool {
        self.playing() && self.boss_state().is_some_and(|s| !matches!(s, BossState::Asleep | BossState::Beaten))
    }

    fn boss_stunned(&self) -> bool {
        self.playing() && self.boss_state() == Some(BossState::Stunned)
    }
}

/// The chords of a while: two phrases, in the order A A B A.
#[derive(Clone, Copy)]
struct Form {
    phrases: [[i32; PHRASE]; 2],
    /// The chord under way.
    at: usize,
}

const FORM: [usize; 4] = [0, 0, 1, 0];

/// Where the key goes between two forms, in semitones from the level's: often
/// home, else a fourth or a fifth away.
const AWAY: [i32; 5] = [0, 5, 0, -5, 0];

pub(crate) struct Composer {
    rng: Rng,
    now: Now,
    tempo: f32,
    level: u32,
    form: Form,
    forms: usize,
    /// Bars until the chord changes.
    chord_left: u32,
    voicing: Voicing,
    /// Bars of relief left.
    relief: u32,
    /// The loss of the ship was played: once, whatever screens come and go
    /// before the player is back.
    fell: bool,
    melody: calm::Melody,
    enemies: enemies::Enemies,
    shots: shots::Shots,
    boss: boss::BossPart,
    accents: accents::Accents,
}

impl Composer {
    pub(crate) fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let key = Key { root: 40, scale: CALM_SCALES[0] };
        let now = Now {
            moment: Moment::default(),
            mood: Mood::Calm,
            key,
            chord: 0,
            slot: 0,
            bar: 0,
            sixteenth: 15.0 / MENU_TEMPO,
        };
        Self {
            now,
            tempo: MENU_TEMPO,
            level: 0,
            form: Form { phrases: [phrase(&key, &mut rng), phrase(&key, &mut rng)], at: 0 },
            forms: 0,
            chord_left: 0,
            voicing: Voicing::new(),
            relief: 0,
            fell: false,
            melody: calm::Melody::new(&mut rng),
            enemies: enemies::Enemies::new(),
            shots: shots::Shots::new(),
            boss: boss::BossPart::new(),
            accents: accents::Accents::new(),
            rng,
        }
    }

    pub(crate) fn hear(&mut self, moment: Moment) {
        let (before, after) = (self.now.moment, moment.sane());
        if before.scene == Scene::Lost && after.scene != Scene::Lost {
            self.accents.back();
        }
        if after.scene == Scene::Lost && !self.fell {
            self.accents.lost();
        }
        self.fell = falls_on(self.fell, after.scene);
        let beaten = |m: Moment| m.boss.is_some_and(|b| b.state == BossState::Beaten);
        if beaten(after) && !beaten(before) && before.boss.is_some() {
            self.relieve();
        }
        self.now.moment = after;
    }

    /// Starts over with `moment`, all that happened before forgotten: for music
    /// that nobody hears.
    pub(crate) fn start_over(&mut self, moment: Moment) {
        let (seed, fell) = (self.rng.next_u64(), falls_on(self.fell, moment.scene));
        *self = Self::new(seed);
        self.fell = fell;
        self.now.moment = moment.sane();
    }

    pub(crate) fn accent(&mut self, accent: Accent) {
        match accent {
            Accent::Shot(color) => self.shots.fire(color),
            Accent::Completed => {
                self.relieve();
                self.accents.happen(accent);
            }
            _ => self.accents.happen(accent),
        }
    }

    fn relieve(&mut self) {
        self.relief = RELIEF_BARS;
    }

    /// Seconds a slot lasts.
    pub(crate) fn slot_seconds(&self) -> f32 {
        60.0 / self.tempo / BEAT as f32
    }

    /// How loud each layer should be now, besides its own level.
    pub(crate) fn levels(&self) -> [f32; LAYERS] {
        let (now, m) = (&self.now, &self.now.moment);
        let calm = matches!(now.mood, Mood::Calm | Mood::Relief | Mood::Lost);
        let mut levels = [1.0; LAYERS];
        let mut set = |layer: Layer, level: f32| levels[layer as usize] = level;
        set(Layer::Pad, if now.mood == Mood::Boss { 0.75 } else { 1.0 });
        // The melody makes room for the player's own notes, and for enemies.
        let room = (1.0 - 0.75 * m.fire) * (1.0 - m.enemies).max(0.0);
        set(Layer::Melody, if calm { room } else { 0.0 });
        set(Layer::Enemies, if self.enemies.are_heard() { 0.9 + 0.1 * m.enemies } else { 0.0 });
        // It comes up with its first bar, not before.
        let fights = now.boss_awake() && now.mood == Mood::Boss;
        set(Layer::Boss, if fights { 1.0 } else { m.boss.map_or(0.0, |b| 0.5 * b.near) });
        match m.scene {
            Scene::Play if now.boss_stunned() => {
                // The ground gives way: the beat stops for a while.
                set(Layer::Enemies, 0.15);
                set(Layer::Bass, 0.3);
            }
            Scene::Play => {}
            Scene::Menu => {
                set(Layer::Enemies, 0.0);
                set(Layer::Boss, 0.0);
                set(Layer::Signals, 0.0);
            }
            Scene::Paused | Scene::Lost => {
                set(Layer::Enemies, 0.0);
                set(Layer::Boss, 0.0);
                set(Layer::Signals, 0.0);
                set(Layer::Bass, 0.4);
                set(Layer::Melody, 0.5);
                set(Layer::Shots, 0.4);
            }
        }
        levels
    }

    /// Seconds a layer takes to come up now.
    pub(crate) fn comes_in(&self, layer: usize) -> f32 {
        if layer == Layer::Enemies as usize {
            let (few, many) = ENEMIES_COME;
            return few + (many - few) * self.now.moment.enemies;
        }
        COMES[layer]
    }

    /// Whether a game is under way, neither paused nor lost.
    pub(crate) fn in_play(&self) -> bool {
        self.now.playing()
    }

    /// Where the highs stop now, in hertz.
    pub(crate) fn veil(&self) -> f32 {
        match self.now.moment.scene {
            Scene::Menu => MENU_VEIL,
            Scene::Play => PLAY_VEIL,
            Scene::Paused => PAUSED_VEIL,
            Scene::Lost => LOST_VEIL,
        }
    }

    /// Plays the next slot into `score`.
    pub(crate) fn play(&mut self, score: &mut Score) {
        if self.now.slot == 0 {
            self.start_bar(score);
        }
        self.enemies.play(&self.now, &mut self.rng, score);
        self.melody.play(&self.now, &mut self.rng, score);
        self.boss.play(&self.now, &mut self.rng, score);
        self.shots.play(&self.now, &mut self.rng, score);
        self.accents.play(&self.now, score);
        self.now.slot += 1;
        if self.now.slot == BAR {
            self.now.slot = 0;
            self.now.bar += 1;
        }
    }

    fn start_bar(&mut self, score: &mut Score) {
        let mood = self.mood();
        self.relief = self.relief.saturating_sub(1);
        let goal = self.tempo_wanted(mood);
        self.tempo = goal.clamp(self.tempo / TEMPO_CHANGE, self.tempo * TEMPO_CHANGE);
        self.now.sixteenth = 15.0 / self.tempo;
        if mood != self.now.mood {
            (self.now.mood, self.now.bar, self.chord_left) = (mood, 0, 0);
            self.new_form();
        }
        if self.chord_left == 0 {
            self.next_chord(score);
        }
        self.chord_left -= 1;
    }

    fn mood(&self) -> Mood {
        let m = &self.now.moment;
        // A pause keeps the mood: the same chords go on, veiled.
        if m.scene == Scene::Paused {
            return self.now.mood;
        }
        let dark = if self.now.mood == Mood::Dark { DARK_UNTIL } else { DARK_FROM };
        match m.scene {
            Scene::Lost => Mood::Lost,
            Scene::Play if self.now.boss_awake() => Mood::Boss,
            _ if self.relief > 0 => Mood::Relief,
            Scene::Play if m.enemies > dark => Mood::Dark,
            _ => Mood::Calm,
        }
    }

    fn tempo_wanted(&self, mood: Mood) -> f32 {
        let m = &self.now.moment;
        match (m.scene, mood) {
            (Scene::Menu, _) => MENU_TEMPO,
            (Scene::Lost, _) => LOST_TEMPO,
            (Scene::Paused, _) => self.tempo,
            (_, Mood::Boss) => {
                BOSS_TEMPO + BOSS_HURRY * m.boss.map_or(0.0, |b| b.wear) + 0.3 * ENEMIES_HURRY * m.enemies
            }
            (_, Mood::Relief) => CALM_TEMPO,
            _ => CALM_TEMPO + ENEMIES_HURRY * m.enemies,
        }
    }

    /// New chords, in the key of the mood and the level.
    fn new_form(&mut self) {
        self.level = self.now.moment.level;
        // From a level to the next, up a fourth: no key comes back for long.
        let home = (4 + 5 * (self.level % 12) as i32) % 12;
        let away = if self.now.mood == Mood::Calm { AWAY[self.forms % AWAY.len()] } else { 0 };
        let calm = CALM_SCALES[self.level as usize % CALM_SCALES.len()];
        let theme = self.boss.theme(&self.now.moment);
        let scale = match self.now.mood {
            Mood::Calm => calm,
            Mood::Dark | Mood::Lost => AEOLIAN,
            Mood::Relief => IONIAN,
            Mood::Boss => theme.map_or(AEOLIAN, |t| t.scale),
        };
        self.now.key = Key { root: 36 + (home + away).rem_euclid(12), scale };
        let mut new = || phrase(&self.now.key, &mut self.rng);
        let mut phrases = [new(), new()];
        if let (Mood::Boss, Some(theme)) = (self.now.mood, theme) {
            phrases[0] = theme.chords;
        }
        self.form = Form { phrases, at: 0 };
        self.forms += 1;
    }

    fn next_chord(&mut self, score: &mut Score) {
        // Another level: another key, from the next chord on.
        if self.form.at == FORM.len() * PHRASE || self.level != self.now.moment.level {
            self.new_form();
        }
        let phrase = self.form.phrases[FORM[self.form.at / PHRASE]];
        let (chord, before) = (phrase[self.form.at % PHRASE], self.voicing.pitches);
        self.form.at += 1;
        self.now.chord = chord;
        self.chord_left = if matches!(self.now.mood, Mood::Dark | Mood::Boss) { 1 } else { 2 };
        self.voicing.move_to(&self.now.key, chord, !matches!(self.now.mood, Mood::Boss | Mood::Lost));
        if before != self.voicing.pitches || self.form.at % PHRASE == 1 {
            score.let_go(Instrument::Pad);
            for (v, pitch) in self.voicing.pitches.into_iter().enumerate() {
                let pan = [-0.3, 0.3, -0.1, 0.15][v];
                score.play(Instrument::Pad, pitch, 0.8 + 0.1 * self.rng.around(), 60.0, pan);
            }
        }
    }
}

/// Whether the ship is still lost, on this screen: a pause or a menu does not
/// bring it back.
fn falls_on(fell: bool, scene: Scene) -> bool {
    scene == Scene::Lost || (fell && scene != Scene::Play)
}

#[cfg(test)]
mod tests;
