//! Checks the texture files required by the runtime manifest and sprite atlas.

use std::fs;
use std::path::Path;

use super::{build_texture_manifest, GameData, FEMALE_PLAYER_ID, PLAYER_ID};

pub(crate) fn validate_texture_files(data: &GameData, root: &Path) -> Result<(), String> {
    for config in build_texture_manifest(data).texture_configs {
        if !root.join(&config.path).is_file() {
            return Err(format!(
                "missing required texture {} at {}",
                config.key, config.path
            ));
        }
    }
    for id in data
        .npcs
        .iter()
        .map(|npc| npc.id.as_str())
        .chain([PLAYER_ID, FEMALE_PLAYER_ID])
    {
        check_png(
            &root.join(format!("assets/art/characters/{id}.png")),
            (320, 256),
        )?;
    }
    let mut checked = std::collections::HashSet::new();
    for node in data.areas.iter().flat_map(|area| &area.gather_nodes) {
        let sprite = if node.render.sprite_id.is_empty() {
            &node.item_id
        } else {
            &node.render.sprite_id
        };
        if checked.insert(sprite) {
            check_png(
                &root.join(format!("assets/art/items/world/{sprite}.png")),
                (64, 64),
            )?;
        }
    }
    Ok(())
}

fn check_png(path: &Path, expected: (u32, u32)) -> Result<(), String> {
    let bytes =
        fs::read(path).map_err(|error| format!("unable to read {}: {error}", path.display()))?;
    if bytes.len() < 29 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return Err(format!("{} has no PNG IHDR header", path.display()));
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    if (width, height) != expected || bytes[25] != 6 {
        return Err(format!(
            "{} must be {}x{} RGBA",
            path.display(),
            expected.0,
            expected.1
        ));
    }
    Ok(())
}
