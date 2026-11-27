//! Loads registered sound variations from the pack or loose files.

use macroquad::audio::Sound;
use macroquad_toolkit::assets::AssetPack;
use macroquad_toolkit::audio::load_sound_from_pack_or_file;

use super::audio_manifest::{variation_path, VariationSet};

const GENERATED_ASSET_PACK: &str = "assets.zip";

pub(super) async fn load_generated_asset_pack() -> Result<AssetPack, String> {
    AssetPack::load(GENERATED_ASSET_PACK).await
}

pub(super) async fn load_variations(
    (base_name, count): VariationSet,
    asset_pack: Option<&AssetPack>,
) -> Result<Vec<Sound>, String> {
    let mut sounds = Vec::new();
    let mut failures = Vec::new();
    for index in 1..=count {
        match load_variation(base_name, index, asset_pack).await {
            Ok(sound) => sounds.push(sound),
            Err(error) => failures.push(error),
        }
    }
    if failures.is_empty() {
        Ok(sounds)
    } else {
        Err(format!(
            "failed to load {}/{} variation(s) for {}: {}",
            failures.len(),
            count,
            base_name,
            failures.join("; ")
        ))
    }
}

async fn load_variation(
    base_name: &str,
    index: usize,
    asset_pack: Option<&AssetPack>,
) -> Result<Sound, String> {
    let path = variation_path(base_name, index);
    load_sound_from_pack_or_file(asset_pack, &path).await
}
