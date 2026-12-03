//! Public game crate used by the native/WebGL runner and integration checks.

pub mod brewing_preview;
pub mod game;
pub mod menu_layout;
pub mod settings;

mod alchemy;
pub use alchemy::quality_band_rank;
mod alchemy_layout;
mod art;
mod audio;
mod content;
mod data;
mod input;
mod inventory_layout;
mod journal_layout;
mod quest_traits;
pub use quest_traits::matches_trait_requirements;
mod save;
pub use save::{
    brew_saved_json, deliver_saved_board_quest, preview_saved_reagents, restore_save_json,
    SavedBrewSetup, SavedReagentPreview,
};
mod state;
mod ui;
mod ui_scale;
mod view_models;

use macroquad::prelude::Conf;
use macroquad_toolkit::capture;

/// Window configuration shared by the native and browser runners.
pub fn window_conf() -> Conf {
    capture::capture_window_conf(
        "ALCHEMY_TOWER",
        content::ui_copy("window_title"),
        1920,
        1080,
    )
}

/// Validate the embedded game, narrative, interface, and input data without
/// creating a game window. Intended for headless content checks.
pub fn validate_embedded_content() -> Result<(), String> {
    validate_loaded_content(&data::load_embedded()?)
}

/// Validate a replacement for the embedded configuration or one recipe file
/// against the rest of the authored bundle. Labels omit the JSON extension.
pub fn validate_content_replacement(label: &str, json: &str) -> Result<(), String> {
    validate_loaded_content(&data::load_content_replacement(label, json)?)
}

fn validate_loaded_content(authored: &data::GameData) -> Result<(), String> {
    art::validate_embedded_catalog()?;
    audio::validate_footstep_sets(authored)?;
    data::validate_authored_references(authored)?;
    state::validate_world_placement(authored)?;
    alchemy::validate_recipe_sequences(authored)?;
    alchemy::validate_bench_requirements(authored)?;
    alchemy::validate_salvage_outputs(authored)?;
    content::validate_embedded(authored)?;
    state::validate_world_sources(authored)
}

/// Check the runtime texture manifest against files under the game root.
pub fn validate_texture_files(root: &std::path::Path) -> Result<(), String> {
    art::validate_embedded_catalog()?;
    art::validate_texture_files(&data::load_embedded()?, root)
}

/// Check that every sound variation in the playback catalog exists on disk.
pub fn validate_audio_files(root: &std::path::Path) -> Result<(), String> {
    audio::validate_audio_files(root)
}
