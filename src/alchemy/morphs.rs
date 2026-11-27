//! Evaluates alternate brew outputs and prepares branch hints.

use crate::content::{ui_copy, ui_format};
use crate::data::{GameData, ItemCategory, ItemDefinition, MorphDefinition, RecipeDefinition};

use super::brewing::resolve_brew;
use super::matching::sequence_matches;
use super::quality::mastery_threshold;

/// Verify each authored morph can be brewed with standard reagents at mastery.
pub(crate) fn validate_bench_requirements(data: &GameData) -> Result<(), String> {
    let tuning = &data.config.balance.alchemy;
    let heat_range = tuning.min_heat..=tuning.max_heat;
    let catalysts = std::iter::once(None).chain(
        data.items
            .iter()
            .filter(|item| item.category == ItemCategory::Catalyst)
            .map(Some),
    );
    for recipe in &data.recipes {
        if !heat_range.contains(&recipe.required_heat) {
            return Err(format!("recipe {} requires heat off the dial", recipe.id));
        }
        if recipe.morph_targets.is_empty() {
            continue;
        }
        let station = data
            .stations
            .iter()
            .find(|station| station.id == recipe.station_id)
            .ok_or_else(|| format!("recipe {} has no station {}", recipe.id, recipe.station_id))?;
        let mut reagents = Vec::with_capacity(super::SLOT_COUNT);
        for ingredient in &recipe.ingredients {
            let item = data.item(&ingredient.item_id).ok_or_else(|| {
                format!(
                    "recipe {} has unknown reagent {}",
                    recipe.id, ingredient.item_id
                )
            })?;
            let amount = ingredient.amount as usize;
            if amount > super::SLOT_COUNT - reagents.len() {
                return Err(format!(
                    "recipe {} exceeds the available alchemy slots",
                    recipe.id
                ));
            }
            reagents.extend(std::iter::repeat_n(item.clone(), amount));
        }
        for morph in &recipe.morph_targets {
            if !heat_range.contains(&morph.required_heat) {
                return Err(format!(
                    "recipe {} morph {} requires heat off the dial",
                    recipe.id, morph.output_item_id
                ));
            }
            let reachable = any_reagent_order(&mut reagents, 0, &mut |ordered| {
                let selected = ordered
                    .iter()
                    .map(|item| item.id.clone())
                    .collect::<Vec<_>>();
                catalysts
                    .clone()
                    .filter(|catalyst| catalyst_matches(morph, *catalyst))
                    .any(|catalyst| {
                        tuning
                            .timing_ids
                            .iter()
                            .map(String::as_str)
                            .filter(|timing| {
                                morph.required_timing.is_empty() || morph.required_timing == *timing
                            })
                            .any(|timing| {
                                let result = resolve_brew(
                                    data,
                                    station,
                                    &selected,
                                    ordered,
                                    catalyst.map(|item| item.id.as_str()),
                                    morph.required_heat,
                                    morph.required_stirs,
                                    timing,
                                    mastery_threshold(tuning),
                                );
                                result.recipe.is_some_and(|matched| matched.id == recipe.id)
                                    && result.morph_output_item_id.as_deref()
                                        == Some(morph.output_item_id.as_str())
                            })
                    })
            });
            if !reachable {
                return Err(format!(
                    "recipe {} cannot brew morph {}",
                    recipe.id, morph.output_item_id
                ));
            }
        }
    }
    Ok(())
}

fn any_reagent_order(
    reagents: &mut [ItemDefinition],
    slot: usize,
    matches: &mut impl FnMut(&[ItemDefinition]) -> bool,
) -> bool {
    if slot == reagents.len() {
        return matches(reagents);
    }
    for index in slot..reagents.len() {
        reagents.swap(slot, index);
        let matched = any_reagent_order(reagents, slot + 1, matches);
        reagents.swap(slot, index);
        if matched {
            return true;
        }
    }
    false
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

pub(super) fn morph_process_matches(
    morph: &MorphDefinition,
    catalyst: Option<&ItemDefinition>,
    heat: i32,
    stirs: u32,
    timing: &str,
    ingredients: &[ItemDefinition],
    room_bonus_applied: bool,
) -> bool {
    unmet_requirement_count(
        morph,
        morph.minimum_quality,
        catalyst,
        heat,
        stirs,
        timing,
        ingredients,
        room_bonus_applied,
    ) == 0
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
