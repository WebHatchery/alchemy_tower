use alchemy_tower::{game::Game, window_conf};
use macroquad::prelude::next_frame;
use macroquad_toolkit::{capture, menu};

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // Screenshot harness: when ALCHEMY_TOWER_CAPTURE_PATH is set, seed a
    // scene, simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("ALCHEMY_TOWER") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| {
                if menu::begin_frame() {
                    game.update();
                    game.draw();
                    menu::end_frame();
                }
            })
            .await;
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
        if menu::begin_frame() {
            game.update();
            game.draw();
            menu::end_frame();
        }
        while let Some(event) = menu::take_event() {
            game.handle_menu(event);
        }
        analytics.update(game.analytics_playing() && !menu::is_open());
        next_frame().await;
    }
}
