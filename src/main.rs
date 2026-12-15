//! Him — Reactive Moire Face: Rust desktop port of the original HTML/WebGL2 demo.
//!
//! Module overview:
//! - `sim`: pure simulation logic (eyes, layout, expressions, ripple) with unit tests
//! - `shader`: fullscreen GLSL moire shader + macroquad material setup
//! - `ui`: immediate-mode widgets (buttons, sliders, toast, text)
//! - `app`: application state, input handling, and per-frame update/draw

mod app;
mod shader;
mod sim;
mod ui;

use macroquad::prelude::*;

const WINDOW_W: f32 = 1280.0;
const WINDOW_H: f32 = 800.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Him — Reactive Moiré Face".to_owned(),
        window_width: WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = app::App::new();
    loop {
        app.frame();
        next_frame().await;
    }
}
