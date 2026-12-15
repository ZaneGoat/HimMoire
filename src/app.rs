//! Application state, input handling, simulation step, and rendering.

use macroquad::prelude::*;

use crate::shader::make_material;
use crate::sim::*;
use crate::ui::{self, Toast};

const DOCK_H: f32 = 104.0;
const DOCK_MARGIN: f32 = 10.0;
const DOCK_MAX_W: f32 = 980.0;
const DOUBLE_CLICK_SECONDS: f64 = 0.32;
const DRAG_PICK_RADIUS: f32 = 52.0;
const SNAP_RADIUS: f32 = 26.0;
const TOAST_SECONDS: f64 = 1.5;

pub struct App {
    material: Material,

    spacing: f32,
    thick: f32,
    fringe: f32,
    speed: f32,
    phase: f32,
    theme: usize,
    n: usize,
    combined: bool,
    running: bool,
    drag: i32,
    ui_hidden: bool,
    expression: Expression,

    /// Pointer position in design space.
    mx: f32,
    my: f32,
    tilt_x: f32,
    tilt_y: f32,
    tvx: f32,
    tvy: f32,
    cur_brow: f32,
    cur_smile: f32,
    cur_open: f32,
    eye_openness: f32,
    blink_phase: f32,
    blink_wait: f32,
    blink_index: u32,

    ripple: Ripple,
    suppress_click: bool,
    last_click_time: f64,
    toast: Toast,
    eyes: Vec<Eye>,
    start: f64,
}

fn dock_rect(screen: Vec2) -> Rect {
    let w = (screen.x - 2.0 * DOCK_MARGIN).min(DOCK_MAX_W).max(0.0);
    let x = (screen.x - w) * 0.5;
    let y = screen.y - DOCK_H - DOCK_MARGIN;
    Rect::new(x, y, w, DOCK_H)
}

impl App {
    pub fn new() -> Self {
        let mut eyes = Vec::new();
        relayout(&mut eyes, 2, 7.0, false);
        for e in eyes.iter_mut() {
            e.x = e.rx;
            e.y = e.ry;
        }
        Self {
            material: make_material(),
            spacing: 7.0,
            thick: 1.45,
            fringe: 0.004,
            speed: 0.35,
            phase: 0.0,
            theme: 0,
            n: 2,
            combined: false,
            running: true,
            drag: -1,
            ui_hidden: false,
            expression: Expression::Auto,
            mx: 0.0,
            my: 0.0,
            tilt_x: 0.0,
            tilt_y: 0.0,
            tvx: 0.0,
            tvy: 0.0,
            cur_brow: 0.0,
            cur_smile: 0.0,
            cur_open: 0.12,
            eye_openness: 1.0,
            blink_phase: -1.0,
            blink_wait: 2.8,
            blink_index: 0,
            ripple: Ripple::new(),
            suppress_click: false,
            last_click_time: -10.0,
            toast: Toast::new(),
            eyes,
            start: get_time(),
        }
    }

    fn set_eye_count(&mut self, count: usize) {
        self.n = count.clamp(1, MAX_EYES);
        self.combined = false;
        relayout(&mut self.eyes, self.n, self.spacing, self.combined);
    }

    fn toggle_combine(&mut self) {
        self.combined = !self.combined;
        relayout(&mut self.eyes, self.n, self.spacing, self.combined);
    }

    fn trigger_blink(&mut self) {
        self.blink_phase = 0.0;
    }

    /// Handle canvas pointer + keyboard input for one frame.
    fn handle_input(&mut self, now: f64, design: (f32, f32), mouse_over_ui: bool) {
        let (dmx, dmy) = design;
        // The original tracks pointermove across the whole window.
        self.mx = dmx;
        self.my = dmy;

        if is_key_pressed(KeyCode::H) {
            self.ui_hidden = !self.ui_hidden;
        }
        if is_key_pressed(KeyCode::Space) {
            self.running = !self.running;
        }
        if is_key_pressed(KeyCode::C) {
            self.toggle_combine();
        }
        if is_key_pressed(KeyCode::B) {
            self.trigger_blink();
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            if mouse_over_ui {
                // A click on the dock is not a canvas click: reset drag/double-click state.
                self.drag = -1;
                self.last_click_time = -10.0;
                self.suppress_click = false;
            } else if now - self.last_click_time < DOUBLE_CLICK_SECONDS {
                // double-click on canvas: split combined eyes
                self.combined = false;
                relayout(&mut self.eyes, self.n, self.spacing, self.combined);
                self.toast.show("Eyes split", now, TOAST_SECONDS);
                self.drag = -1;
                self.suppress_click = true;
                self.last_click_time = -10.0;
            } else {
                self.last_click_time = now;
                let mut best = DRAG_PICK_RADIUS;
                let mut picked = -1i32;
                for (i, e) in self.eyes.iter().enumerate() {
                    let dx = e.x - dmx;
                    let dy = e.y - dmy;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < best {
                        best = d;
                        picked = i as i32;
                    }
                }
                if picked >= 0 {
                    self.drag = picked;
                    self.suppress_click = true;
                }
            }
        }

        if !mouse_over_ui && is_mouse_button_down(MouseButton::Left) && self.drag >= 0 {
            let drag_idx = self.drag as usize;
            let mut tx = dmx;
            let mut ty = dmy;
            for (i, e) in self.eyes.iter().enumerate() {
                if i != drag_idx {
                    let dx = dmx - e.rx;
                    let dy = dmy - e.ry;
                    if (dx * dx + dy * dy).sqrt() < SNAP_RADIUS {
                        tx = e.rx;
                        ty = e.ry;
                    }
                }
            }
            if let Some(e) = self.eyes.get_mut(drag_idx) {
                e.rx = tx;
                e.ry = ty;
            }
        }

        if is_mouse_button_released(MouseButton::Left) {
            if !mouse_over_ui && self.drag < 0 && !self.suppress_click {
                // plain click on empty space: shockwave
                self.ripple = Ripple::trigger(dmx, dmy, 1.0, now);
            }
            self.drag = -1;
            self.suppress_click = false;
        }
    }

    fn step(&mut self, now: f64, dt: f32, t: f32) {
        if self.blink_phase < 0.0 {
            self.blink_wait -= dt;
            if self.blink_wait <= 0.0 {
                self.blink_phase = 0.0;
            }
        }
        if self.blink_phase >= 0.0 {
            self.blink_phase = (self.blink_phase + dt / 0.24).min(1.0);
            let closing = if self.blink_phase < 0.5 {
                smoothstep(0.0, 0.5, self.blink_phase)
            } else {
                1.0 - smoothstep(0.5, 1.0, self.blink_phase)
            };
            self.eye_openness = 1.0 - 0.96 * closing;
            if self.blink_phase >= 1.0 {
                self.blink_phase = -1.0;
                self.eye_openness = 1.0;
                self.blink_index += 1;
                let variation = (self.blink_index as f32 * 12.9898).sin() * 0.5 + 0.5;
                self.blink_wait = 2.8 + variation * 2.2;
            }
        }

        let (avg_x, avg_y) = centroid(&self.eyes);
        let min_dist = min_eye_distance(&self.eyes);
        let face_in = FaceInput {
            mx: self.mx,
            my: self.my,
            avg_x,
            avg_y,
            min_dist,
            dragging: self.drag >= 0,
            ripple_age: (now - self.ripple.t) as f32,
            ripple_amp: self.ripple.amp,
            t,
        };
        let (t_brow, t_smile, t_open) = expression_targets(self.expression, &face_in);
        let lerp = (dt * 6.5).min(1.0);
        self.cur_brow += (t_brow - self.cur_brow) * lerp;
        self.cur_smile += (t_smile - self.cur_smile) * lerp;
        self.cur_open += (t_open - self.cur_open) * lerp;

        let mut tilt = (self.tilt_x, self.tilt_y);
        let mut vel = (self.tvx, self.tvy);
        step_tilt(self.mx, self.my, dt, &mut tilt, &mut vel);
        self.tilt_x = tilt.0;
        self.tilt_y = tilt.1;
        self.tvx = vel.0;
        self.tvy = vel.1;

        step_eyes(&mut self.eyes, self.mx, self.my, self.drag, dt, t);

        if self.running {
            self.phase = (self.phase + self.speed * dt) % 1.0;
        }
    }

    fn draw_face(&self, screen: Vec2, now: f64) {
        let (avg_x, avg_y) = centroid(&self.eyes);
        let eye = |i: usize| -> Vec4 {
            match self.eyes.get(i) {
                Some(e) => Vec4::new(e.x, e.y, e.r, self.eye_openness),
                None => Vec4::new(0.0, 0.0, 0.0, 0.0),
            }
        };
        let r_age = (now - self.ripple.t) as f32;
        let ripple_amp = self.ripple.shock(now, 1.1);
        let theme = &THEMES[self.theme];

        gl_use_material(&self.material);
        let m = &self.material;
        m.set_uniform("uRes", Vec2::new(screen.x, screen.y));
        m.set_uniform("uTilt", Vec2::new(self.tilt_x, self.tilt_y));
        m.set_uniform(
            "uLight",
            Vec2::new(
                clampf(self.mx / 360.0, -1.0, 1.0),
                clampf(self.my / 360.0, -1.0, 1.0),
            ),
        );
        m.set_uniform("uEye0", eye(0));
        m.set_uniform("uEye1", eye(1));
        m.set_uniform("uEye2", eye(2));
        m.set_uniform("uEye3", eye(3));
        m.set_uniform("uEyeCount", self.eyes.len() as f32);
        m.set_uniform("uSpacing", self.spacing);
        m.set_uniform("uThick", self.thick);
        m.set_uniform("uPhase", self.phase);
        m.set_uniform("uFringe", self.fringe);
        m.set_uniform(
            "uColor",
            Vec3::new(theme.color[0], theme.color[1], theme.color[2]),
        );
        m.set_uniform(
            "uFace",
            Vec3::new(self.cur_brow, self.cur_smile, self.cur_open),
        );
        m.set_uniform("uMouth", Vec2::new(avg_x, avg_y + 118.0));
        m.set_uniform(
            "uRipple",
            Vec4::new(self.ripple.x, self.ripple.y, r_age, ripple_amp),
        );
        draw_rectangle(0.0, 0.0, screen.x, screen.y, WHITE);
        gl_use_default_material();
    }

    fn draw_hud(&self, screen: Vec2) {
        ui::draw_centered_text(
            "Drag to explore  ·  Double-click to split  ·  Click to ripple",
            screen.x,
            54.0,
            15,
            Color::from_rgba(160, 168, 180, 210),
        );
        ui::draw_centered_text(
            "B blink  |  C combine  |  Space pause  |  H hide controls",
            screen.x,
            76.0,
            13,
            Color::from_rgba(125, 135, 150, 190),
        );
        let theme = THEMES[self.theme].color;
        draw_circle(9.0, 19.0, 3.0, Color::new(theme[0], theme[1], theme[2], 0.9));
        draw_text("HIM", 18.0, 25.0, 18.0, Color::from_rgba(235, 239, 246, 240));
        draw_text("REACTIVE MOIRÉ FACE", 18.0, 42.0, 12.0, Color::from_rgba(150, 160, 175, 210));
        let fps_s = format!("{} FPS", get_fps());
        let fd = measure_text(&fps_s, None, 14, 1.0);
        draw_text(
            &fps_s,
            screen.x - fd.width - 10.0,
            20.0,
            14.0,
            Color::from_rgba(150, 160, 175, 150),
        );
    }

    fn draw_dock(&mut self, screen: Vec2, now: f64) {
        let dock = dock_rect(screen);
        draw_rectangle(dock.x, dock.y, dock.w, dock.h, Color::from_rgba(10, 12, 16, 195));
        draw_rectangle_lines(
            dock.x,
            dock.y,
            dock.w,
            dock.h,
            1.0,
            Color::from_rgba(255, 255, 255, 30),
        );
        let theme = THEMES[self.theme].color;
        draw_rectangle(
            dock.x + 1.0,
            dock.y + 1.0,
            (dock.w - 2.0).max(0.0),
            2.0,
            Color::new(theme[0], theme[1], theme[2], 0.78),
        );

        // Row 1: buttons
        let by = dock.y + 12.0;
        let bh = 30.0;
        let gap = 8.0;
        let mut bx = dock.x + 12.0;

        if ui::draw_button(bx, by, 72.0, bh, "+ Eye", false) {
            let new_n = self.n + 1;
            self.set_eye_count(new_n);
        }
        bx += 72.0 + gap;

        if ui::draw_button(bx, by, 72.0, bh, "- Eye", false) {
            let new_n = self.n.saturating_sub(1).max(1);
            self.set_eye_count(new_n);
        }
        bx += 72.0 + gap;

        let combine_label = if self.combined { "Split" } else { "Combine" };
        if ui::draw_button(bx, by, 84.0, bh, combine_label, self.combined) {
            self.toggle_combine();
        }
        bx += 84.0 + gap;

        let pause_label = if self.running { "Pause" } else { "Play" };
        if ui::draw_button(bx, by, 68.0, bh, pause_label, !self.running) {
            self.running = !self.running;
        }
        bx += 68.0 + gap;

        if ui::draw_button(bx, by, 68.0, bh, THEMES[self.theme].name, false) {
            self.theme = (self.theme + 1) % THEMES.len();
            self.toast
                .show(format!("Theme: {}", THEMES[self.theme].name), now, TOAST_SECONDS);
        }
        bx += 68.0 + gap;

        if ui::draw_button(
            bx,
            by,
            100.0,
            bh,
            self.expression.label(),
            self.expression != Expression::Auto,
        ) {
            self.expression = self.expression.next();
        }
        // Row 2: sliders + status
        let sy = dock.y + 66.0;
        let sw = 130.0;
        let mut sx = dock.x + 16.0;

        let new_spacing = ui::draw_slider(
            sx,
            sy,
            sw,
            "Spacing",
            self.spacing,
            SPACING_MIN,
            SPACING_MAX,
        );
        if (new_spacing - self.spacing).abs() > f32::EPSILON {
            self.spacing = new_spacing;
            relayout(&mut self.eyes, self.n, self.spacing, self.combined);
        }
        sx += sw + 26.0;

        self.fringe = ui::draw_slider(sx, sy, sw, "Fringe", self.fringe, FRINGE_MIN, FRINGE_MAX);
        sx += sw + 26.0;

        self.speed = ui::draw_slider(sx, sy, sw, "Speed", self.speed, SPEED_MIN, SPEED_MAX);
        sx += sw + 26.0;

        let status = format!(
            "Eyes: {}  |  {}",
            self.n,
            if self.running { "Running" } else { "Paused" }
        );
        draw_text(&status, sx, sy + 14.0, 16.0, Color::from_rgba(160, 168, 180, 220));
        let status_width = measure_text(&status, None, 16, 1.0).width;
        if ui::draw_button(sx + status_width + 16.0, dock.y + 62.0, 64.0, 30.0, "Blink", false) {
            self.trigger_blink();
        }
    }

    /// Advance and draw one frame. Call `next_frame().await` after this.
    pub fn frame(&mut self) {
        let now = get_time();
        let dt = get_frame_time().min(0.033);
        let t = (now - self.start) as f32;
        let screen = vec2(screen_width(), screen_height());
        let (mxs, mys) = mouse_position();
        let mouse = vec2(mxs, mys);
        let design = to_design(screen.x, screen.y, mxs, mys);
        let mouse_over_ui = !self.ui_hidden && ui::point_in_rect(mouse, dock_rect(screen));

        self.handle_input(now, design, mouse_over_ui);
        self.step(now, dt, t);
        self.draw_face(screen, now);

        if !self.ui_hidden {
            self.draw_hud(screen);
            self.draw_dock(screen, now);
        }
        self.toast.draw(screen.x, 96.0, now);
    }
}
