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
