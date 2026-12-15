//! Small immediate-mode widgets drawn with macroquad shapes/text.

use macroquad::prelude::*;

fn text_color() -> Color {
    Color::from_rgba(238, 241, 246, 255)
}

fn muted_color() -> Color {
    Color::from_rgba(160, 168, 180, 255)
}

pub fn point_in_rect(p: Vec2, r: Rect) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

fn mouse_vec() -> Vec2 {
    let (x, y) = mouse_position();
    vec2(x, y)
}

/// Draw a pill toast message centered at `screen_w / 2` when visible.
pub struct Toast {
    text: String,
    shown_at: f64,
    until: f64,
}

impl Toast {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            shown_at: 0.0,
            until: 0.0,
        }
    }

    pub fn show(&mut self, text: impl Into<String>, now: f64, duration: f64) {
        self.text = text.into();
        self.shown_at = now;
        self.until = now + duration;
    }

    pub fn visible(&self, now: f64) -> bool {
        now < self.until && !self.text.is_empty()
    }

    pub fn draw(&self, screen_w: f32, y: f32, now: f64) {
        if !self.visible(now) {
            return;
        }
        let fade_in = ((now - self.shown_at) / 0.12).clamp(0.0, 1.0);
        let fade_out = ((self.until - now) / 0.18).clamp(0.0, 1.0);
        let alpha = (220.0 * fade_in.min(fade_out)) as u8;
        let y = y + 4.0 * (1.0 - fade_in as f32);
        let dims = measure_text(&self.text, None, 20, 1.0);
        let w = dims.width + 28.0;
        let h = 34.0;
        let x = (screen_w - w) * 0.5;
        draw_rectangle(x, y, w, h, Color::from_rgba(18, 20, 26, alpha));
        draw_rectangle_lines(
            x,
            y,
            w,
            h,
            1.0,
            Color::from_rgba(255, 255, 255, (40.0 * fade_in.min(fade_out)) as u8),
        );
        draw_text(&self.text, x + 14.0, y + 22.0, 20.0, Color::from_rgba(240, 244, 250, alpha));
    }
}

/// Returns true on the frame the button is clicked.
pub fn draw_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool) -> bool {
    let rect = Rect::new(x, y, w, h);
    let m = mouse_vec();
    let hovered = point_in_rect(m, rect);
    let bg = if hovered || active {
        Color::from_rgba(50, 55, 65, 235)
    } else {
        Color::from_rgba(20, 22, 28, 210)
    };
    let border = if hovered || active {
        Color::from_rgba(255, 255, 255, 90)
    } else {
        Color::from_rgba(255, 255, 255, 35)
    };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.0, border);
    let dims = measure_text(label, None, 18, 1.0);
    draw_text(
        label,
        x + (w - dims.width) * 0.5,
        y + (h + dims.height) * 0.5 - 2.0,
        18.0,
        text_color(),
    );
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

/// Horizontal slider; returns the (possibly updated) value.
pub fn draw_slider(x: f32, y: f32, w: f32, label: &str, value: f32, min: f32, max: f32) -> f32 {
    let hit_h = 24.0;
    draw_text(label, x, y - 4.0, 16.0, muted_color());
    let track_y = y + 6.0;
    let track_h = 4.0;
    draw_rectangle(x, track_y, w, track_h, Color::from_rgba(80, 85, 95, 255));
    let t = ((value - min) / (max - min)).clamp(0.0, 1.0);
    let kx = x + t * w;
    draw_rectangle(x, track_y, t * w, track_h, Color::from_rgba(200, 210, 225, 255));
    draw_circle(kx, track_y + track_h * 0.5, 6.0, Color::from_rgba(235, 240, 246, 255));

    let hit = Rect::new(x - 6.0, y - 6.0, w + 12.0, hit_h + 10.0);
    let m = mouse_vec();
    if point_in_rect(m, hit) && is_mouse_button_down(MouseButton::Left) {
        let nt = ((m.x - x) / w).clamp(0.0, 1.0);
        return min + nt * (max - min);
    }
    value
}

/// Centered muted text line, e.g. the top hint.
pub fn draw_centered_text(text: &str, screen_w: f32, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, (screen_w - dims.width) * 0.5, y, size as f32, color);
}
