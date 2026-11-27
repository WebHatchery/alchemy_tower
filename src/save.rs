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
