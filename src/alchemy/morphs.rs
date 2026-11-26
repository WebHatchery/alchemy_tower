//! Evaluates alternate brew outputs and prepares branch hints.

use crate::content::{ui_copy, ui_format};
use crate::data::{GameData, ItemCategory, ItemDefinition, MorphDefinition, RecipeDefinition};

use super::matching::sequence_matches;
use super::quality::room_bonus_applies;

/// Check the dial and the runtime rule for awarding a station's room bonus.
pub(crate) fn validate_bench_requirements(data: &GameData) -> Result<(), String> {
    let tuning = &data.config.balance.alchemy;
    let heat_range = tuning.min_heat..=tuning.max_heat;
    let catalysts = data
        .items
        .iter()
        .filter(|item| item.category == ItemCategory::Catalyst);
    for recipe in &data.recipes {
        if !heat_range.contains(&recipe.required_heat) {
            return Err(format!("recipe {} requires heat off the dial", recipe.id));
        }
        for morph in &recipe.morph_targets {
            if !heat_range.contains(&morph.required_heat) {
                return Err(format!(
                    "recipe {} morph {} requires heat off the dial",
                    recipe.id, morph.output_item_id
                ));
            }
        }
        if !recipe
            .morph_targets
            .iter()
            .any(|morph| morph.room_bonus_required)
        {
            continue;
        }
        let station = data
            .stations
            .iter()
            .find(|station| station.id == recipe.station_id)
            .ok_or_else(|| format!("recipe {} has no station {}", recipe.id, recipe.station_id))?;
        let reagents = recipe
            .ingredients
            .iter()
            .filter_map(|ingredient| data.item(&ingredient.item_id))
            .collect::<Vec<_>>();
        if !room_bonus_applies(station, &reagents, None)
            && !catalysts
                .clone()
                .any(|catalyst| room_bonus_applies(station, &reagents, Some(catalyst)))
        {
            return Err(format!(
                "recipe {} cannot earn the room bonus at {}",
                recipe.id, station.id
            ));
        }
    }
    Ok(())
}

fn catalyst_matches(morph: &MorphDefinition, catalyst: Option<&ItemDefinition>) -> bool {
    morph.catalyst_tag.is_empty()
        || catalyst
            .map(|item| {
                item.catalyst_tags
                    .iter()
                    .any(|tag| tag == &morph.catalyst_tag)
            })
            .unwrap_or(false)
}

/// How far the current setup is from this branch. Used only to decide which
/// branch is worth talking about, never to decide whether one fires.
#[allow(clippy::too_many_arguments)]
fn unmet_requirement_count(
    morph: &MorphDefinition,
    quality_score: u32,
    catalyst: Option<&ItemDefinition>,
    heat: i32,
    stirs: u32,
    timing: &str,
    ingredients: &[ItemDefinition],
    room_bonus_applied: bool,
) -> usize {
    let checks = [
        quality_score < morph.minimum_quality,
        !catalyst_matches(morph, catalyst),
        heat != morph.required_heat,
        stirs != morph.required_stirs,
        !morph.required_timing.is_empty() && morph.required_timing != timing,
        !morph.required_sequence.is_empty()
            && !sequence_matches(ingredients, &morph.required_sequence),
        morph.room_bonus_required && !room_bonus_applied,
    ];
    checks.into_iter().filter(|unmet| *unmet).count()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn morph_output(
    recipe: &RecipeDefinition,
    quality_score: u32,
    catalyst: Option<&ItemDefinition>,
    heat: i32,
    stirs: u32,
    timing: &str,
    ingredients: &[ItemDefinition],
    room_bonus_applied: bool,
) -> Option<String> {
    for morph in &recipe.morph_targets {
        let catalyst_ok = catalyst_matches(morph, catalyst);
        let timing_ok = morph.required_timing.is_empty() || morph.required_timing == timing;
        let sequence_ok = sequence_matches(ingredients, &morph.required_sequence);
        if quality_score >= morph.minimum_quality
            && catalyst_ok
            && heat == morph.required_heat
            && stirs == morph.required_stirs
            && timing_ok
            && sequence_ok
            && (!morph.room_bonus_required || room_bonus_applied)
        {
            return Some(morph.output_item_id.clone());
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
pub(super) fn morph_trigger_hint(
    recipe: &RecipeDefinition,
    quality_score: u32,
    catalyst: Option<&ItemDefinition>,
    heat: i32,
    stirs: u32,
    timing: &str,
    ingredients: &[ItemDefinition],
    room_bonus_applied: bool,
) -> Option<String> {
    // A recipe can fork into several branches on different catalysts. Hinting
    // at whichever happens to be listed first would hide every other branch at
    // the bench, so point at the one the current setup is closest to reaching.
    let morph = recipe.morph_targets.iter().min_by_key(|morph| {
        unmet_requirement_count(
            morph,
            quality_score,
            catalyst,
            heat,
            stirs,
            timing,
            ingredients,
            room_bonus_applied,
        )
    })?;

    if quality_score < morph.minimum_quality {
        return Some(ui_copy("morph_hint_quality").to_owned());
    }
    if !catalyst_matches(morph, catalyst) {
        return Some(ui_format(
            "morph_hint_catalyst",
            &[("tag", &morph.catalyst_tag)],
        ));
    }
    if heat != morph.required_heat {
        return Some(ui_format(
            "morph_hint_heat",
            &[("value", &morph.required_heat.to_string())],
        ));
    }
    if stirs != morph.required_stirs {
        return Some(ui_format(
            "morph_hint_stirs",
            &[("value", &morph.required_stirs.to_string())],
        ));
    }
    if !morph.required_timing.is_empty() && morph.required_timing != timing {
        return Some(ui_format(
            "morph_hint_timing",
            &[("value", &morph.required_timing)],
        ));
    }
    if !morph.required_sequence.is_empty()
        && !sequence_matches(ingredients, &morph.required_sequence)
    {
        return Some(ui_copy("morph_hint_sequence").to_owned());
    }
    if morph.room_bonus_required && !room_bonus_applied {
        return Some(ui_copy("morph_hint_room").to_owned());
    }

    Some(ui_copy("morph_hint_generic").to_owned())
}
