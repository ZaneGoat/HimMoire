//! Pure simulation logic for the moire face (no rendering / window dependencies).

pub const SPACING_MIN: f32 = 4.0;
pub const SPACING_MAX: f32 = 12.0;
pub const FRINGE_MIN: f32 = 0.0;
pub const FRINGE_MAX: f32 = 0.012;
pub const SPEED_MIN: f32 = 0.0;
pub const SPEED_MAX: f32 = 1.2;
pub const MAX_EYES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Rest / target position (set by layout while not being dragged).
    pub rx: f32,
    pub ry: f32,
    pub r: f32,
}

impl Eye {
    pub fn new(rx: f32, ry: f32) -> Self {
        Self {
            x: rx,
            y: ry,
            vx: 0.0,
            vy: 0.0,
            rx,
            ry,
            r: 9.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    Auto,
    Neutral,
    Happy,
    Surprised,
    Focused,
    Angry,
}

impl Expression {
    pub const ALL: [Expression; 6] = [
        Expression::Auto,
        Expression::Neutral,
        Expression::Happy,
        Expression::Surprised,
        Expression::Focused,
        Expression::Angry,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Expression::Auto => "Auto",
            Expression::Neutral => "Neutral",
            Expression::Happy => "Happy",
            Expression::Surprised => "Surprised",
            Expression::Focused => "Focused",
            Expression::Angry => "Angry",
        }
    }

    pub fn next(self) -> Expression {
        let idx = Expression::ALL
            .iter()
            .position(|e| *e == self)
            .unwrap_or(0);
        Expression::ALL[(idx + 1) % Expression::ALL.len()]
    }
}

pub struct Theme {
    pub name: &'static str,
    pub color: [f32; 3],
}

pub const THEMES: [Theme; 6] = [
    Theme { name: "Silver", color: [0.93, 0.94, 0.95] },
    Theme { name: "Mint", color: [0.35, 1.0, 0.55] },
    Theme { name: "Blue", color: [0.47, 0.82, 1.0] },
    Theme { name: "Gold", color: [1.0, 0.75, 0.31] },
    Theme { name: "Pink", color: [1.0, 0.43, 0.86] },
    Theme { name: "Violet", color: [0.82, 0.62, 1.0] },
];

/// Inputs used to evaluate the current expression targets.
#[derive(Clone, Copy, Debug)]
pub struct FaceInput {
    pub mx: f32,
    pub my: f32,
    pub avg_x: f32,
    pub avg_y: f32,
    pub min_dist: f32,
    pub dragging: bool,
    pub ripple_age: f32,
    pub ripple_amp: f32,
    pub t: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f32,
    pub y: f32,
    pub amp: f32,
    pub t: f64,
}

impl Ripple {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            amp: 0.0,
            t: -100.0,
        }
    }

    pub fn trigger(x: f32, y: f32, amp: f32, now: f64) -> Self {
        Self { x, y, amp, t: now }
    }

    /// Current ripple strength in [0, 1], decaying linearly over `duration` seconds.
    pub fn shock(&self, now: f64, duration: f32) -> f32 {
        let age = (now - self.t) as f32;
        if age >= 0.0 && age < duration {
            clampf(self.amp * (1.0 - age / duration), 0.0, 1.0)
        } else {
            0.0
        }
    }
}

pub fn clampf(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// Hermite smoothstep that also works when `edge0 > edge1` (inverted range).
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clampf((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rest positions for `n` eyes. When `combined`, all eyes stack at the origin.
pub fn layout(n: usize, spacing: f32, combined: bool) -> Vec<[f32; 2]> {
    let n = n.clamp(1, MAX_EYES);
    let h = 13.0 * spacing;
    if n == 1 {
        return vec![[0.0, 0.0]];
    }
    if combined {
        return vec![[0.0, 0.0]; n];
    }
    match n {
        2 => vec![[-h, 0.0], [h, 0.0]],
        3 => vec![[-h, h * 0.5], [h, h * 0.5], [0.0, -h * 0.9]],
        _ => vec![[-h, -h * 0.6], [h, -h * 0.6], [-h, h * 0.6], [h, h * 0.6]],
    }
}

/// Resize/populate the eye list and update rest targets from the layout.
pub fn relayout(eyes: &mut Vec<Eye>, n: usize, spacing: f32, combined: bool) {
    let n = n.clamp(1, MAX_EYES);
    let pts = layout(n, spacing, combined);
    while eyes.len() < n {
        eyes.push(Eye::new(0.0, 0.0));
    }
    eyes.truncate(n);
    for (eye, p) in eyes.iter_mut().zip(pts.iter()) {
        eye.rx = p[0];
        eye.ry = p[1];
    }
}

/// Convert a screen-space point to the shader's 720p-normalized design space.
pub fn to_design(screen_w: f32, screen_h: f32, px: f32, py: f32) -> (f32, f32) {
    let s = 720.0 / screen_h.max(1.0);
    ((px - screen_w * 0.5) * s, (py - screen_h * 0.5) * s)
}

/// Target eye radius: eyes near each other swell slightly (fuse effect).
pub fn eye_radius_target(nearest_other: f32) -> f32 {
    9.0 * (1.0 + 0.5 * smoothstep(70.0, 0.0, nearest_other))
}

pub fn centroid(eyes: &[Eye]) -> (f32, f32) {
    if eyes.is_empty() {
        return (0.0, 0.0);
    }
    let n = eyes.len() as f32;
    let sx: f32 = eyes.iter().map(|e| e.x).sum();
    let sy: f32 = eyes.iter().map(|e| e.y).sum();
    (sx / n, sy / n)
}

pub fn min_eye_distance(eyes: &[Eye]) -> f32 {
    let mut min = f32::INFINITY;
    for i in 0..eyes.len() {
        for j in (i + 1)..eyes.len() {
            let dx = eyes[i].x - eyes[j].x;
            let dy = eyes[i].y - eyes[j].y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < min {
                min = d;
            }
        }
    }
    if min.is_finite() {
        min
    } else {
        200.0
    }
}

/// Target brow / smile / mouth-open values in [-1, 1], [-1, 1], [0, 1].
pub fn expression_targets(expression: Expression, input: &FaceInput) -> (f32, f32, f32) {
    match expression {
        Expression::Neutral => (0.0, 0.0, 0.12),
        Expression::Happy => (0.2, 0.85, 0.45),
        Expression::Surprised => (0.95, 0.0, 0.9),
        Expression::Focused => (-0.45, -0.15, 0.08),
        Expression::Angry => (-0.9, -0.55, 0.12),
        Expression::Auto => {
            let dx = input.mx - input.avg_x;
            let dy = input.my - input.avg_y;
            let dist = (dx * dx + dy * dy).sqrt();
            let prox = smoothstep(320.0, 40.0, dist);
            let fused = smoothstep(85.0, 10.0, input.min_dist);
            let age = input.ripple_age;
            let shock = if age >= 0.0 && age < 0.7 {
                clampf(input.ripple_amp * (1.0 - age / 0.7), 0.0, 1.0)
            } else {
                0.0
            };
            let (drag_pull, drag_smile, drag_open) = if input.dragging {
                (0.65, -0.35, 0.18)
            } else {
                (0.0, 0.12, 0.03)
            };
            let t_brow = clampf(
                shock * 0.95 + fused * 0.55 - drag_pull + prox * 0.25 + (input.t * 1.4).sin() * 0.04,
                -1.0,
                1.0,
            );
            let t_smile = clampf(
                prox * 0.78 - fused * 0.25 + drag_smile + (input.t * 0.7).sin() * 0.08,
                -1.0,
                1.0,
            );
            let t_open = clampf(
                shock * 0.85
                    + fused * 0.45
                    + drag_open
                    + 0.0f32.max((input.t * 1.4).sin() * 0.04),
                0.0,
                1.0,
            );
            (t_brow, t_smile, t_open)
        }
    }
}

/// Advance eye spring physics and proximity-based radius.
pub fn step_eyes(eyes: &mut [Eye], mx: f32, my: f32, drag: i32, dt: f32, t: f32) {
    for i in 0..eyes.len() {
        let (rx, ry, ex, ey, vx0, vy0) = {
            let e = &eyes[i];
            (e.rx, e.ry, e.x, e.y, e.vx, e.vy)
        };
        let dx = mx - rx;
        let dy = my - ry;
        let dist = (dx * dx + dy * dy).sqrt().max(0.0001);
        let look = if drag == i as i32 {
            0.0
        } else {
            (dist / 260.0).min(1.0) * 16.0
        };
        let tx = rx + (dx / dist) * look + (t * 0.8 + i as f32).sin() * 2.5;
        let ty = ry + (dy / dist) * look + (t * 1.1 + i as f32).cos() * 1.8;
        let vx = vx0 + (140.0 * (tx - ex) - 15.0 * vx0) * dt;
        let vy = vy0 + (140.0 * (ty - ey) - 15.0 * vy0) * dt;
        let e = &mut eyes[i];
        e.vx = vx;
        e.vy = vy;
        e.x = ex + vx * dt;
        e.y = ey + vy * dt;
    }

    for i in 0..eyes.len() {
        let mut near = f32::MAX;
        for j in 0..eyes.len() {
            if i == j {
                continue;
            }
            let dx = eyes[i].x - eyes[j].x;
            let dy = eyes[i].y - eyes[j].y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < near {
                near = d;
            }
        }
        let target = eye_radius_target(near);
        eyes[i].r += (target - eyes[i].r) * (dt * 9.0).min(1.0);
    }
}

/// Target tilt (radians-ish) for the plane wobble driven by pointer position.
pub fn tilt_targets(mx: f32, my: f32) -> (f32, f32) {
    let tx = clampf(my / 360.0, -1.0, 1.0) * 0.28;
    let ty = -clampf(mx / 360.0, -1.0, 1.0) * 0.28;
    (tx, ty)
}

/// Advance the damped-spring tilt toward its target.
pub fn step_tilt(
    mx: f32,
    my: f32,
    dt: f32,
    tilt: &mut (f32, f32),
    vel: &mut (f32, f32),
) {
    let (ttx, tty) = tilt_targets(mx, my);
    vel.0 += (90.0 * (ttx - tilt.0) - 12.0 * vel.0) * dt;
    tilt.0 += vel.0 * dt;
    vel.1 += (90.0 * (tty - tilt.1) - 12.0 * vel.1) * dt;
    tilt.1 += vel.1 * dt;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_counts_and_combined() {
        for n in 1..=MAX_EYES {
            assert_eq!(layout(n, 7.0, false).len(), n);
            assert_eq!(layout(n, 7.0, true).len(), n);
            assert!(layout(n, 7.0, true).iter().all(|p| *p == [0.0, 0.0]));
        }
        // out-of-range n is clamped
        assert_eq!(layout(0, 7.0, false).len(), 1);
        assert_eq!(layout(99, 7.0, false).len(), 4);
    }

    #[test]
    fn layout_two_eyes_symmetric() {
        let pts = layout(2, 7.0, false);
        let h = 13.0 * 7.0;
        assert_eq!(pts, vec![[-h, 0.0], [h, 0.0]]);
        assert_eq!(layout(2, 7.0, true), vec![[0.0, 0.0], [0.0, 0.0]]);
    }

    #[test]
    fn layout_three_and_four_eyes() {
        let h = 13.0 * 5.0;
        let three = layout(3, 5.0, false);
        assert_eq!(three, vec![[-h, h * 0.5], [h, h * 0.5], [0.0, -h * 0.9]]);
        let four = layout(4, 5.0, false);
        assert_eq!(
            four,
            vec![[-h, -h * 0.6], [h, -h * 0.6], [-h, h * 0.6], [h, h * 0.6]]
        );
    }

    #[test]
    fn relayout_resizes_and_sets_rest_targets() {
        let mut eyes = Vec::new();
        relayout(&mut eyes, 2, 7.0, false);
        assert_eq!(eyes.len(), 2);
        assert_eq!(eyes[0].rx, -91.0);
        assert_eq!(eyes[1].rx, 91.0);

        relayout(&mut eyes, 4, 7.0, false);
        assert_eq!(eyes.len(), 4);

        relayout(&mut eyes, 3, 7.0, true);
        assert_eq!(eyes.len(), 3);
        assert!(eyes.iter().all(|e| e.rx == 0.0 && e.ry == 0.0));
    }

    #[test]
    fn to_design_center_and_scale() {
        let (x, y) = to_design(1280.0, 720.0, 640.0, 360.0);
        assert_eq!((x, y), (0.0, 0.0));
        let (x, y) = to_design(1280.0, 720.0, 640.0 + 100.0, 360.0 + 50.0);
        assert_eq!((x, y), (100.0, 50.0));
        // 1440p: design space is 720 units tall, so 2 screen pixels = 1 design unit
        let (x, y) = to_design(2560.0, 1440.0, 1280.0 + 20.0, 720.0 + 40.0);
        assert_eq!((x, y), (10.0, 20.0));
    }

    #[test]
    fn smoothstep_handles_inverted_edges() {
        assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 0.5), 0.5);
        assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
        // inverted: high near 0, low near 1
        assert_eq!(smoothstep(1.0, 0.0, 0.0), 1.0);
        assert_eq!(smoothstep(1.0, 0.0, 0.5), 0.5);
        assert_eq!(smoothstep(1.0, 0.0, 1.0), 0.0);
    }

    #[test]
    fn expression_presets_match_original() {
        let input = FaceInput {
            mx: 0.0,
            my: 0.0,
            avg_x: 0.0,
            avg_y: 0.0,
            min_dist: 200.0,
            dragging: false,
            ripple_age: 10.0,
            ripple_amp: 0.0,
            t: 0.0,
        };
        assert_eq!(expression_targets(Expression::Neutral, &input), (0.0, 0.0, 0.12));
        assert_eq!(expression_targets(Expression::Happy, &input), (0.2, 0.85, 0.45));
        assert_eq!(expression_targets(Expression::Surprised, &input), (0.95, 0.0, 0.9));
        assert_eq!(expression_targets(Expression::Focused, &input), (-0.45, -0.15, 0.08));
        assert_eq!(expression_targets(Expression::Angry, &input), (-0.9, -0.55, 0.12));
    }

    #[test]
    fn expression_auto_reacts_to_pointer_and_fusion() {
        let near = FaceInput {
            mx: 0.0,
            my: 0.0,
            avg_x: 0.0,
            avg_y: 0.0,
            min_dist: 10.0,
            dragging: false,
            ripple_age: 10.0,
            ripple_amp: 0.0,
            t: 0.0,
        };
        let far = FaceInput {
            mx: 0.0,
            my: 0.0,
            avg_x: 500.0,
            avg_y: 500.0,
            min_dist: 200.0,
            ..near
        };
        let (nb, ns, no) = expression_targets(Expression::Auto, &near);
        let (fb, fs, fo) = expression_targets(Expression::Auto, &far);
        assert!(nb > fb, "fused eyes should raise brows more: {nb} vs {fb}");
        assert!(ns > fs, "near pointer should smile more: {ns} vs {fs}");
        assert!(no > fo, "fused eyes should open mouth more: {no} vs {fo}");
    }

    #[test]
    fn expression_auto_shock_opens_mouth() {
        let calm = FaceInput {
            mx: 0.0,
            my: 0.0,
            avg_x: 0.0,
            avg_y: 0.0,
            min_dist: 200.0,
            dragging: false,
            ripple_age: 10.0,
            ripple_amp: 0.0,
            t: 0.0,
        };
        let shocked = FaceInput {
            ripple_age: 0.1,
            ripple_amp: 1.0,
            ..calm
        };
        let (cb, _, co) = expression_targets(Expression::Auto, &calm);
        let (sb, _, so) = expression_targets(Expression::Auto, &shocked);
        assert!(sb > cb + 0.3);
        assert!(so > co + 0.3);
    }

    #[test]
    fn ripple_shock_decays() {
        let r = Ripple::trigger(10.0, 20.0, 1.0, 100.0);
        assert_eq!(r.shock(100.0, 1.1), 1.0);
        assert!((r.shock(100.55, 1.1) - 0.5).abs() < 1e-4);
        assert_eq!(r.shock(101.2, 1.1), 0.0);
        assert_eq!(Ripple::new().shock(100.0, 1.1), 0.0);
        // partial amplitude
        let half = Ripple::trigger(0.0, 0.0, 0.5, 0.0);
        assert_eq!(half.shock(0.0, 1.0), 0.5);
    }

    #[test]
    fn metrics_centroid_and_min_distance() {
        let empty: Vec<Eye> = Vec::new();
        assert_eq!(centroid(&empty), (0.0, 0.0));
        assert_eq!(min_eye_distance(&empty), 200.0);

        let mut eyes = vec![Eye::new(0.0, 0.0), Eye::new(10.0, 0.0), Eye::new(10.0, 10.0)];
        for e in eyes.iter_mut() {
            e.x = e.rx;
            e.y = e.ry;
        }
        let (cx, cy) = centroid(&eyes);
        assert!((cx - 20.0 / 3.0).abs() < 1e-5);
        assert!((cy - 10.0 / 3.0).abs() < 1e-5);
        assert!((min_eye_distance(&eyes) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn eye_radius_grows_when_fused() {
        assert_eq!(eye_radius_target(200.0), 9.0);
        assert_eq!(eye_radius_target(0.0), 13.5);
        assert!(eye_radius_target(20.0) > eye_radius_target(60.0));
    }

    #[test]
    fn step_eyes_returns_to_rest_position() {
        let mut eyes = vec![Eye::new(100.0, 0.0)];
        eyes[0].x = 0.0;
        let drag = -1;
        let mx = 0.0;
        let my = 0.0;
        // simulate a few seconds at 60 fps with no mouse movement
        let mut t = 0.0f32;
        for _ in 0..600 {
            t += 1.0 / 60.0;
            // freeze the look target contribution by resetting rest target each step
            step_eyes(&mut eyes, mx, my, drag, 1.0 / 60.0, t);
        }
        // spring approaches target (rest 100 + small wobble offset); must be close to 100
        assert!((eyes[0].x - 100.0).abs() < 10.0, "x = {}", eyes[0].x);
        assert!((eyes[0].y).abs() < 10.0, "y = {}", eyes[0].y);
    }

    #[test]
    fn step_tilt_converges_to_target() {
        let mut tilt = (0.0, 0.0);
        let mut vel = (0.0, 0.0);
        let (tx, ty) = tilt_targets(360.0, 360.0);
        for _ in 0..600 {
            step_tilt(360.0, 360.0, 1.0 / 60.0, &mut tilt, &mut vel);
        }
        assert!((tilt.0 - tx).abs() < 1e-3);
        assert!((tilt.1 - ty).abs() < 1e-3);
    }

    #[test]
    fn expression_cycle_visits_all_six() {
        let mut e = Expression::Auto;
        for _ in 0..6 {
            e = e.next();
        }
        assert_eq!(e, Expression::Auto);
    }
}
