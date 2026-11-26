//! Loads authored interface text, narrative, and input bindings.

mod input_bindings;
mod narrative_checks;
mod narrative_text;
mod ui_text;

pub(crate) use input_bindings::input_bindings;
#[cfg(test)]
pub(crate) use narrative_checks::authored_milestones;
pub(crate) use narrative_text::{narrative_text, NarrativeEpilogueBeat, NarrativeReaction};
pub(crate) use ui_text::{ui_copy, ui_copy_optional, ui_format, ui_text};

/// Strictly parse the embedded presentation and input data without runtime fallbacks.
pub(crate) fn validate_embedded(data: &crate::data::GameData) -> Result<(), String> {
    let ui = ui_text::load_ui_text()?;
    if !ui.copy.contains_key("hud_vitality_label") {
        return Err("ui_text.json is missing hud_vitality_label".to_owned());
    }
    let narrative = narrative_text::load_narrative_text()?;
    if narrative.epilogue_beats.is_empty() || narrative.reactions.is_empty() {
        return Err("Embedded narrative is missing epilogue beats or reactions".to_owned());
    }
    narrative_checks::validate_narrative(data, &narrative)?;
    input_bindings::load_input_bindings()?;
    Ok(())
}
