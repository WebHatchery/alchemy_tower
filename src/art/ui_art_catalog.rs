//! Loads UI asset keys and validates the toast fallback binding.

use std::sync::OnceLock;

use serde::Deserialize;

/// `deny_unknown_fields` because this file had two keys nothing read —
/// `toast_icons` and `default_toast_icon` — and serde dropped them in silence,
/// which is how six generated icons sat unused for the whole project. A key
/// that names an asset should fail to load rather than look configured.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UiArtCatalog {
    #[serde(default)]
    pub(super) title_screens: Vec<UiIconAssetDefinition>,
    pub(super) journal_tabs: Vec<JournalTabIconBinding>,
    pub(super) effects: Vec<UiIconAssetDefinition>,
    pub(super) toast_icons: Vec<UiIconAssetDefinition>,
    /// Shown for a toast whose icon key names nothing, and for the plain
    /// `push_event_toast` calls that pass no key at all.
    pub(super) default_toast_icon: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct JournalTabIconBinding {
    pub(super) label: String,
    pub(super) icon_key: String,
    pub(super) path: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UiIconAssetDefinition {
    pub(super) key: String,
    pub(super) path: String,
}

pub(super) fn ui_art_catalog() -> &'static UiArtCatalog {
    static CATALOG: OnceLock<UiArtCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        load_ui_art_catalog()
            .unwrap_or_else(|error| panic!("embedded ui_art.json should be valid: {error}"))
    })
}

pub(super) fn load_ui_art_catalog() -> Result<UiArtCatalog, String> {
    let catalog: UiArtCatalog = macroquad_toolkit::data_loader::load_embedded_json_labeled(
        "ui_art.json",
        macroquad_toolkit::include_json_str!("../../assets/data/ui_art.json"),
    )?;
    if !catalog
        .toast_icons
        .iter()
        .any(|icon| icon.key == catalog.default_toast_icon)
    {
        return Err(format!(
            "unknown default toast icon {}",
            catalog.default_toast_icon
        ));
    }
    Ok(catalog)
}
