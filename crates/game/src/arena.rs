// SPDX-License-Identifier: GPL-3.0-or-later
//! Game mode: the player's ship moves on the map and fires wave bursts
//! from its two cannons.

use game::MapSource;
use game::bomb;
use game::colors;
use game::decor;
use game::echo;
use game::hud::{self, OUTLINE_ALPHA};
use game::keys::Action;
use game::lang::{self, text, text_with};
use game::night::Night;
use game::pad::{Maker, Pad};
use game::play::Play;
use game::settings::Settings;
use game::shapes::{Part, Shape};
use game::soundtrack::Soundtrack;
use macroquad::prelude::*;
use sim::TICKS_PER_SECOND;
use sim::adventure::{LEVELS, LEVELS_A_CHAPTER};
use sim::arena::{Arena, Input};
use sim::footprint::{Footprint, Side};
use sim::path_gen::GiftKind;
use sim::survival::Survival;
use sim::tuning::{BOMBS_AT_START, KONAMI_BOMBS, KONAMI_HULL, PLAYER_HULL, YELLOW};

use crate::backdrop::Backdrop;
use crate::colors::WavePainter;
use crate::controls::{Aim, Commands, Controls};
use crate::lands::spaced;
use crate::view::{BACKGROUND, FixedStep, GridImage, Layout, VeilImage, fitting};

const PLAYER: Color = rgba(hud::PLAYER, 1.0);
const OUTLINE: Color = rgba(hud::OUTLINE, OUTLINE_ALPHA);

/// A shared color, at a share of its own opacity.
const fn rgba([r, g, b, a]: [u8; 4], alpha: f32) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0 * alpha)
}

/// How long the view flashes red when the ship is rammed, and how long a
/// new wave's banner stays, in ticks.
const HIT_FLASH_TICKS: u64 = 30;
const WAVE_BANNER_TICKS: u64 = 360;
/// How long it takes to read a letter of what the survival mode says, in the middle of a fight.
const LETTER_TICKS: u64 = 9;
/// How long a level says where it is: there is more to read.
const LEVEL_BANNER_TICKS: u64 = 540;
/// How long a completed level stays on screen before the next, in ticks.
const COMPLETED_TICKS: u64 = 540;

/// How long a game takes to listen to the bomb and the action as one comes from a menu, in seconds.
const SETTLES: f32 = 0.35;

/// How long a bomb or a hull point won is announced, in ticks (3 s).
const WON_TICKS: u64 = 540;
/// Room between the overlay and the view's edges, and the size of a hull
/// icon, in pixels.
const OVERLAY_MARGIN: f32 = 16.0;
const HULL_ICON: f32 = 20.0;
/// How far down the overlay's top lines reach, in pixels at scale 1:
/// target arrows stay below.
const OVERLAY_TOP: f32 = 104.0;

pub struct ArenaView {
    /// Where the map comes from: a restart draws a new random one, or
    /// plays the same file again.
    source: MapSource,
    play: Play,
    /// The best score on this land before this game, in the survival mode, and the wave it was made
    /// at; what was already told of this one (see `record`).
    best: Option<(u32, u32)>,
    told: u32,
    /// The highest wave reached on this map from a file, a game after the other.
    best_wave: u32,
    /// The ticks the last checkpoint was passed at, the boss woke, and the
    /// adventure's level was completed.
    checkpoint_at: Option<u64>,
    boss_at: Option<u64>,
    /// Whether a boss is being introduced.
    boss_met: bool,
    completed_at: Option<u64>,
    /// The adventure's last level was completed: nothing left to play.
    finished: bool,
    /// The player was put elsewhere this frame, or on another map.
    jumped: bool,
    /// Most hull points the player had since it last had a full hull.
    most_hull: u32,
    /// The tick the ship was last rammed at, for a red flash.
    hit_at: Option<u64>,
    /// The wave that came last and when, for its banner.
    wave_came: Option<(u32, u64)>,
    /// What the survival mode has to say, in large then smaller, and since when.
    news: Option<([String; 2], u64)>,
    /// The colors no key has that one was told how to break.
    told_of: Vec<f32>,
    /// When the Konami code was typed this game, for its banner (once per
    /// game).
    konami_at: Option<u64>,
    /// What the music hears of this game.
    soundtrack: Soundtrack,
    grid: GridImage,
    /// The rock of a level, over the waves.
    backdrop: Backdrop,
    /// The night over it, if there is one, and how it is drawn.
    night: Option<Night>,
    veil: VeilImage,
    controls: Controls,
    hints: Hints,
    /// Triggers pressed since the last tick, kept until a tick sees them
    /// so that a click is never lost on a frame that runs no tick.
    pressed: [bool; 2],
    /// The bomb's key was pressed since the last tick.
    bomb_pressed: bool,
    action_pressed: bool,
    /// For how long still the bomb and the action are not listened to, in seconds: one press
    /// too many in the menu before is not for the game.
    settles: f32,
    /// The bombs the player had as this level started; what they last won, and when.
    bombs_at_first: u32,
    won: Option<(&'static str, u64)>,
    paused: bool,
    /// Whether it was paused when the menu opened.
    paused_before_menu: bool,
    clock: FixedStep,
    /// Structures that just broke, shown as a fading flash for a moment.
    debris: Vec<Debris>,
}

/// What the game says of the keys, or of the buttons of the pad if that is what the player holds.
struct Hints {
    /// The pad they are of, for the names of its buttons; None for the keys.
    pad: Option<Maker>,
    /// The help shown while paused: two lines.
    help: [String; 2],
    /// What takes and lets go, and what starts over.
    act: String,
    restart: String,
}

impl Hints {
    fn new(settings: &Settings, adventure: bool, pad: Option<Maker>) -> Self {
        let of_a_pad = pad.is_some();
        let Settings { keys, buttons, .. } = settings;
        let text = |action| if of_a_pad { buttons.text(action) } else { keys.text(action) };
        let help = if of_a_pad { buttons.help(adventure) } else { keys.help(adventure) };
        Self { pad, help, act: text(Action::Act), restart: text(Action::Restart) }
    }
}

/// A structure that just broke.
struct Debris {
    /// Its shape, and where its box was.
    shape: Footprint,
    at_cell: (usize, usize),
    color: [u8; 4],
    /// Tick it broke at.
    at: u64,
}

/// How long the flash of a breaking structure lasts, in ticks.
const DEBRIS_TICKS: u64 = 60;
/// How far the flash spreads around the structure, in cells.
const DEBRIS_SPREAD: f32 = 6.0;

impl ArenaView {
    /// A game in waves on the map `source` gives (checked: see
    /// `Map::check`).
    pub fn new(source: MapSource, settings: &Settings) -> Self {
        let play = Self::start(&source);
        let hints = Hints::new(settings, matches!(source, MapSource::Adventure { .. }), None);
        Self {
            best: if let MapSource::Survival { land, .. } = source { settings.record(land) } else { None },
            told: 0,
            source,
            best_wave: 0,
            hit_at: None,
            checkpoint_at: None,
            boss_at: None,
            boss_met: false,
            completed_at: None,
            finished: false,
            most_hull: PLAYER_HULL,
            jumped: false,
            wave_came: None,
            news: None,
            told_of: Vec::new(),
            konami_at: None,
            soundtrack: Soundtrack::of(&play),
            grid: GridImage::default(),
            backdrop: Backdrop::default(),
            night: Night::of(&play),
            veil: VeilImage::default(),
            play,
            hints,
            controls: {
                // The click on Play does not fire.
                let mut controls = Controls::default();
                controls.ignore_held_fire();
                controls
            },
            pressed: [false; 2],
            bomb_pressed: false,
            action_pressed: false,
            settles: SETTLES,
            bombs_at_first: BOMBS_AT_START,
            won: None,
            paused: false,
            paused_before_menu: false,
            clock: FixedStep::default(),
            debris: Vec::new(),
        }
    }

    /// In the survival mode, the land, the score and the wave one is at, to be kept if they are the
    /// best: now and then, at each wave and at the end, or `at_once`.
    pub fn record(&mut self, at_once: bool) -> Option<(u32, (u32, u32))> {
        let s = self.play.survival()?;
        let told = 2 * s.wave() + u32::from(s.is_over());
        if !at_once && told == std::mem::replace(&mut self.told, told) {
            return None;
        }
        // That of the game before, if one started over since.
        let now = (s.score(), s.wave());
        Some((s.land(), self.best.filter(|b| b.0 > now.0).unwrap_or(now)))
    }

    /// The land of this game, if it is one of the survival mode that is lost.
    pub fn lost_on(&self) -> Option<u32> {
        self.play.survival().filter(|s| s.is_over()).map(|s| s.land())
    }

    /// Whether it waits, paused.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// What the music hears of it.
    pub fn soundtrack(&mut self) -> &mut Soundtrack {
        &mut self.soundtrack
    }

    /// Pauses the game for the menu, minding whether it was paused already.
    pub fn pause_for_menu(&mut self) {
        self.paused_before_menu = self.paused;
        self.paused = true;
        self.pressed = [false; 2];
    }

    /// Takes the game up again after the menu, paused if it was, with the
    /// keys and the buttons as the settings now have them. The triggers held (the click on
    /// Continue) are ignored until let go.
    pub fn resume_from_menu(&mut self, settings: &Settings) {
        self.hints = Hints::new(settings, self.is_adventure(), self.hints.pad);
        self.paused = self.paused_before_menu;
        self.settles = SETTLES;
        self.controls.ignore_held_fire();
    }

    /// Whether the last level of the adventure is over.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Whether the game is over: lost for good (see `Play::is_over`), or the
    /// whole adventure completed.
    pub fn is_over(&self) -> bool {
        self.finished || self.play.is_over()
    }

    /// Runs one frame: input, simulation, drawing. The view is placed once,
    /// at the start of the frame, so that aiming and drawing agree. Returns
    /// false when the player asks for the menu (Esc, Select): the frame is drawn
    /// still, without a tick; or when the adventure is finished.
    pub fn frame(&mut self, settings: &Settings, pad: &Pad) -> bool {
        let is_still = self.paused || self.arena().is_over();
        let commands = self.controls.read(settings, pad, is_still);
        self.settles = (self.settles - get_frame_time()).max(0.0);
        let held = pad.is_held.then_some(pad.maker);
        if held != self.hints.pad {
            self.hints = Hints::new(settings, self.is_adventure(), held);
        }
        // Whoever has nothing left in hand is not to be shot at.
        if pad.is_lost {
            self.paused = true;
            self.forget_presses();
        }
        let layout = self.layout();
        let aim = self.aim(&layout, commands.aim);
        if commands.menu {
            self.draw(&layout, aim);
            return false;
        }
        self.apply(&commands);
        self.update(commands.move_dir, aim, commands.fire);
        // On another map, or elsewhere on it: the view placed above is not
        // the right one any more, and may not even be on the new map.
        let layout = if std::mem::take(&mut self.jumped) { self.layout() } else { layout };
        // A bomb shakes what one sees, not where one aims.
        self.draw(&layout.shaken(bomb::shake(self.arena())), aim);
        !self.finished
    }

    /// A new game from `source`.
    fn start(source: &MapSource) -> Play {
        // To play the same game again (see the snapshot tool's --generate and
        // --path).
        match source {
            MapSource::Adventure { seed, level } => eprintln!("game: adventure, seed {seed}, level {level}"),
            MapSource::Survival { seed, land, .. } => eprintln!("game: survival, seed {seed}, land {land}"),
            _ => eprintln!("game: seed {}", source.seed()),
        }
        source.start()
    }

    fn arena(&self) -> &Arena {
        self.play.arena()
    }

    /// Plays the next game: nothing of the last one carries over, but the
    /// best.
    fn play_next(&mut self) {
        self.source = self.source.next();
        if let Some(s) = self.play.survival().filter(|s| s.score() > self.best.map_or(0, |b| b.0)) {
            self.best = Some((s.score(), s.wave()));
        }
        (self.told, self.news) = (0, None);
        // From level to level, the bombs left are kept.
        let bombs = self.play.adventure().map(|a| a.arena().bombs());
        self.play = Self::start(&self.source);
        self.night = Night::of(&self.play);
        self.set_bombs(bombs.unwrap_or(BOMBS_AT_START));
        self.won = None;
        self.soundtrack = Soundtrack::of(&self.play);
        self.hit_at = None;
        self.wave_came = None;
        self.konami_at = None;
        self.checkpoint_at = None;
        self.boss_at = None;
        self.boss_met = false;
        self.completed_at = None;
        self.most_hull = PLAYER_HULL;
        self.controls.reset_konami();
        self.debris.clear();
        self.forget_presses();
        self.paused = false;
        self.jumped = true;
    }

    /// Straight to the adventure's boss (see `Adventure::go_to_boss`).
    pub fn go_to_boss(&mut self) {
        if let Play::Adventure(a) = &mut self.play {
            a.go_to_boss();
        }
    }

    /// Whether it is a game of the adventure.
    pub fn is_adventure(&self) -> bool {
        self.play.adventure().is_some()
    }

    /// The level of the adventure under way, once its boss was met.
    pub fn boss_met(&self) -> Option<u32> {
        self.play.adventure().filter(|a| a.arena().knows_the_boss()).map(|a| a.level())
    }

    /// Where the adventure is at, if this is one: its level, and the bombs the
    /// player had as they got there. The next one as soon as the one under way
    /// is completed, past the last one too.
    pub fn adventure_at(&self) -> Option<(u32, u32)> {
        let a = self.play.adventure()?;
        Some(if a.is_completed() { (a.level() + 1, a.arena().bombs()) } else { (a.level(), self.bombs_at_first) })
    }

    /// Gives the player that many bombs, for a game that starts.
    pub fn set_bombs(&mut self, bombs: u32) {
        self.play.set_bombs(bombs);
        self.bombs_at_first = bombs;
    }

    /// The view: one screen of the map, following the player.
    fn layout(&self) -> Layout {
        let p = self.arena().player();
        let focus = hud::introduction(self.arena()).map_or((p.x, p.y), |(focus, _)| focus);
        Layout::following((self.arena().width(), self.arena().height()), focus)
    }

    /// A press just before a pause is dropped, not kept for the resume.
    fn forget_presses(&mut self) {
        self.pressed = [false; 2];
        self.bomb_pressed = false;
        self.action_pressed = false;
    }

    /// Pause, restart (or back to the last checkpoint) and the triggers.
    fn apply(&mut self, commands: &Commands) {
        if commands.pause {
            self.paused = !self.paused;
            self.forget_presses();
        }
        if commands.restart {
            match &mut self.play {
                // Back to the last checkpoint, whenever the player wants.
                Play::Adventure(a) if !a.is_completed() => {
                    a.come_back();
                    self.came_back();
                }
                _ => self.play_next(),
            }
        }
        if commands.konami {
            self.give_what_the_code_does();
        }
        if !self.paused {
            self.pressed = [0, 1].map(|k| self.pressed[k] || commands.fire[k]);
            let listens = self.settles <= 0.0;
            self.bomb_pressed |= commands.bomb && listens;
            self.action_pressed |= commands.action && listens;
        }
    }

    /// The Konami code, once a game, and in the adventure only (user's decision).
    fn give_what_the_code_does(&mut self) {
        let Play::Adventure(a) = &mut self.play else { return };
        if self.konami_at.is_none() && !a.arena().is_over() {
            a.add_hull(KONAMI_HULL);
            a.set_bombs(a.arena().bombs() + KONAMI_BOMBS);
            self.most_hull += KONAMI_HULL;
            self.konami_at = Some(self.play.tick());
        }
    }

    fn update(&mut self, move_dir: (f32, f32), aim: (f32, f32), held: [bool; 2]) {
        for _ in 0..self.clock.ticks(self.paused, TICKS_PER_SECOND) {
            let fire = [0, 1].map(|k| held[k] || self.pressed[k]);
            self.pressed = [false; 2];
            let bomb = std::mem::take(&mut self.bomb_pressed);
            let action = std::mem::take(&mut self.action_pressed);
            if !self.play_a_tick(Input { move_dir, fire, aim, bomb, action }) {
                return;
            }
        }
    }

    /// Plays a tick and shows what happened: false if another game began, or the last one ended.
    fn play_a_tick(&mut self, input: Input) -> bool {
        let (events, progress) = self.play.step(input);
        self.soundtrack.tick(&self.play, &events, &progress);
        let now = self.play.tick();
        self.hear_the_tally(now);
        // Its name was in its introduction, if there was one.
        self.boss_met |= events.boss_met;
        if events.boss_woke && !std::mem::take(&mut self.boss_met) {
            self.boss_at = Some(now);
        }
        if progress.checkpoint.is_some() {
            self.checkpoint_at = Some(now);
        }
        if progress.came_back {
            self.came_back();
        }
        if progress.completed {
            self.completed_at = Some(now);
        }
        if self.completed_at.is_some_and(|at| now >= at + COMPLETED_TICKS) {
            // After the last level, back to the menu.
            self.finished = self.play.adventure().is_some_and(|a| a.level() == LEVELS);
            if !self.finished {
                self.play_next();
            }
            return false;
        }
        if let Some(n) = events.wave {
            self.best_wave = self.best_wave.max(n);
            self.wave_came = Some((n, now));
        }
        if events.hit {
            self.hit_at = Some(now);
        }
        if events.bomb_won {
            self.won = Some((text("game.won_bomb"), now));
        }
        match progress.gift {
            Some(GiftKind::Bomb) => self.won = Some((text("game.won_bomb"), now)),
            Some(GiftKind::Hull) => {
                self.won = Some((text("game.won_hull"), now));
                self.most_hull += 1;
            }
            None => {}
        }
        self.debris.retain(|d| now.saturating_sub(d.at) < DEBRIS_TICKS);
        for p in events.shot_down {
            let side = 2.0 * p.radius();
            let corner = |v: f32| (v - p.radius()).max(0.0) as usize;
            let shape = Footprint::rect(side as usize, side as usize);
            let color = colors::shot_color(p.color);
            self.debris.push(Debris { shape, at_cell: (corner(p.at.0), corner(p.at.1)), color, at: now });
        }
        // A door that only a gauge holds does not fall to pieces: it may shut again.
        let opened = events.opened.into_iter().filter(|&d| self.play.arena().held_open(d).is_none());
        for i in events.broken.into_iter().chain(opened) {
            let s = &self.play.arena().structures()[i];
            let (shape, at_cell) = (s.shape().clone(), s.position());
            self.debris.push(Debris { shape, at_cell, color: colors::structure_color(s), at: now });
        }
        true
    }

    /// What the survival mode counted this tick.
    fn hear_the_tally(&mut self, now: u64) {
        let Some(s) = self.play.survival() else { return };
        let tally = *s.tally();
        if tally.moved {
            self.boss_at = None;
            // Elsewhere: nothing of the other arena shows here.
            self.debris.clear();
            self.night = Night::of(&self.play);
            self.jumped = true;
        }
        let small = String::new;
        if let Some(level) = tally.beaten {
            let said = text_with("survival.beaten", &[("boss", &lang::boss(level).0), ("points", &tally.points)]);
            self.news = Some(([said, small()], now));
        } else if tally.cleared == Some(true) {
            self.news = Some(([small(), text("survival.clean").to_owned()], now));
        } else if tally.no_boss {
            self.news = Some(([small(), text("survival.no_boss").to_owned()], now));
        } else if let Some((_, color)) = s.arena().strangers().find(|s| !self.told_of.contains(&s.1)) {
            self.told_of.push(color);
            let said = if color == YELLOW { "survival.both" } else { "survival.violet" };
            self.news = Some(([small(), lang::in_colors(text(said))], now));
        }
        if tally.mended {
            self.won = Some((text("game.won_hull"), now));
        }
    }

    /// The player is back at a checkpoint, as new.
    fn came_back(&mut self) {
        self.hit_at = None;
        self.pressed = [false; 2];
        self.paused = false;
        self.jumped = true;
    }

    /// The aim as a direction from the player, in map cells. (0, 0) when
    /// the pointer is on the player: the arena then keeps its previous aim.
    fn aim(&self, layout: &Layout, aim: Aim) -> (f32, f32) {
        match aim {
            Aim::Direction(d) => d,
            Aim::Pointer(pointer) => {
                let p = self.arena().player();
                let d = layout.screen_to_grid(pointer) - vec2(p.x, p.y);
                if d.length() < 0.5 { (0.0, 0.0) } else { (d.x, d.y) }
            }
        }
    }

    fn draw(&mut self, layout: &Layout, aim: (f32, f32)) {
        // Only the view is shown: the rest of the map, and the absorbing
        // margin around it, stay hidden.
        let arena = self.play.arena();
        let waves = WavePainter::new();
        self.grid.draw(layout, |y, left, pixels| waves.row(arena, y, left, pixels));
        let (left, top) = layout.camera;
        let view = (left, top, left + layout.view.0 as f32, top + layout.view.1 as f32);
        draw_parts(layout, decor::ground(&self.play, view));
        self.draw_checkpoints(layout);
        // The pit of the last boss of a land has its level, but another rock.
        let level = 2 * self.play.level().unwrap_or(0) + u32::from(self.arena().is_a_field());
        let arena = self.play.arena();
        let theme = decor::Theme::of(&self.play);
        self.backdrop.draw(layout, (&self.play, self.soundtrack.returns()), (self.source.seed(), level), |boxes| {
            for rock in arena.structures().iter().filter(|s| s.is_bedrock()) {
                for (y, x0, x1) in boxes.iter().flat_map(|&part| rock.spans_in(part)) {
                    let corner = layout.grid_to_screen((x0 as f32, y as f32));
                    let (w, h) = ((x1 - x0) as f32 * layout.cell, layout.cell);
                    draw_rectangle(corner.x, corner.y, w, h, rgba(colors::BEDROCK, 1.0));
                }
                let (x0, y0, ..) = rock.bounds();
                let [r, g, b] = theme.edge(colors::palette()).map(|c| c as u8);
                draw_outline(layout, rock.shape(), (x0 as f32, y0 as f32), 0.0, rgba([r, g, b, 255], 1.0));
            }
        });
        if let Some(night) = &mut self.night {
            let arena = self.play.arena();
            night.watch(arena, layout.cells_in_view());
            self.veil.draw(layout, |square| night.veil(arena, square));
        }
        // What flies in a boss's room goes over what stands there.
        let bars = self.draw_structures(layout, false);
        draw_parts(layout, decor::things(&self.play, view));
        // Over the decor: it paints the walls again, and would hide what is left of an eye in one.
        draw_strength_bars(layout, bars);
        let bars = self.draw_structures(layout, true);
        draw_strength_bars(layout, bars);
        self.draw_debris(layout);
        draw_parts(layout, hud::boss_signs(self.arena(), view));
        draw_parts(layout, decor::signs(self.arena(), view));
        draw_parts(layout, decor::set_off(self.arena()));
        for p in self.arena().projectiles() {
            let center = layout.grid_to_screen(p.at);
            for (radius, color) in hud::projectile_look(p, self.arena().tick()) {
                draw_circle(center.x, center.y, radius * layout.cell, rgba(color, 1.0));
            }
        }

        // The bomb over all of it, but what the player steers.
        if let Some(light) = bomb::glare(self.arena()) {
            let v = layout.view_rect();
            draw_rectangle(v.x, v.y, v.w, v.h, rgba(light, 1.0));
        }
        draw_parts(layout, bomb::look(self.arena()));

        // A light trace where the ship fires, following the mouse even
        // while paused, then the ship.
        for (from, to, alpha) in hud::aim_trace(self.arena(), aim) {
            let (from, to) = (layout.grid_to_screen(from), layout.grid_to_screen(to));
            draw_line(from.x, from.y, to.x, to.y, 3.5, rgba(hud::OUTLINE, OUTLINE_ALPHA * alpha));
            draw_line(from.x, from.y, to.x, to.y, 1.5, rgba(hud::TRACE, alpha));
        }
        draw_parts(layout, decor::charge(self.arena()));
        self.draw_player(layout);
        self.draw_action_key(layout);

        // Whatever was drawn past the view's edges goes under the frame.
        layout.mask_outside(BACKGROUND);
        self.draw_target_arrows(layout);

        self.draw_wave_banner(layout);
        self.draw_overlay(layout);
        self.draw_boss_bar(layout);
        self.draw_introduction(layout);
        self.draw_shutter(layout);
    }

    /// From the field to the pit and back: two bars that meet, then part.
    fn draw_shutter(&self, layout: &Layout) {
        let shut = self.play.survival().map_or(0.0, |s| s.shutter());
        if shut > 0.0 {
            let (v, high) = (layout.view_rect(), 0.5 * layout.view_rect().h * shut);
            draw_rectangle(v.x, v.y, v.w, high, BLACK);
            draw_rectangle(v.x, v.bottom() - high, v.w, high, BLACK);
        }
    }

    /// The name of the boss of the level, and who it is.
    fn boss_said(&self) -> (&'static str, &'static str) {
        lang::boss(self.play.level().unwrap_or(0))
    }

    /// A boss wakes up: two bars, its name, and who it is.
    fn draw_introduction(&self, layout: &Layout) {
        let Some((_, shown)) = hud::introduction(self.arena()) else { return };
        let Some(boss) = self.arena().boss() else { return };
        let (v, k) = (layout.view_rect(), layout.overlay_scale());
        let bar = 0.12 * v.h * shown;
        draw_rectangle(v.x, v.y, v.w, bar, BLACK);
        draw_rectangle(v.x, v.bottom() - bar, v.w, bar, BLACK);
        // The letters come one after the other.
        let waking = boss.waking(self.arena().tick()).unwrap_or(1.0);
        let (name, epithet) = self.boss_said();
        let letters = ((waking - 0.2) / 0.3 * name.chars().count() as f32).max(0.0) as usize;
        let name: String = name.chars().take(letters).collect();
        // Always there, even over the ship: a text that moves away is not read.
        let (x, y) = (v.center().x, v.bottom() - 0.2 * v.h);
        if shown > 0.3 && !name.is_empty() {
            shadowed_centered(&name, x, y, 64.0 * k, WHITE);
        }
        if waking > 0.55 && shown > 0.3 {
            shadowed_centered(epithet, x, y + 34.0 * k, 24.0 * k, LIGHTGRAY);
        }
    }

    /// The overlay over the map: the ship's hull top left, the wave top
    /// right, and the pause under the ship.
    /// Its sizes grow with the window's cells.
    fn draw_overlay(&self, layout: &Layout) {
        let (view, k) = (layout.view_rect(), layout.overlay_scale());
        let margin = OVERLAY_MARGIN * k;
        let (left, top, right) = (view.x + margin, view.y + margin, view.right() - margin);
        // The hull: a bead per point left, as on Echo's tail, an outline per
        // point lost (out of the most it has had: 5, or 10 after the Konami code).
        let icon = HULL_ICON * k;
        for (n, left_point) in hud::hull_slots(self.arena().player().hull(), self.most_hull).into_iter().enumerate() {
            let x = left + n as f32 * (icon + 8.0 * k);
            let (cx, cy, r) = (x + icon / 2.0, top + icon / 2.0, icon / 2.0);
            if left_point {
                draw_circle(cx, cy, r, OUTLINE);
                draw_circle(cx, cy, r - 2.0, PLAYER);
            } else {
                draw_circle_lines(cx, cy, r - 1.0, 4.0, OUTLINE);
                draw_circle_lines(cx, cy, r - 1.0, 2.0, LIGHTGRAY);
            }
        }
        // The bombs left, under the hull.
        for n in 0..self.arena().bombs() as usize {
            let (r, y) = (0.42 * icon, top + 1.75 * icon);
            let x = left + r + n as f32 * (2.0 * r + 7.0 * k);
            for (share, color) in bomb::icon(n) {
                draw_circle(x, y, share * r, rgba(color, 1.0));
            }
        }
        if let Some((what, _)) = self.won.filter(|w| self.play.tick() < w.1 + WON_TICKS) {
            let y = top + 3.1 * icon;
            shadowed(what, left, y, 22.0 * k, WHITE);
        }
        // The wave (once the first has come), and under it the best wave
        // and the enemies left.
        if let Some(s) = self.play.survival() {
            self.draw_score(s, layout);
        }
        let wave = self.arena().waves().map_or(0, |w| w.number());
        if wave > 0 {
            shadowed_right(&text_with("game.wave", &[("n", &wave)]), right, top + 28.0 * k, 36.0 * k, WHITE);
        }
        // Under the level, the place it is.
        let mut below = 54.0;
        let detail = if let Some(a) = self.play.adventure() {
            shadowed_right(&text_with("game.level", &[("n", &a.level())]), right, top + 28.0 * k, 36.0 * k, WHITE);
            shadowed_right(lang::place(a.level()).1, right, top + 52.0 * k, 20.0 * k, LIGHTGRAY);
            let (open, doors) = a.doors();
            below += 24.0;
            text_with("game.doors", &[("open", &open), ("doors", &doors)])
        } else if self.play.survival().is_some() {
            String::new()
        } else {
            text_with("game.best", &[("best", &self.best_wave), ("enemies", &self.arena().enemies_left())])
        };
        shadowed_right(&detail, right, top + below * k, 20.0 * k, LIGHTGRAY);
        // Paused: below the ship (in the middle of the view), not on it.
        if self.paused && !self.arena().is_over() {
            let (center, y) = (view.center().x, view.y + view.h * 0.66);
            shadowed_centered(text("game.paused"), center, y, 48.0 * k, WHITE);
            for (n, line) in self.hints.help.iter().enumerate() {
                let size = fitting(line, 18.0 * k, 0.94 * view.w);
                shadowed_centered(line, center, y + (36.0 + 22.0 * n as f32) * k, size, LIGHTGRAY);
            }
        }
    }

    /// The score of the survival mode, the wave under it and the best before this game; how many times
    /// what breaks now counts, for as long as that lasts.
    fn draw_score(&self, s: &Survival, layout: &Layout) {
        let (view, k) = (layout.view_rect(), layout.overlay_scale());
        let (top, right) = (view.y + OVERLAY_MARGIN * k, view.right() - OVERLAY_MARGIN * k);
        shadowed_right(&spaced(s.score()), right, top + 28.0 * k, 36.0 * k, WHITE);
        let left = text_with("survival.left", &[("enemies", &self.arena().enemies_left())]);
        let wave = text_with("game.wave", &[("n", &s.wave().max(1))]);
        shadowed_right(&format!("{wave}   {left}"), right, top + 54.0 * k, 20.0 * k, LIGHTGRAY);
        if let Some((score, wave)) = self.best {
            let best = text_with("survival.best", &[("score", &spaced(score)), ("wave", &wave)]);
            shadowed_right(&best, right, top + 78.0 * k, 18.0 * k, GRAY);
        }
        let (times, lasts) = s.chain();
        if times > 1 && !s.is_over() {
            let (x, y) = (view.center().x, top + 34.0 * k);
            shadowed_centered(&format!("x{times}"), x, y, 44.0 * k, WHITE);
            draw_rectangle(x - 30.0 * k, y + 14.0 * k, 60.0 * k * lasts, 4.0 * k, WHITE);
        }
    }

    /// The end of a game of the survival mode: what it was worth, and what to do now.
    fn draw_the_end(&self, s: &Survival, layout: &Layout) {
        let (view, k) = (layout.view_rect(), layout.overlay_scale());
        let is_best = s.score() > self.best.map_or(0, |b| b.0);
        let menu = if self.hints.pad.is_some() { game::pad::menu_button() } else { "Esc" };
        let lines = [
            (text("survival.over").to_owned(), 48.0, WHITE),
            (text_with("survival.points", &[("score", &spaced(s.score())), ("wave", &s.wave())]), 32.0, WHITE),
            match self.best {
                _ if is_best => (text("survival.record").to_owned(), 26.0, GOLD),
                Some((score, wave)) => {
                    (text_with("survival.best", &[("score", &spaced(score)), ("wave", &wave)]), 22.0, LIGHTGRAY)
                }
                None => (String::new(), 22.0, LIGHTGRAY),
            },
            (
                text_with(
                    "survival.longest",
                    &[("chain", &s.longest_chain()), ("bosses", &s.bosses().1.len()), ("seed", &s.seed())],
                ),
                18.0,
                LIGHTGRAY,
            ),
            (text_with("survival.again", &[("restart", &self.hints.restart), ("menu", &menu)]), 22.0, WHITE),
        ];
        let mut y = view.y + 0.3 * view.h;
        for (said, size, color) in lines {
            let size = fitting(&said, size * k, 0.94 * view.w);
            if !said.is_empty() {
                shadowed_centered(&said, view.center().x, y, size, color);
            }
            y += 1.5 * size + 6.0 * k;
        }
    }

    /// What the survival mode says in the middle of the view, in large then smaller: none if there is
    /// nothing to say.
    fn survival_says(&self, s: &Survival) -> Option<[String; 2]> {
        let tick = s.tick();
        let to_read = |said: &str| LETTER_TICKS * said.chars().count() as u64;
        let rule = lang::rule(s.land());
        if s.wave() == 0 || (s.wave() == 1 && tick < LEVEL_BANNER_TICKS.max(to_read(&rule))) {
            return Some([lang::place(s.level()).0.to_owned(), rule]);
        }
        if self.boss_at.is_some_and(|at| tick < at + WAVE_BANNER_TICKS) {
            let (name, epithet) = self.boss_said();
            return Some([name.to_owned(), epithet.to_owned()]);
        }
        if let Some((_, level)) = s.medal() {
            return Some([String::new(), text_with("survival.medal", &[("boss", &lang::boss(level).0)])]);
        }
        let lasts = |said: &[String; 2]| WAVE_BANNER_TICKS.max(to_read(&said[1]));
        let news = self.news.as_ref().filter(|(said, at)| tick < at + lasts(said)).map(|(said, _)| said.clone());
        let wave = self.wave_came.filter(|&(_, at)| tick < at + WAVE_BANNER_TICKS);
        let wave = wave.map(|(n, _)| text_with("game.wave", &[("n", &n)]));
        match (news, wave) {
            (Some([large, small]), wave) if large.is_empty() => Some([wave.unwrap_or_default(), small]),
            (Some(news), _) => Some(news),
            (None, wave) => wave.map(|wave| [wave, String::new()]),
        }
    }

    /// In the middle of the view: the countdown to the next wave, or the
    /// end of the game.
    fn draw_wave_banner(&self, layout: &Layout) {
        let tick = self.play.tick();
        // Rammed: the view flashes red for a moment.
        if let Some(at) = self.hit_at.filter(|&at| tick < at + HIT_FLASH_TICKS) {
            let fade = 1.0 - (tick - at) as f32 / HIT_FLASH_TICKS as f32;
            let view = layout.view_rect();
            draw_rectangle(view.x, view.y, view.w, view.h, Color::new(0.9, 0.1, 0.1, 0.35 * fade));
        }
        let recent = |at: Option<u64>| at.is_some_and(|at| tick < at + WAVE_BANNER_TICKS);
        if let Some(s) = self.play.survival() {
            let (view, k) = (layout.view_rect(), layout.overlay_scale());
            if s.is_over() {
                self.draw_the_end(s, layout);
            } else if let Some([large, small]) = self.survival_says(s) {
                for (said, size, y) in [(large, 32.0, 0.0), (small, 22.0, 30.0 * k)] {
                    let size = fitting(&said, size * k, 0.94 * view.w);
                    if !said.is_empty() {
                        shadowed_centered(&said, view.center().x, view.y + view.h * 0.3 + y, size, WHITE);
                    }
                }
            }
            return;
        }
        let mut land = None;
        let said = if let Some(a) = self.play.adventure() {
            if a.is_completed() && a.level() == LEVELS {
                text("game.complete").to_owned()
            } else if a.is_completed() {
                text_with("game.level_complete", &[("n", &a.level())])
            } else if recent(self.konami_at) {
                code_said()
            } else if recent(self.boss_at) {
                self.boss_said().0.to_owned()
            } else if recent(self.checkpoint_at) {
                text("game.checkpoint").to_owned()
            } else if tick < LEVEL_BANNER_TICKS {
                land = Some(lang::place(a.level()));
                text_with("game.level", &[("n", &a.level())])
            } else {
                return;
            }
        } else if self.arena().is_over() {
            let wave = self.arena().waves().map_or(0, |w| w.number());
            let seed = self.source.seed();
            let (best, restart) = (self.best_wave, &self.hints.restart);
            text_with("game.over", &[("wave", &wave), ("best", &best), ("seed", &seed), ("restart", restart)])
        } else if let Some((n, _)) = self.wave_came.filter(|&(_, at)| tick < at + WAVE_BANNER_TICKS) {
            text_with("game.wave", &[("n", &n)])
        } else if let Some(at) = self.arena().waves().and_then(|w| w.next_at()) {
            let n = self.arena().waves().map_or(1, |w| w.number() + 1);
            let seconds = at.saturating_sub(self.arena().tick()) as f64 / TICKS_PER_SECOND;
            text_with("game.wave_in", &[("n", &n), ("seconds", &seconds.ceil())])
        } else {
            return;
        };
        let view = layout.view_rect();
        let size = fitting(&said, 32.0 * layout.overlay_scale(), 0.94 * view.w);
        shadowed_centered(&said, view.center().x, view.y + view.h * 0.3, size, WHITE);
        // A level starts: the land it is in, and the place.
        if let Some((land, place)) = land {
            let (said, k) = (format!("{land}, {place}"), layout.overlay_scale());
            let size = fitting(&said, 22.0 * k, 0.94 * view.w);
            shadowed_centered(&said, view.center().x, view.y + view.h * 0.3 + 30.0 * k, size, LIGHTGRAY);
            // The first level where it is night: there is a setting for who sees too little.
            let is_first = self.play.adventure().is_some_and(|a| a.level() % LEVELS_A_CHAPTER == 1);
            if is_first && !self.arena().nights().is_empty() && !game::night::outlines() {
                let said = text("game.too_dark");
                let size = fitting(said, 18.0 * k, 0.94 * view.w);
                shadowed_centered(said, view.center().x, view.y + view.h * 0.3 + 56.0 * k, size, LIGHTGRAY);
            }
        }
    }

    /// The adventure's checkpoints, as rings on the ground: lit once passed.
    fn draw_checkpoints(&self, layout: &Layout) {
        let Some(a) = self.play.adventure() else { return };
        for (at, passed) in a.checkpoints() {
            let center = layout.grid_to_screen(at);
            for (radius, alpha) in hud::checkpoint_rings(passed) {
                draw_circle_lines(center.x, center.y, radius * layout.cell, 2.0, rgba(hud::CHECKPOINT, alpha));
            }
        }
    }

    /// The key to press, over a well one can take from, then over the charge carried.
    fn draw_action_key(&self, layout: &Layout) {
        let p = self.arena().player();
        let at = match self.arena().well_in_reach() {
            Some(well) => (well.at.0, well.at.1 - 22.0),
            None if self.arena().carries_something() => (p.x, p.y - 20.0),
            None if self.arena().lamp_in_reach() || self.arena().tub_in_reach() => (p.x, p.y - 26.0),
            None => return,
        };
        let (at, k) = (layout.grid_to_screen(at), layout.overlay_scale());
        shadowed_centered(&self.hints.act, at.x, at.y, 26.0 * k, WHITE);
    }

    /// What the player steers (see `echo`).
    fn draw_player(&self, layout: &Layout) {
        draw_parts(layout, echo::of(self.arena()));
    }

    /// Structures over the grid: their color, its strength bar showing damage, and a
    /// shake while they are being hit. Broken ones are gone. Those of a boss, or the others;
    /// the rock is drawn already. Their strength bars are for whoever calls to draw, over all of them: a
    /// part of a boss that turns would hide another's.
    fn draw_structures(&self, layout: &Layout, of_a_boss: bool) -> Vec<hud::StrengthBar> {
        let rect = |(x, y, w, h): (f32, f32, f32, f32)| {
            let corner = layout.grid_to_screen((x, y));
            (corner.x, corner.y, w * layout.cell, h * layout.cell)
        };
        // Only what is in view, a few cells more for what a structure shows
        // around it and when it shakes.
        let (left, top) = (layout.camera.0 as usize, layout.camera.1 as usize);
        let more = VIEW_MARGIN;
        let seen = (
            left.saturating_sub(more),
            top.saturating_sub(more),
            left + layout.view.0 + 1 + more,
            top + layout.view.1 + 1 + more,
        );
        let mut bars = Vec::new();
        for s in self.arena().structures().iter().filter(|s| !s.is_bedrock() && s.is_of_a_boss() == of_a_boss) {
            let (x0, y0, x1, y1) = s.bounds();
            if x1 <= seen.0 || y1 <= seen.1 || x0 >= seen.2 || y0 >= seen.3 {
                continue;
            }
            let Some(look) = hud::structure_look(self.arena(), s) else { continue };
            let shake = (look.origin.0 - x0 as f32, look.origin.1 - y0 as f32);
            for (y, x0, x1) in s.spans_in(seen) {
                let (x, y, w, h) = rect((shake.0 + x0 as f32, shake.1 + y as f32, (x1 - x0) as f32, 1.0));
                draw_rectangle(x, y, w, h, rgba(look.fill, 1.0));
            }
            if let Some((shape, (left, top))) = look.marks {
                for &(y, x0, x1) in shape.spans() {
                    let (x, y, w, h) = rect((left + x0 as f32, top + y as f32, (x1 - x0) as f32, 1.0));
                    draw_rectangle(x, y, w, h, rgba(hud::BARREL, 1.0));
                }
            }
            if let Some(e) = &look.exchanger {
                let (x, y, w, h) = rect(e.band);
                draw_rectangle(x, y, w, h, rgba(e.band_color, 1.0));
                let [a, b, c] = e.arrow.map(|p| layout.grid_to_screen(p));
                draw_triangle(a, b, c, rgba(e.arrow_color, 1.0));
            }
            if let Some((corners, color)) = look.diamond {
                let [a, b, c, d] = corners.map(|p| layout.grid_to_screen(p));
                draw_triangle(a, b, c, rgba(color, 1.0));
                draw_triangle(a, c, d, rgba(color, 1.0));
            }
            draw_outline(layout, look.shape, look.origin, 0.0, rgba(hud::STRUCTURE_OUTLINE, 1.0));
            if let Some((x, y, w, h)) = look.core.map(rect) {
                draw_rectangle(x, y, w, h, rgba(hud::BARREL, 1.0));
            }
            if let Some((center, radius)) = look.ring {
                let center = layout.grid_to_screen(center);
                draw_circle_lines(center.x, center.y, radius * layout.cell, 3.0, rgba(hud::SHIELD, 0.9));
            }
            bars.extend(look.bar);
        }
        bars
    }

    /// The boss's strength, at the bottom of the view while it fights (see
    /// `hud::boss_bar`), under its name.
    fn draw_boss_bar(&self, layout: &Layout) {
        let Some(bars) = hud::boss_bar(self.arena()) else { return };
        let (v, k) = (layout.view_rect(), layout.overlay_scale());
        let place = |(x, y, w, h): (f32, f32, f32, f32)| (v.x + x * v.w, v.y + y * v.h, w * v.w, h * v.h);
        let (left, top, w, h) = place(hud::BOSS_BAR);
        shadowed_centered(self.boss_said().0, v.center().x, top - 8.0 * k, 18.0 * k, LIGHTGRAY);
        let edge = 2.0 * k;
        draw_rectangle(left - edge, top - edge, w + 2.0 * edge, h + 2.0 * edge, rgba(hud::STRENGTH_BAR_BACK, 0.85));
        for hud::StrengthBar { at, filled, color, edged } in bars {
            let (x, y, w, h) = place(at);
            if edged {
                draw_rectangle(x - k, y - k, w + 2.0 * k, h + 2.0 * k, rgba(hud::STRENGTH_BAR, 1.0));
                draw_rectangle(x, y, w, h, rgba(hud::STRENGTH_BAR_BACK, 1.0));
            }
            draw_rectangle(x, y, w * filled, h, rgba(color, 1.0));
        }
    }

    /// Arrows at the view's edge toward targets out of view, in their color.
    fn draw_target_arrows(&self, layout: &Layout) {
        let p = self.arena().player();
        // The view below the overlay's top lines, where arrows show.
        let hidden = ((OVERLAY_TOP * layout.overlay_scale() / layout.cell).ceil() as usize).min(layout.view.1 / 2);
        let corner = (layout.camera.0, layout.camera.1 + hidden as f32);
        let size = (layout.view.0, layout.view.1 - hidden);
        for s in self.arena().structures().iter().filter(|s| hud::is_shown_the_way_to(self.arena(), s)) {
            let Some(arrow) = hud::target_arrow(corner, size, (p.x, p.y), s.bounds()) else { continue };
            let [tip, left, right] = arrow.corners().map(|c| layout.grid_to_screen(c));
            draw_triangle(tip, left, right, rgba(colors::structure_color(s), 1.0));
            draw_triangle_lines(tip, left, right, 2.0, OUTLINE);
        }
        // The burrow of the next ones, in a field: hollow, they are not there yet.
        for (burrow, color) in self.arena().burrows().filter(|_| self.arena().is_a_field()) {
            let Some(color) = color else { continue };
            let (x, y) = (burrow.at.0 as usize, burrow.at.1 as usize);
            let around = (x.saturating_sub(4), y.saturating_sub(4), x + 4, y + 4);
            let Some(arrow) = hud::target_arrow(corner, size, (p.x, p.y), around) else { continue };
            let [tip, left, right] = arrow.corners().map(|c| layout.grid_to_screen(c));
            draw_triangle_lines(tip, left, right, 6.0, OUTLINE);
            draw_triangle_lines(tip, left, right, 3.0, rgba(colors::shot_color(color), 1.0));
        }
    }

    /// Breaking structures: a flash of their color that spreads and fades.
    fn draw_debris(&self, layout: &Layout) {
        let now = self.play.tick();
        for d in &self.debris {
            let t = now.saturating_sub(d.at) as f32 / DEBRIS_TICKS as f32;
            let origin = (d.at_cell.0 as f32, d.at_cell.1 as f32);
            for &(y, x0, x1) in d.shape.spans() {
                let corner = layout.grid_to_screen((origin.0 + x0 as f32, origin.1 + y as f32));
                let size = vec2((x1 - x0) as f32, 1.0) * layout.cell;
                draw_rectangle(corner.x, corner.y, size.x, size.y, rgba([255, 255, 255, 255], 0.5 * (1.0 - t)));
            }
            // Its outline spreads outward as it fades.
            draw_outline(layout, &d.shape, origin, DEBRIS_SPREAD * t, rgba(d.color, 1.0 - t));
        }
    }
}

/// How far out of view a structure is still drawn, in cells: enough for its
/// shield's ring and its strength bar.
const VIEW_MARGIN: usize = 30;

/// Width of a structure's outline, in pixels.
const OUTLINE_WIDTH: f32 = 2.0;

/// Draws a shape's outline, its box starting at `origin` (map cells), just
/// inside the shape; or grown about its box's center so that the box is
/// `out` cells larger on every side (the outline stays closed).
fn draw_outline(layout: &Layout, shape: &Footprint, origin: (f32, f32), out: f32, color: Color) {
    let half = OUTLINE_WIDTH / 2.0;
    let (w, h) = shape.size();
    let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
    let grow = |v: f32, half_size: f32| half_size + (v - half_size) * (half_size + out) / half_size;
    for edge in shape.outline() {
        // Toward the inside of the shape: the line runs half its width
        // inside the edge.
        let (nx, ny) = match edge.side {
            Side::Top => (0.0, 1.0),
            Side::Bottom => (0.0, -1.0),
            Side::Left => (1.0, 0.0),
            Side::Right => (-1.0, 0.0),
        };
        let point = |(x, y): (usize, usize)| {
            let p = layout.grid_to_screen((origin.0 + grow(x as f32, hw), origin.1 + grow(y as f32, hh)));
            vec2(p.x + nx * half, p.y + ny * half)
        };
        let (a, b) = (point(edge.from), point(edge.to));
        let off = |v: f32, w: f32, end: f32| v.max(w) < 0.0 || v.min(w) > end;
        if off(a.x, b.x, screen_width()) || off(a.y, b.y, screen_height()) {
            continue;
        }
        draw_line(a.x, a.y, b.x, b.y, OUTLINE_WIDTH, color);
    }
}

/// Draws flat shapes, first one first.
fn draw_parts(layout: &Layout, parts: Vec<Part>) {
    for Part { shape, color } in parts {
        let color = rgba(color, 1.0);
        match shape {
            Shape::Disc(center, radius) => {
                let center = layout.grid_to_screen(center);
                draw_circle(center.x, center.y, radius * layout.cell, color);
            }
            Shape::Fan(points) => {
                let points: Vec<Vec2> = points.into_iter().map(|p| layout.grid_to_screen(p)).collect();
                for pair in points[1..].windows(2) {
                    draw_triangle(points[0], pair[0], pair[1], color);
                }
            }
        }
    }
}

/// What is left of structures, over them.
fn draw_strength_bars(layout: &Layout, bars: Vec<hud::StrengthBar>) {
    for hud::StrengthBar { at: (x, y, w, h), filled, color, .. } in bars {
        let (corner, w, h) = (layout.grid_to_screen((x, y)), w * layout.cell, h * layout.cell);
        let edge = hud::STRENGTH_BAR_EDGE * layout.cell;
        let around = (corner.x - edge, corner.y - edge, w + 2.0 * edge, h + 2.0 * edge);
        draw_rectangle(around.0, around.1, around.2, around.3, rgba(hud::STRENGTH_BAR_BACK, 1.0));
        draw_rectangle(corner.x, corner.y, w * filled, h, rgba(color, 1.0));
    }
}

/// The frame rate, in a corner of the window: over the line of help in the menus, which may be as wide.
pub fn draw_frame_rate(shown: u32, in_a_menu: bool) {
    let k = (screen_height() / 800.0).max(0.8);
    let y = screen_height() - if in_a_menu { 60.0 } else { 12.0 } * k;
    shadowed_right(&format!("{shown} fps"), screen_width() - 12.0 * k, y, 18.0 * k, LIGHTGRAY);
}

/// Draws `text` with a dark shadow, so that it reads over any wave, its
/// right end at `right`, its baseline at `y`.
fn shadowed_right(text: &str, right: f32, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    shadowed(text, right - width, y, size, color);
}

/// What the code gives, once it is typed.
fn code_said() -> String {
    text_with("game.code", &[("hull", &KONAMI_HULL), ("bombs", &KONAMI_BOMBS)])
}

/// `shadowed`, centered on `center`.
fn shadowed_centered(text: &str, center: f32, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    shadowed(text, center - width / 2.0, y, size, color);
}

/// Draws `text` at (`x`, `y`, its baseline) with a dark shadow, on whole
/// pixels so that it stays sharp. Over a dark veil: the rock of the
/// adventure is as light as the text with the color-blind palette.
fn shadowed(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (x, y) = (x.round(), y.round());
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_rectangle(x - 0.3 * size, y - 0.8 * size, width + 0.6 * size, 1.1 * size, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_text(text, x + 2.0, y + 2.0, size, Color::new(0.0, 0.0, 0.0, 0.8));
    draw_text(text, x, y, size, color);
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_faint_is_drawn_faint() {
        assert_eq!(super::rgba([255, 0, 0, 51], 1.0).a, 0.2);
        assert_eq!(super::rgba([255, 0, 0, 255], 0.5).a, 0.5);
    }

    use super::*;
    use music::{BossState, Moment, Scene};
    use sim::survival::Phase;

    #[test]
    fn bombs_are_kept_from_level_to_level_and_a_new_game_has_its_own() {
        let mut view = ArenaView::new(MapSource::Adventure { seed: 3, level: 1 }, &Settings::default());
        view.set_bombs(5);
        view.play_next();
        assert_eq!((view.arena().bombs(), view.adventure_at()), (5, Some((2, 5))));
        // Spent since: resumed from here, they are back, as the level is.
        view.play.set_bombs(1);
        assert_eq!(view.adventure_at(), Some((2, 5)));
        let mut view = ArenaView::new(MapSource::Random(3), &Settings::default());
        view.set_bombs(0);
        view.play_next();
        assert_eq!((view.arena().bombs(), view.adventure_at()), (BOMBS_AT_START, None));
    }

    #[test]
    fn the_music_of_a_game_ends_with_it() {
        let mut view = ArenaView::new(MapSource::Adventure { seed: 3, level: 2 }, &Settings::default());
        let Play::Adventure(a) = &mut view.play else { unreachable!() };
        a.skip_introduction();
        view.go_to_boss();
        for _ in 0..3 {
            let (events, progress) = view.play.step(Input::default());
            view.soundtrack.tick(&view.play, &events, &progress);
        }
        let boss = view.soundtrack().moment(Scene::Play).boss.expect("in front of it");
        assert_eq!(boss.state, BossState::Fighting);
        // The next game, then one started from the menu: before their first
        // tick, nothing of the last one is heard.
        let fresh = Moment { scene: Scene::Play, ..Moment::default() };
        view.play_next();
        assert_eq!(view.soundtrack().moment(Scene::Play), fresh);
        let mut other = ArenaView::new(MapSource::Random(3), &Settings::default());
        assert_eq!(other.soundtrack().moment(Scene::Play), fresh);
        assert_eq!(other.soundtrack().accents().count(), 0);
    }

    #[test]
    fn the_code_is_for_the_adventure_only() {
        let given = |source| {
            let mut view = ArenaView::new(source, &Settings::default());
            view.give_what_the_code_does();
            (
                view.arena().player().hull() - PLAYER_HULL,
                view.arena().bombs() - BOMBS_AT_START,
                view.konami_at.is_some(),
            )
        };
        assert_eq!(given(MapSource::Adventure { seed: 3, level: 1 }), (KONAMI_HULL, KONAMI_BOMBS, true));
        assert_eq!(given(MapSource::Survival { seed: 3, land: 1, reached: 1 }), (0, 0, false));
        assert_eq!(given(MapSource::Random(3)), (0, 0, false));
    }

    #[test]
    fn a_boss_that_comes_back_is_told_and_the_best_score_kept() {
        let mut settings = Settings::default();
        settings.beats_the_record(4, (300, 2));
        let mut view = ArenaView::new(MapSource::Survival { seed: 3, land: 4, reached: 41 }, &settings);
        let said = |view: &ArenaView| view.survival_says(view.play.survival().expect("one"));
        let play_until = |view: &mut ArenaView, done: &dyn Fn(&ArenaView) -> bool| {
            let mut input = Input::default();
            for _ in 0..180 * 40 {
                if done(view) {
                    return;
                }
                // Up to whoever waits in the pit.
                if view.play.survival().is_some_and(|s| matches!(s.phase(), Phase::Pit { .. })) {
                    let (map, p) = ((view.arena().width() as f32, view.arena().height() as f32), view.arena().player());
                    input.move_dir = (map.0 / 2.0 - p.x, map.1 / 2.0 - p.y);
                }
                assert!(view.play_a_tick(input));
            }
            panic!("never: {:?}", view.play.survival().map(|s| (s.phase(), s.wave())));
        };
        assert_eq!(said(&view), Some([lang::place(40).0.to_owned(), lang::rule(4)]));
        play_until(&mut view, &|v| v.play.survival().is_some_and(|s| s.wave() == 1));
        let Play::Survival(s) = &mut view.play else { unreachable!() };
        s.skip_to_the_boss();
        let level = s.medal().expect("its medal").1;
        let name = lang::boss(level).0;
        play_until(&mut view, &|v| v.play.tick() > LEVEL_BANNER_TICKS);
        play_until(&mut view, &|v| v.play.level() == Some(level));
        assert!(view.debris.is_empty() && view.jumped);
        play_until(&mut view, &|v| v.boss_at.is_some());
        assert_eq!(said(&view).expect("its name")[0], name);
        assert_eq!(view.play.adventure().map(|a| a.level()), None, "the adventure is left alone");
        assert!(view.boss_met().is_none() && view.adventure_at().is_none());
        // What was made before one starts over is still told.
        assert_eq!(view.record(true), Some((4, (300, 2))), "the best one");
        assert!(view.record(false).is_some() && view.record(false).is_none(), "once a wave");
    }
}
