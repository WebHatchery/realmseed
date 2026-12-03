//! Realmseed entry point wired to macroquad-toolkit.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::SettingsFeatures;
use realmseed::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("REALMSEED", "Realmseed", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    menu::install(
        "realmseed",
        SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
    );
    if capture::capture_requested("REALMSEED") {
        set_fullscreen(false);
    }
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: "Save",
        },
        PauseAction {
            id: "load",
            label: "Load",
        },
    ]);
    let mut game = Game::new().await;

    // Screenshot harness: when REALMSEED_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("REALMSEED") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game, get_frame_time().min(0.1));
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(game.in_game());
    if menu::begin_frame() {
        game.frame(dt);
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
