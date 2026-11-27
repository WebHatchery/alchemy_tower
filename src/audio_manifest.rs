//! Shares the audio asset catalog between playback and headless validation.

use std::path::Path;

use crate::data::GameData;

pub(super) type VariationSet = (&'static str, usize);

pub(super) const FOOTSTEP_STONE: VariationSet = ("footstep_stone", 6);
pub(super) const FOOTSTEP_DIRT_PATH: VariationSet = ("footstep_dirt_path", 6);
pub(super) const FOOTSTEP_GREENHOUSE: VariationSet = ("footstep_greenhouse", 5);
pub(super) const FOOTSTEP_SAND: VariationSet = ("footstep_sand", 5);
pub(super) const FOOTSTEP_SHORE: VariationSet = ("footstep_shore", 5);
pub(super) const FOOTSTEP_GRAVEL: VariationSet = ("footstep_gravel", 5);
pub(super) const FOOTSTEP_LEAF: VariationSet = ("footstep_leaf", 5);
pub(super) const GATHER_HERB_PICKUP: VariationSet = ("gather_herb_pickup", 5);
pub(super) const ALCHEMY_STATION_OPEN: VariationSet = ("alchemy_station_open", 2);
pub(super) const ALCHEMY_STIR: VariationSet = ("alchemy_stir", 4);
pub(super) const BREW_SUCCESS: VariationSet = ("brew_success", 3);
pub(super) const BREW_COLLAPSE: VariationSet = ("brew_collapse", 3);
pub(super) const JOURNAL_NOTE: VariationSet = ("journal_note", 4);
pub(super) const WORK_LANDED: VariationSet = ("work_landed", 3);
pub(super) const ROUTE_RESTORED: VariationSet = ("route_restored", 2);
pub(super) const COLLAPSE_HOME: VariationSet = ("collapse_home", 2);

const VARIATION_SETS: &[VariationSet] = &[
    FOOTSTEP_STONE,
    FOOTSTEP_DIRT_PATH,
    FOOTSTEP_GREENHOUSE,
    FOOTSTEP_SAND,
    FOOTSTEP_SHORE,
    FOOTSTEP_GRAVEL,
    FOOTSTEP_LEAF,
    GATHER_HERB_PICKUP,
    ALCHEMY_STATION_OPEN,
    ALCHEMY_STIR,
    BREW_SUCCESS,
    BREW_COLLAPSE,
    JOURNAL_NOTE,
    WORK_LANDED,
    ROUTE_RESTORED,
    COLLAPSE_HOME,
];

pub(super) fn variation_path(base_name: &str, index: usize) -> String {
    format!("assets/generated/audio/{base_name}_{index}.wav")
}

pub(crate) fn validate_audio_files(root: &Path) -> Result<(), String> {
    for &(name, count) in VARIATION_SETS {
        for index in 1..=count {
            let path = root.join(variation_path(name, index));
            if !path.is_file() {
                return Err(format!("missing audio variation {}", path.display()));
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_footstep_sets(data: &GameData) -> Result<(), String> {
    let mut unused = VARIATION_SETS
        .iter()
        .filter_map(|(name, _)| name.strip_prefix("footstep_"))
        .collect::<std::collections::BTreeSet<_>>();
    let known = unused.clone();
    for area in &data.areas {
        if !known.contains(area.footstep_sound_set.as_str()) {
            return Err(format!(
                "area {} uses unknown footstep set {}",
                area.id, area.footstep_sound_set
            ));
        }
        unused.remove(area.footstep_sound_set.as_str());
    }
    if !unused.is_empty() {
        return Err(format!("unused footstep sets: {unused:?}"));
    }
    Ok(())
}
