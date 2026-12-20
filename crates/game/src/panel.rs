// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimal immediate-mode side panel: labels, sliders, buttons.
//!
//! Hand-rolled rather than macroquad's `ui` module: its sliders embed a text
//! box that grabs keyboard focus, which would clash with our shortcuts.

use std::ops::RangeInclusive;

use macroquad::prelude::*;

const ROW: f32 = 26.0;
const PAD: f32 = 12.0;
const FONT: f32 = 18.0;
const BUTTON_GAP: f32 = 8.0;

const BACKGROUND: Color = Color::new(0.10, 0.10, 0.13, 0.92);
const BORDER: Color = Color::new(0.30, 0.30, 0.36, 1.0);
const TEXT: Color = LIGHTGRAY;
const VALUE: Color = WHITE;
const TRACK: Color = Color::new(0.22, 0.22, 0.27, 1.0);
const FILL: Color = Color::new(1.0, 0.59, 0.16, 1.0);
const BUTTON: Color = Color::new(0.20, 0.20, 0.25, 1.0);
const BUTTON_HOVER: Color = Color::new(0.30, 0.30, 0.38, 1.0);

pub struct Panel {
    rect: Rect,
    /// Slider being dragged. Kept across frames so a drag continues even
    /// when the mouse leaves the slider or the panel.
    active: Option<&'static str>,
    /// Vertical position of the next row while laying out a frame.
    cursor: f32,
}

impl Panel {
    pub fn new(width: f32, rows: u32) -> Self {
        let height = 2.0 * PAD + rows as f32 * ROW;
        Self { rect: Rect::new(0.0, 0.0, width, height), active: None, cursor: 0.0 }
    }

    pub fn place_top_right(&mut self, top_right: Vec2) {
        self.rect.x = top_right.x - self.rect.w;
        self.rect.y = top_right.y;
    }

    /// Whether the mouse belongs to the panel this frame, so the world
    /// underneath must ignore it.
    pub fn captures_mouse(&self, mouse: Vec2) -> bool {
        self.active.is_some() || self.rect.contains(mouse)
    }

    pub fn begin(&mut self) {
        if !is_mouse_button_down(MouseButton::Left) {
            self.active = None;
        }
        let r = self.rect;
        draw_rectangle(r.x, r.y, r.w, r.h, BACKGROUND);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, BORDER);
        self.cursor = r.y + PAD;
    }

    pub fn label(&mut self, text: &str) {
        draw_text(text, self.rect.x + PAD, self.baseline(), FONT, TEXT);
        self.cursor += ROW;
    }

    /// Label + value text on one row, a draggable track on the next.
    /// `format` renders the value for display. Returns whether it changed.
    pub fn slider(
        &mut self,
        label: &'static str,
        value: &mut f32,
        range: RangeInclusive<f32>,
        format: impl Fn(f32) -> String,
    ) -> bool {
        let (x, w) = (self.rect.x + PAD, self.rect.w - 2.0 * PAD);
        let text_baseline = self.baseline();
        self.cursor += ROW;

        let track = Rect::new(x, self.cursor + 4.0, w, 10.0);
        let hitbox = Rect::new(track.x - 4.0, track.y - 8.0, track.w + 8.0, track.h + 16.0);
        let mouse: Vec2 = mouse_position().into();
        if is_mouse_button_pressed(MouseButton::Left) && hitbox.contains(mouse) {
            self.active = Some(label);
        }

        let (lo, hi) = (*range.start(), *range.end());
        let mut changed = false;
        if self.active == Some(label) {
            let t = ((mouse.x - track.x) / track.w).clamp(0.0, 1.0);
            let new = lo + t * (hi - lo);
            changed = new != *value;
            *value = new;
        }

        let shown = format(*value);
        let shown_w = measure_text(&shown, None, FONT as u16, 1.0).width;
        draw_text(label, x, text_baseline, FONT, TEXT);
        draw_text(&shown, x + w - shown_w, text_baseline, FONT, VALUE);

        let t = ((*value - lo) / (hi - lo)).clamp(0.0, 1.0);
        draw_rectangle(track.x, track.y, track.w, track.h, TRACK);
        draw_rectangle(track.x, track.y, track.w * t, track.h, FILL);
        draw_rectangle(track.x + track.w * t - 2.0, track.y - 4.0, 4.0, track.h + 8.0, WHITE);
        self.cursor += ROW;
        changed
    }

    /// A row of equal-width buttons. Returns the index of the one clicked.
    pub fn buttons<const N: usize>(&mut self, labels: [&str; N]) -> Option<usize> {
        let inner = self.rect.w - 2.0 * PAD;
        let w = (inner - BUTTON_GAP * (N - 1) as f32) / N as f32;
        let mouse: Vec2 = mouse_position().into();
        let mut clicked = None;
        for (i, label) in labels.into_iter().enumerate() {
            let r = Rect::new(self.rect.x + PAD + i as f32 * (w + BUTTON_GAP), self.cursor, w, ROW - 2.0);
            let hover = self.active.is_none() && r.contains(mouse);
            draw_rectangle(r.x, r.y, r.w, r.h, if hover { BUTTON_HOVER } else { BUTTON });
            let label_w = measure_text(label, None, FONT as u16, 1.0).width;
            draw_text(label, r.x + (r.w - label_w) / 2.0, self.baseline(), FONT, TEXT);
            if hover && is_mouse_button_pressed(MouseButton::Left) {
                clicked = Some(i);
            }
        }
        self.cursor += ROW;
        clicked
    }

    fn baseline(&self) -> f32 {
        self.cursor + ROW * 0.65
    }
}
