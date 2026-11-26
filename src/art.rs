mod asset_keys;
mod asset_manifest;
mod assets;
mod draw;
mod draw_markers;
mod props;
mod ui_art_catalog;

pub(crate) fn validate_embedded_catalog() -> Result<(), String> {
    ui_art_catalog::load_ui_art_catalog().map(|_| ())
}

pub(crate) use asset_manifest::validate_texture_files;

pub(crate) use self::assets::ArtAssets;
pub(crate) use self::draw::{draw_character_frame, draw_texture_centered, draw_texture_cover};
pub(crate) use self::draw_markers::{
    draw_gather_node_marker, draw_priority_marker, draw_station_marker,
};
pub(crate) use self::props::draw_blocker_prop;

/// The toast icon shown when a caller names none, from `ui_art.json`.
pub(crate) fn default_toast_icon() -> &'static str {
    &self::ui_art_catalog::ui_art_catalog().default_toast_icon
}
