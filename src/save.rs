//! Save/load helpers.

mod save_data;

pub(crate) use save_data::{exists, load, save, SAVE_ERROR_USER_DATA_DIR_MISSING};

/// Restore and re-encode save JSON against the embedded game without opening a
/// window or changing a save slot. Returns the current snapshot with defaults
/// and restored progression applied.
pub fn restore_save_json(json: &str) -> Result<String, String> {
    let data = crate::data::load_embedded()?;
    let save = save_data::decode_save(json)?;
    let restored = crate::state::restore_save_data(&data, save)?;
    save_data::encode_save(&restored)
}

/// A bench setup for applying a brew to a saved game without opening a window.
pub struct SavedBrewSetup<'a> {
    pub station: &'a str,
    pub reagents: &'a [&'a str],
    pub catalyst: Option<&'a str>,
    pub heat: i32,
    pub stirs: u16,
    pub timing: &'a str,
}

/// Apply the normal brew transaction to a save snapshot and return its new JSON.
/// This does not modify a save slot or check player proximity to the bench.
pub fn brew_saved_json(json: &str, setup: SavedBrewSetup<'_>) -> Result<String, String> {
    let data = crate::data::load_embedded()?;
    let save = save_data::decode_save(json)?;
    let mut state = crate::state::gameplay_from_save(&data, save)?;
    let result = state.brew_saved(&data, setup)?;
    save_data::encode_save(&result)
}

/// Deliver a ready board request from a saved game, returning a new snapshot.
/// The save slot is untouched and player proximity to the board is not checked.
pub fn deliver_saved_board_quest(json: &str, quest_id: &str) -> Result<String, String> {
    let data = crate::data::load_embedded()?;
    let save = save_data::decode_save(json)?;
    let mut state = crate::state::gameplay_from_save(&data, save)?;
    let result = state.deliver_saved_board_quest(&data, quest_id)?;
    save_data::encode_save(&result)
}

/// Effective quality and traits of one stocked reagent in slot order.
pub struct SavedReagentPreview {
    pub quality: u32,
    pub traits: Vec<String>,
}

/// Inspect which reagent grades and traits the bench would pour from save JSON.
/// Repeated IDs draw from distinct units. The save slot is left untouched.
pub fn preview_saved_reagents(
    json: &str,
    reagents: &[&str],
) -> Result<Vec<SavedReagentPreview>, String> {
    if reagents.len() > crate::alchemy::SLOT_COUNT {
        return Err("too many reagents for the brewing slots".to_owned());
    }
    let data = crate::data::load_embedded()?;
    let save = save_data::decode_save(json)?;
    let state = crate::state::gameplay_from_save(&data, save)?;
    let mut requested = std::collections::HashMap::new();
    for &id in reagents {
        if data.item(id).is_none() {
            return Err(format!("unknown reagent {id}"));
        }
        let count = requested.entry(id).or_insert(0);
        *count += 1;
        if state.stock_count(id) < *count {
            return Err(format!("not enough {id} in saved stock"));
        }
    }
    let selected = reagents
        .iter()
        .map(|id| (*id).to_owned())
        .collect::<Vec<_>>();
    Ok(state
        .brew_ingredients(&data, &selected)
        .into_iter()
        .map(|item| SavedReagentPreview {
            quality: item.quality,
            traits: item.traits,
        })
        .collect())
}
