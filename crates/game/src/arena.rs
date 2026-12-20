// SPDX-License-Identifier: GPL-3.0-or-later
//! Game mode: a player, drawn as a cross, moves on the map and fires wave
//! bursts at the selected wavelength.

use macroquad::prelude::*;
use sim::arena::{Arena, Input, MAP_HEIGHT, MAP_WIDTH, MAX_SHOT_WAVELENGTH, PLAYER_RADIUS, beam_angle_deg};
use sim::{MIN_WAVELENGTH, SPEED};

use crate::{Layout, upload_view};

/// Fixed simulation rate in game mode, in ticks per second.
const RATE: f64 = 180.0;
const MAX_STEPS_PER_FRAME: u32 = 16;
/// Quick-select wavelengths (cells), from high to low frequency.
const PRESETS: [f32; 4] = [10.0, 16.0, 24.0, 36.0];

const PLAYER: Color = WHITE;
/// Aim guide: the beam's edges, drawn from the player toward the mouse.
const AIM: Color = Color::new(1.0, 1.0, 1.0, 0.35);
const AIM_LENGTH: f32 = 30.0; // cells
const RELOAD: Color = Color::new(1.0, 0.9, 0.2, 1.0);

pub struct ArenaView {
    arena: Arena,
    image: Image,
    texture: Texture2D,
    wavelength: f32,
    paused: bool,
    accumulator: f64,
    /// A shot requested this frame, kept until a tick consumes it so a
    /// click is never lost on a frame that runs no tick.
    fire_requested: bool,
}

impl ArenaView {
    pub fn new() -> Self {
        let image = Image::gen_image_color(MAP_WIDTH as u16, MAP_HEIGHT as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Self {
            arena: Arena::new(),
            image,
            texture,
            wavelength: PRESETS[1],
            paused: false,
            accumulator: 0.0,
            fire_requested: false,
        }
    }

    /// Runs one frame: input, simulation, drawing.
    pub fn frame(&mut self, hud_height: f32) {
        self.input();
        self.update();
        self.draw(hud_height);
    }

    fn input(&mut self) {
        if is_key_pressed(KeyCode::P) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::R) {
            self.arena = Arena::new();
        }
        // Wavelength: wheel or +/- for fine steps, presets for quick swaps.
        let wheel = mouse_wheel().1;
        let mut delta = wheel.signum() * (wheel != 0.0) as i32 as f32;
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            delta += 1.0;
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            delta -= 1.0;
        }
        self.wavelength = (self.wavelength + delta).clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
        let preset_keys = [
            [KeyCode::Key1, KeyCode::Kp1],
            [KeyCode::Key2, KeyCode::Kp2],
            [KeyCode::Key3, KeyCode::Kp3],
            [KeyCode::Key4, KeyCode::Kp4],
        ];
        for (keys, wavelength) in preset_keys.into_iter().zip(PRESETS) {
            if keys.into_iter().any(is_key_pressed) {
                self.wavelength = wavelength;
            }
        }
        if is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left) {
            self.fire_requested = true;
        }
    }

    /// Movement direction from the keyboard. Both WASD and ZQSD work, so
    /// QWERTY and AZERTY players are both at home; arrows too.
    fn move_dir() -> (f32, f32) {
        let down = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k)) as i32 as f32;
        let right = down(&[KeyCode::D, KeyCode::Right]) - down(&[KeyCode::A, KeyCode::Q, KeyCode::Left]);
        let south = down(&[KeyCode::S, KeyCode::Down]) - down(&[KeyCode::W, KeyCode::Z, KeyCode::Up]);
        (right, south)
    }

    fn update(&mut self) {
        let tick = 1.0 / RATE;
        if self.paused {
            self.accumulator = 0.0;
            self.fire_requested = false;
            return;
        }
        self.accumulator += get_frame_time() as f64;
        let move_dir = Self::move_dir();
        let aim = self.mouse_aim();
        let mut steps = 0;
        while self.accumulator >= tick && steps < MAX_STEPS_PER_FRAME {
            let fire = std::mem::take(&mut self.fire_requested).then_some(self.wavelength);
            self.arena.step(Input { move_dir, fire, aim });
            self.accumulator -= tick;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            self.accumulator = 0.0;
        }
    }

    /// Direction from the player to the mouse, in map cells. (0, 0) when
    /// the mouse is on the player: the arena then keeps its previous aim.
    fn mouse_aim(&self) -> (f32, f32) {
        let layout = Layout::fit(MAP_WIDTH, MAP_HEIGHT);
        let mouse = layout.screen_to_grid(mouse_position().into());
        let p = self.arena.player();
        let d = mouse - vec2(p.x, p.y);
        if d.length() < 0.5 { (0.0, 0.0) } else { (d.x, d.y) }
    }

    fn draw(&mut self, hud_height: f32) {
        // Only the map is shown: the absorbing margin around it stays hidden.
        let layout = Layout::fit(MAP_WIDTH, MAP_HEIGHT);
        upload_view(self.arena.field(), self.arena.map_origin(), &mut self.image, &self.texture);
        draw_texture_ex(
            &self.texture,
            layout.origin.x,
            layout.origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(MAP_WIDTH as f32, MAP_HEIGHT as f32) * layout.cell),
                ..Default::default()
            },
        );

        // The player: a cross filling its body, with an arc around it while
        // reloading.
        let p = self.arena.player();
        let c = layout.origin + vec2(p.x, p.y) * layout.cell;
        let arm = layout.cell * PLAYER_RADIUS;
        let thickness = (layout.cell * 0.6).max(2.0);
        draw_line(c.x - arm, c.y - arm, c.x + arm, c.y + arm, thickness, PLAYER);
        draw_line(c.x - arm, c.y + arm, c.x + arm, c.y - arm, thickness, PLAYER);
        // Aim guide: the edges of the beam the current wavelength would fire,
        // following the mouse even while paused.
        let to_screen = |(x, y): (f32, f32)| layout.origin + vec2(x, y) * layout.cell;
        for (start, end) in self.arena.beam_guide(self.mouse_aim(), self.wavelength, AIM_LENGTH) {
            let (start, end) = (to_screen(start), to_screen(end));
            draw_line(start.x, start.y, end.x, end.y, 1.5, AIM);
        }
        let reload = self.arena.reload_left();
        if reload > 0.0 {
            draw_arc(c.x, c.y, 48, arm * 1.6, -90.0, 2.0, 360.0 * reload, RELOAD);
        }

        // Frequency as the player feels it: oscillations per second.
        let hertz = RATE as f32 * SPEED / self.wavelength;
        let status = format!(
            "GAME  |  {}  |  wavelength {:.0} cells ({:.1} Hz)  beam {:.0} deg  |  {}  |  {} fps",
            if self.paused { "PAUSED" } else { "RUNNING" },
            self.wavelength,
            hertz,
            beam_angle_deg(self.wavelength),
            if self.arena.ready() { "ready to fire" } else { "reloading" },
            get_fps(),
        );
        let help = "ZQSD/WASD/arrows move  mouse aim  Space/click fire  wheel +/- 1-4 wavelength  \
                    P pause  R restart  Tab playground  Esc quit";
        draw_text(&status, 10.0, hud_height - 28.0, 20.0, LIGHTGRAY);
        draw_text(help, 10.0, hud_height - 8.0, 18.0, GRAY);
    }
}
