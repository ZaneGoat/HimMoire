# Him — Reactive Moire Face (Rust port)

A Rust desktop port of `Him — Reactive Moire Face.html` (the original HTML file is left untouched).

This version recreates the interactive moiré face using `macroquad` + a fullscreen GLSL fragment shader.

## Screenshot

![Him — Reactive Moiré Face in the default silver theme](screenshots/face-default.png)

## Features
- Reactive moiré face (eyes, brows, mouth) rendered with concentric line interference
- Drag eyes (they snap/fuse when close); double-click to split
- Click empty space for a shockwave ripple
- Expression presets: Auto / Neutral / Happy / Surprised / Focused / Angry
- Automatic blinks (every ~2.8–5 seconds) plus a Blink button and `B` shortcut for a manual blink
- Controls for spacing, fringe (chromatic shift), and animation speed
- Combine/Split, Add/Remove eye, Pause/Play, Color theme (Silver, Mint, Blue, Gold, Pink, Violet)
- Keyboard shortcuts: `H` hide UI, `Space` pause, `C` combine/split, `B` blink

## Not included (from the original web version)
- Webcam feed / camera-based interaction
- Device motion/orientation sensors
- WebGL2-specific browser features

These were browser/permission dependent in the original; the Rust port focuses on the core interactive visual.

## Project layout
- `src/main.rs` — entry point and window configuration
- `src/app.rs` — application state, input handling, blink logic, and per-frame update/draw
- `src/sim.rs` — pure simulation logic (eyes, layout, expressions, ripple) and unit tests
- `src/shader.rs` — fullscreen GLSL moire shader and macroquad material setup
- `src/ui.rs` — immediate-mode widgets (buttons, sliders, toast, centered text)

## Build & run
Prerequisites: Rust toolchain installed (https://rustup.rs). On Windows you also need a
linker: either Visual Studio Build Tools with the "Desktop development with C++" workload
(default MSVC target), or a MinGW-w64 GCC toolchain for the `x86_64-pc-windows-gnu` target.

```bash
cargo run --release
```

The first build downloads dependencies; the shader is compiled at startup.

On Windows, release builds embed the app icon from `assets/HimMoire.ico`.
The executable is written to `target/release/him_moire_face.exe`.

## Tests
The simulation logic is covered by unit tests (no window required):

```bash
cargo test
```

## Tools and technologies

- **Rust 2021** and **Cargo** — application, builds, dependencies, and tests
- **Macroquad 0.4** — desktop window, input, drawing, and shader integration
- **GLSL 1.00** — fullscreen fragment shader
- **rustup** — Rust toolchain installation
- **Visual Studio Build Tools (C++ workload)** — native linker and libraries for Windows MSVC builds
- **Windows SDK resource compiler (`rc.exe`)** — embeds the Windows app icon during the build
- **Python 3 and Pillow** — optional regeneration of the app icon with `python tools/make_icon.py`
- **Git and GitHub** — version control and repository hosting
