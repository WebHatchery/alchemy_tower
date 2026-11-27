//! Loads authored interface text, narrative, and input bindings.

mod input_bindings;
mod narrative_checks;
mod narrative_text;
mod ui_text;

pub(crate) use input_bindings::input_bindings;
pub(crate) use narrative_text::{narrative_text, NarrativeEpilogueBeat, NarrativeReaction};
pub(crate) use ui_text::{ui_copy, ui_copy_optional, ui_format, ui_text};

/// Ranks used when comparing bottled quality to an authored requirement.
pub(crate) const QUALITY_BAND_KEYS: [&str; 5] = [
    "quality_band_crude",
    "quality_band_serviceable",
    "quality_band_fine",
    "quality_band_excellent",
    "quality_band_masterwork",
];

/// Strictly parse the embedded presentation and input data without runtime fallbacks.
pub(crate) fn validate_embedded(data: &crate::data::GameData) -> Result<(), String> {
    let ui = ui_text::load_ui_text()?;
    if !ui.copy.contains_key("hud_vitality_label") {
        return Err("ui_text.json is missing hud_vitality_label".to_owned());
    }
    validate_quality_labels(data, &ui)?;
    validate_item_copy_keys(data, &ui)?;
    ui_text::validate_touch_prompts(&ui)?;
    crate::state::validate_tutorial_hint_copy(&ui.copy)?;
    let narrative = narrative_text::load_narrative_text()?;
    if narrative.epilogue_beats.is_empty() || narrative.reactions.is_empty() {
        return Err("Embedded narrative is missing epilogue beats or reactions".to_owned());
    }
    narrative_checks::validate_narrative(data, &narrative)?;
    input_bindings::load_input_bindings()?;
    Ok(())
}

/// Bottles and authored requirements must use the same labels as brewing.
fn validate_quality_labels(
    data: &crate::data::GameData,
    ui: &ui_text::UiText,
) -> Result<(), String> {
    let bands = &data.config.balance.alchemy.quality_bands;
    if bands.len() != QUALITY_BAND_KEYS.len() {
        return Err("configured quality bands do not match the bottle ranks".to_owned());
    }
    let mut labels = std::collections::HashSet::new();
    for (band, key) in bands.iter().zip(QUALITY_BAND_KEYS) {
        if band.label_key != key {
            return Err(format!("quality band {} must use the label {key}", band.id));
        }
        let label = ui.copy.get(key).map(String::as_str).unwrap_or_default();
        if label.trim().is_empty() || !labels.insert(label) {
            return Err(format!("quality band {key} has a blank or duplicate label"));
        }
    }
    let requirements = data
        .quests
        .iter()
        .map(|quest| (&quest.id, &quest.minimum_quality_band))
        .chain(data.areas.iter().flat_map(|area| {
            area.apply_targets
                .iter()
                .map(|target| (&target.id, &target.minimum_quality_band))
        }));
    for (id, band) in requirements {
        if !band.is_empty() && !labels.contains(band.as_str()) {
            return Err(format!("{id} requires an unknown bottle quality {band}"));
        }
    }
    Ok(())
}

/// Check item IDs embedded in dynamically composed journal keys.
fn validate_item_copy_keys(
    data: &crate::data::GameData,
    ui: &ui_text::UiText,
) -> Result<(), String> {
    for key in ui.copy.keys() {
        let item = key
            .strip_prefix("journal_herb_summary_")
            .or_else(|| key.strip_prefix("journal_potion_recap_"));
        if item.is_some_and(|id| data.item(id).is_none()) {
            return Err(format!("UI copy key {key} refers to an unknown item"));
        }
    }
    Ok(())
}
