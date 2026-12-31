// SPDX-License-Identifier: GPL-3.0-or-later
//! What is played, and when. Time goes by slots, a thirty-second note each,
//! 32 in a bar of four beats. At each bar the composer looks at the moment,
//! and settles the tempo, the mood and the chord; then each part (enemies,
//! melody, boss, shots, gestures) plays its own notes over them. The parts know
//! next to nothing of one another: each source of intensity is heard for
//! itself. What they play is written in `style.rs`.

mod bomb;
mod boss;
mod calm;
mod drums;
mod enemies;
mod gestures;
mod shots;

use crate::effects::{FLOOR, Opening, WIDE_OPEN};
use crate::harmony::{AEOLIAN, Key, PHRASE, Voicing};
use crate::moment::{Accent, Boss, BossState, Moment, Scene};
use crate::rng::Rng;
use crate::style::{
    BOSS_TEMPO, CALM_SCALES, CALM_TEMPO, CHORD_BARS, CROWD_TEMPO, DARK_SCALE, LOOPS, LOST_TEMPO, MENU_TEMPO,
    RELIEF_SCALE, SWING,
};
use crate::synth::{Drum, Instrument, LAYERS, Layer, Note};
use crate::tuning::{
    COMES, DARK_FROM, DARK_UNTIL, HEART_FROM, LOST_VEIL, MENU_VEIL, PAUSED_VEIL, PLAY_VEIL, RELIEF_BARS, SUCKED,
    TEMPO_CHANGE, THIN,
};

/// Slots in a bar, in a beat, in a sixteenth.
pub(crate) const BAR: usize = 32;
pub(crate) const BEAT: usize = 8;
const SIXTEENTH: usize = 2;
/// The lowest note played.
const LOWEST: i32 = 28;

/// Something for the synth to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cue {
    Play(Note),
    LetGo(Instrument),
    /// The last `slots` just heard, so many times more.
    Repeat {
        slots: usize,
        times: usize,
    },
    /// The music slows down to a stop in so many seconds, like a tape.
    StopTape(f32),
}

/// What a slot asks for. Room for far more than a slot ever needs, and no
/// allocation: what is over is left out.
pub(crate) struct Score {
    cues: [Option<Cue>; 64],
    count: usize,
    /// Written instead of a note that was left out.
    nowhere: Note,
    was_left_out: bool,
}

impl Score {
    pub(crate) fn new() -> Self {
        let nowhere = Note {
            layer: Layer::Accents,
            instrument: Instrument::Ping,
            pitch: 60,
            from: 60,
            velocity: 0.0,
            length: 0.0,
            pan: 0.0,
            open: 0.0,
        };
        Self { cues: [None; 64], count: 0, nowhere, was_left_out: true }
    }

    fn add(&mut self, cue: Cue) {
        self.was_left_out = self.count == self.cues.len();
        if !self.was_left_out {
            self.cues[self.count] = Some(cue);
            self.count += 1;
        }
    }

    fn let_go(&mut self, instrument: Instrument) {
        self.add(Cue::LetGo(instrument));
    }

    /// A note, in the middle; `last` to say more of it.
    fn sing(&mut self, layer: Layer, instrument: Instrument, pitch: i32, velocity: f32, length: f32) {
        let velocity = velocity.clamp(0.0, 1.0);
        self.was_left_out = true;
        if velocity > 0.01 {
            self.add(Cue::Play(Note { layer, instrument, pitch, from: pitch, velocity, length, pan: 0.0, open: 0.0 }));
        }
    }

    /// The note just played.
    fn last(&mut self) -> &mut Note {
        match self.count.checked_sub(1).and_then(|k| self.cues[k].as_mut()) {
            Some(Cue::Play(note)) if !self.was_left_out => note,
            _ => &mut self.nowhere,
        }
    }

    fn strike(&mut self, layer: Layer, drum: Drum, pitch: i32, velocity: f32, pan: f32) {
        self.sing(layer, Instrument::Drum(drum), pitch, velocity, 0.1);
        self.last().pan = pan;
    }

    /// A breath that rises for so many seconds.
    fn rise(&mut self, layer: Layer, velocity: f32, seconds: f32) {
        self.sing(layer, Instrument::Drum(Drum::Riser), 0, velocity, seconds);
    }

    /// The siren, from a pitch to another.
    fn slide(&mut self, layer: Layer, from: i32, to: i32, velocity: f32, seconds: f32) {
        self.sing(layer, Instrument::Siren, to, velocity, seconds);
        self.last().from = from;
    }

    /// The beat stutters: so many slots, so many times.
    fn repeat(&mut self, (slots, times): (usize, usize)) {
        self.add(Cue::Repeat { slots, times });
    }

    fn stop_tape(&mut self, seconds: f32) {
        self.add(Cue::StopTape(seconds));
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
    /// The notes of the sustained chord.
    voicing: [i32; crate::harmony::VOICES],
    /// How open the filters are, from -1 to 1: it comes and goes over many
    /// bars.
    sweep: f32,
    /// A boss has just woken: a bar of waiting before its beat.
    waking: bool,
    /// The beat holds its breath: a boss wakes, or is about to strike.
    held: bool,
    /// Half as fast: a boss is stunned.
    half: bool,
    /// Something that happened has this sixteenth: the riffs leave it free.
    given_up: bool,
    /// A bomb gathers; it has just gone off, and the whole beat plays.
    charging: bool,
    surge: bool,
}

impl Now {
    fn on(&self, slots: usize) -> bool {
        self.slot.is_multiple_of(slots)
    }

    /// The sixteenth of the bar, if this slot starts one.
    fn at_sixteenth(&self) -> Option<usize> {
        self.on(SIXTEENTH).then_some(self.slot / SIXTEENTH)
    }

    /// The pitch of a step above the chord's root, that one within the octave
    /// over `from`.
    fn low(&self, from: i32, step: i32) -> i32 {
        let chord = self.key.pitch(self.chord);
        let pitch = from + (chord - from).rem_euclid(12) + self.key.pitch(self.chord + step) - chord;
        if pitch < LOWEST { pitch + 12 } else { pitch }
    }

    /// A game is under way, maybe paused: the beat goes on behind the veil.
    fn playing(&self) -> bool {
        matches!(self.moment.scene, Scene::Play | Scene::Paused)
    }

    /// How dense the beat is, from 0 to 1: the enemies', or as after a bomb.
    fn pressure(&self) -> f32 {
        if self.surge { self.moment.enemies.max(0.95) } else { self.moment.enemies }
    }

    fn fallen(&self) -> bool {
        self.moment.scene == Scene::Lost
    }

    /// The boss's state, once it has a part to play.
    fn boss_state(&self) -> Option<BossState> {
        self.moment.boss.map(|b| b.state)
    }

    fn boss_awake(&self) -> bool {
        self.playing() && self.boss_state().is_some_and(|s| !matches!(s, BossState::Asleep | BossState::Beaten))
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
    /// Slots until a boss that has just woken lets its beat drop.
    drop_in: Option<usize>,
    /// The bar starts again at the next slot: a strike is a first beat.
    strikes: bool,
    since_restart: usize,
    /// How muffled the music was a slot ago.
    muffled: f32,
    sweep_goal: f32,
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
    gestures: gestures::Gestures,
    bomb: bomb::Bomb,
    /// The chord comes home at the next beat.
    resolves: bool,
}

impl Composer {
    pub(crate) fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let now = Now {
            moment: Moment::default(),
            mood: Mood::Calm,
            key: Key { root: 40, scale: CALM_SCALES[0] },
            chord: 0,
            slot: 0,
            bar: 0,
            sixteenth: 15.0 / MENU_TEMPO,
            voicing: Voicing::new().pitches,
            sweep: 0.0,
            waking: false,
            held: false,
            half: false,
            given_up: false,
            charging: false,
            surge: false,
        };
        Self {
            now,
            tempo: MENU_TEMPO,
            drop_in: None,
            strikes: false,
            since_restart: BAR,
            muffled: 0.0,
            sweep_goal: 0.0,
            level: 0,
            form: Form { phrases: [LOOPS[0]; 2], at: 0 },
            forms: 0,
            chord_left: 0,
            voicing: Voicing::new(),
            relief: 0,
            fell: false,
            melody: calm::Melody::new(&mut rng),
            enemies: enemies::Enemies::new(),
            shots: shots::Shots::new(),
            boss: boss::BossPart::new(),
            gestures: gestures::Gestures::new(),
            bomb: bomb::Bomb::new(),
            resolves: false,
            rng,
        }
    }

    pub(crate) fn hear(&mut self, moment: Moment) {
        let (before, mut after) = (self.now.moment, moment.sane());
        if after.scene == Scene::Paused {
            // What was about to happen waits: its suspense would last for ever.
            let state = |s| if matches!(s, BossState::Warning | BossState::Striking) { BossState::Fighting } else { s };
            after.boss = after.boss.map(|b| Boss { state: state(b.state), ..b });
        }
        if before.scene == Scene::Lost && after.scene != Scene::Lost {
            self.gestures.back();
        }
        if after.scene == Scene::Lost && !self.fell {
            self.gestures.lost();
        }
        self.fell = falls_on(self.fell, after.scene);
        if !matches!(after.scene, Scene::Play | Scene::Paused) {
            self.bomb.forget();
        }
        // Gone before it went off: the player came back elsewhere.
        if before.bomb && !after.bomb && self.bomb.charges() {
            self.bomb.forget();
        }
        let beaten = |m: Moment| m.boss.is_some_and(|b| b.state == BossState::Beaten);
        if beaten(after) && !beaten(before) && before.boss.is_some() {
            self.relieve();
        }
        let awake = self.now.boss_awake();
        self.now.moment = after;
        match (awake, self.now.boss_awake()) {
            (false, true) => self.drop_in = Some(BAR),
            (true, false) => self.drop_in = None,
            _ => {}
        }
        let state = |m: Moment| m.boss.map(|b| b.state);
        if state(before) == Some(BossState::Warning) && state(after) == Some(BossState::Striking) {
            self.strikes = true;
        }
    }

    /// Starts over with `moment`, all that happened before forgotten: for music
    /// that nobody hears.
    pub(crate) fn start_over(&mut self, moment: Moment) {
        let (seed, fell) = (self.rng.next_u64(), falls_on(self.fell, moment.scene));
        *self = Self::new(seed);
        self.fell = fell;
        self.now.moment = moment.sane();
    }

    /// Something happens: what must be heard of it at once is written to
    /// `score`. True if the slots start again from now.
    pub(crate) fn accent(&mut self, accent: Accent, score: &mut Score) -> bool {
        let slot = self.even_slot_seconds();
        if let Accent::Shot(color) = accent {
            self.shots.fire(color);
        }
        let held = matches!(accent, Accent::Shot(color) if self.shots.is_held(color, slot));
        self.gestures.touch(accent, &self.now, held, score);
        self.gestures.happen(accent);
        match accent {
            Accent::Completed => self.relieve(),
            Accent::Checkpoint => self.resolves = true,
            Accent::Bomb { lands_in } if self.now.moment.scene == Scene::Play => {
                // Its beat drops with the bomb, if a boss was waking.
                self.drop_in = None;
                return self.bomb.drop_now(lands_in, slot);
            }
            Accent::BombBurst if self.now.moment.scene == Scene::Play => {
                self.drop_in = None;
                return self.bomb.burst_now();
            }
            _ => {}
        }
        false
    }

    fn relieve(&mut self) {
        self.relief = RELIEF_BARS;
    }

    /// Seconds the slot just played lasts: with swing, the second sixteenth of
    /// each pair comes late.
    pub(crate) fn slot_seconds(&self) -> f32 {
        if let Some(seconds) = self.bomb.slot_seconds() {
            return seconds;
        }
        let first = (self.now.slot + BAR - 1) % (2 * SIXTEENTH) < SIXTEENTH;
        self.even_slot_seconds() * if first { 1.0 + SWING } else { 1.0 - SWING }
    }

    /// The same, on average.
    pub(crate) fn even_slot_seconds(&self) -> f32 {
        60.0 / self.tempo / BEAT as f32
    }

    pub(crate) fn tempo(&self) -> f32 {
        self.tempo
    }

    /// How loud each layer should be now, besides its own level.
    pub(crate) fn levels(&self) -> [f32; LAYERS] {
        let (now, m) = (&self.now, &self.now.moment);
        let near = m.boss.map_or(0.0, |b| b.near);
        let mut levels = [1.0; LAYERS];
        let mut set = |layer: Layer, level: f32| levels[layer as usize] = level;
        // The chords hold the floor when the beat stops.
        set(Layer::Pad, if now.held { 1.2 } else { 1.0 - 0.3 * m.enemies });
        // The tune makes room for the player's own notes, and for enemies.
        set(Layer::Melody, (1.0 - 0.5 * m.fire) * (1.0 - 1.2 * m.enemies).max(0.0) * (1.0 - 0.4 * near));
        let fights = now.boss_awake() && now.mood == Mood::Boss;
        set(Layer::Boss, if fights { 1.0 } else { 0.6 * near });
        match m.scene {
            Scene::Play => {}
            Scene::Menu => {
                for layer in [Layer::Enemies, Layer::Boss, Layer::Signals] {
                    set(layer, 0.0);
                }
            }
            Scene::Paused => levels.iter_mut().for_each(|l| *l *= 0.8),
            Scene::Lost => {
                for layer in [Layer::Enemies, Layer::Boss, Layer::Signals, Layer::Pulse, Layer::Bass, Layer::Shots] {
                    set(layer, 0.0);
                }
            }
        }
        if m.scene != Scene::Menu {
            // What of the song came back; where nothing did, not even a boss has any.
            for (layer, share) in [Layer::Pad, Layer::Bass, Layer::Pulse, Layer::Melody].into_iter().zip(m.song) {
                levels[layer as usize] *= share;
            }
            levels[Layer::Boss as usize] *= m.song.into_iter().fold(0.0, f32::max);
        }
        levels
    }

    /// Seconds a layer takes to come up now.
    pub(crate) fn comes_in(&self, layer: usize) -> f32 {
        // A boss asleep comes near slowly; awake, it drops.
        if layer == Layer::Boss as usize && self.now.mood != Mood::Boss { 0.5 } else { COMES[layer] }
    }

    /// Whether a game is under way, neither paused nor lost.
    pub(crate) fn in_play(&self) -> bool {
        self.now.moment.scene == Scene::Play
    }

    /// What the screen that shows lets through.
    pub(crate) fn veil(&self) -> Opening {
        let to = match self.now.moment.scene {
            Scene::Menu => MENU_VEIL,
            Scene::Play => PLAY_VEIL,
            Scene::Paused => PAUSED_VEIL,
            Scene::Lost => LOST_VEIL,
        };
        Opening { from: FLOOR, to, seconds: 0.2 }
    }

    /// What is let through of the music alone, without what happens: muffled by
    /// a blow, thin when the hull is almost gone, sucked away by a bomb.
    pub(crate) fn music_veil(&self) -> Opening {
        let m = &self.now.moment;
        let muffled = self.gestures.muffled();
        let gathered = self.bomb.gathered();
        let thin = m.scene == Scene::Play && m.hull > 0.0 && m.hull < HEART_FROM && !self.now.surge;
        let from = if self.bomb.charges() {
            FLOOR * (SUCKED / FLOOR).powf(gathered.sqrt())
        } else if thin {
            THIN
        } else {
            WIDE_OPEN.from
        };
        // Quick to close, and as quick for a bomb to let go.
        let quick = muffled > self.muffled || self.now.surge;
        Opening { from, to: WIDE_OPEN.to * 2f32.powf(-muffled), seconds: if quick { 0.01 } else { 0.05 } }
    }

    /// Nothing at all: the breath before a bomb goes off.
    pub(crate) fn holds_its_breath(&self) -> bool {
        self.bomb.holds_its_breath()
    }

    /// Plays the next slot into `score`.
    pub(crate) fn play(&mut self, score: &mut Score) {
        if self.bomb.charges() && self.now.moment.scene == Scene::Paused {
            // The bomb waits, and the music with it.
            return;
        }
        self.muffled = self.gestures.muffled();
        self.restart_bar();
        (self.now.charging, self.now.surge) = (self.bomb.charges(), self.bomb.surges());
        let warned = self.now.boss_awake() && self.now.boss_state() == Some(BossState::Warning);
        self.now.waking = self.drop_in.is_some();
        self.now.held = self.now.waking || warned || self.now.charging;
        self.now.half = self.now.boss_awake() && self.now.boss_state() == Some(BossState::Stunned);
        if self.now.slot == 0 {
            self.start_bar(score);
        }
        if self.resolves && self.now.on(BEAT) && !self.now.charging {
            self.resolves = false;
            self.come_home(score);
        }
        self.now.given_up = self.gestures.are_due();
        // About eight bars to get there.
        self.now.sweep += (self.sweep_goal - self.now.sweep) * 0.012;
        self.enemies.play(&self.now, &mut self.rng, score);
        self.melody.play(&self.now, &mut self.rng, score);
        self.boss.play(&self.now, &mut self.rng, score);
        self.shots.play(&self.now, self.enemies.bass_plays(), &mut self.rng, score);
        self.gestures.play(&self.now, score);
        self.bomb.play(&self.now, &mut self.rng, score);
        self.now.slot += 1;
        if self.now.slot == BAR {
            self.now.slot = 0;
            self.now.bar += 1;
        }
    }

    /// The beat was held: when it falls again, that is where the bar starts,
    /// whatever was left of the one under way.
    fn restart_bar(&mut self) {
        self.since_restart = (self.since_restart + 1).min(BAR);
        let dropped = self.drop_in == Some(0);
        self.drop_in = if dropped { None } else { self.drop_in.map(|n| n - 1) };
        let exploded = self.bomb.goes_off();
        let ready = self.drop_in.is_none() && self.since_restart >= BEAT && !self.bomb.charges();
        let struck = std::mem::take(&mut self.strikes) && ready;
        self.resolves |= exploded;
        if (dropped || struck || exploded) && self.now.slot != 0 {
            (self.now.slot, self.since_restart) = (0, 0);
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
        if self.now.bar.is_multiple_of(8) {
            // From one side to the other: it always moves.
            let far = 0.4 + 0.6 * self.rng.unit();
            self.sweep_goal = if self.sweep_goal > 0.0 { -far } else { far };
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
            // Not before its beat drops.
            Scene::Play if self.now.waking && self.now.mood != Mood::Lost => self.now.mood,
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
            (_, Mood::Boss) => BOSS_TEMPO.0 + (BOSS_TEMPO.1 - BOSS_TEMPO.0) * m.boss.map_or(0.0, |b| b.wear),
            (_, Mood::Relief) => CALM_TEMPO,
            _ => CALM_TEMPO + (CROWD_TEMPO - CALM_TEMPO) * m.enemies,
        }
    }

    /// New chords, in the key of the mood and the level.
    fn new_form(&mut self) {
        self.level = self.now.moment.level;
        // From a level to the next, up a fourth: no key comes back for long.
        let home = (4 + 5 * (self.level % 12) as i32) % 12;
        let away = if self.now.mood == Mood::Calm { AWAY[self.forms % AWAY.len()] } else { 0 };
        let theme = self.boss.theme(&self.now.moment);
        let scale = match self.now.mood {
            Mood::Calm => CALM_SCALES[self.level as usize % CALM_SCALES.len()],
            Mood::Dark | Mood::Lost => DARK_SCALE,
            Mood::Relief => RELIEF_SCALE,
            Mood::Boss => theme.map_or(AEOLIAN, |t| t.scale),
        };
        self.now.key = Key { root: 36 + (home + away).rem_euclid(12), scale };
        let mut phrases = [self.rng.pick(&LOOPS), self.rng.pick(&LOOPS)];
        if let (Mood::Boss, Some(theme)) = (self.now.mood, theme) {
            phrases[0] = theme.chords;
        }
        self.form = Form { phrases, at: 0 };
        self.forms += 1;
    }

    /// Back to the first chord, wide open.
    fn come_home(&mut self, score: &mut Score) {
        self.form.at = 0;
        self.next_chord(score);
    }

    fn next_chord(&mut self, score: &mut Score) {
        // Another level: another key, from the next chord on.
        if self.form.at == FORM.len() * PHRASE || self.level != self.now.moment.level {
            self.new_form();
        }
        let phrase = self.form.phrases[FORM[self.form.at / PHRASE]];
        let (chord, before) = (phrase[self.form.at % PHRASE], self.now.voicing);
        self.form.at += 1;
        self.now.chord = chord;
        self.chord_left = CHORD_BARS;
        self.voicing.move_to(&self.now.key, chord, !matches!(self.now.mood, Mood::Boss | Mood::Lost));
        self.now.voicing = self.voicing.pitches;
        if before != self.voicing.pitches || self.form.at % PHRASE == 1 {
            score.let_go(Instrument::Pad);
            for (v, pitch) in self.voicing.pitches.into_iter().enumerate() {
                score.sing(Layer::Pad, Instrument::Pad, pitch, 0.8 + 0.1 * self.rng.around(), 60.0);
                score.last().pan = [-0.3, 0.3, -0.1, 0.15][v];
                score.last().open = 0.7 * self.now.sweep;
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
