//! Realmseed entry point wired to macroquad-toolkit.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use realmseed::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("REALMSEED", "Realmseed", 1600, 900)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // Screenshot harness: when REALMSEED_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("REALMSEED") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                game.frame(dt);
            })
            .await;
        }
        return;
    }

    loop {
        let dt = get_frame_time().min(0.1);
        game.frame(dt);
        next_frame().await;
    }
}
