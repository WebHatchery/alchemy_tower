//! Combines process, quality, and instability checks into a matched recipe outcome.

use crate::data::{GameData, ItemDefinition, RecipeDefinition, StationDefinition};

use super::super::matching::{sequence_matches, total_elements};
use super::super::morphs::{morph_output, morph_trigger_hint};
use super::super::quality::{calculate_quality, mastery_stage, quality_band, room_bonus_applies};
use super::super::traits::inherited_traits;
use super::super::volatility::{brew_instability, is_destabilized};
use super::brewing_failures::brew_failure_reasons;
use super::{stable_brew, BrewResolution};

#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_known_recipe_brew<'a>(
    data: &'a GameData,
    station: &StationDefinition,
    ingredients: &[ItemDefinition],
    catalyst_item: Option<&str>,
    heat: i32,
    stirs: u32,
    timing: &str,
    mastery_brews: u32,
    recipe: &'a RecipeDefinition,
) -> BrewResolution<'a> {
    let ingredient_items = ingredients.iter().collect::<Vec<_>>();
    let catalyst = catalyst_item.and_then(|item_id| data.item(item_id));
    let timing_match = recipe.required_timing.is_empty() || recipe.required_timing == timing;
    let sequence_match = sequence_matches(ingredients, &recipe.required_sequence);
    let catalyst_match = recipe.catalyst_tag.is_empty()
        || catalyst
            .map(|item| {
                item.catalyst_tags
                    .iter()
                    .any(|tag| tag == &recipe.catalyst_tag)
            })
            .unwrap_or(false);
    let elements = total_elements(&ingredient_items, catalyst);
    let minimum_elements_met = elements.meets(&recipe.minimum_elements);
    let room_bonus_applied = room_bonus_applies(station, &ingredient_items, catalyst);
    let quality_score = calculate_quality(
        recipe,
        station,
        &ingredient_items,
        catalyst,
        heat,
        stirs,
        timing_match,
        sequence_match,
        catalyst_match,
        room_bonus_applied,
        minimum_elements_met,
        mastery_brews,
        &data.config.balance.alchemy,
    );
    let minimum_quality_met = quality_score >= recipe.minimum_quality;
    // Heat and stirs at or *above* the requirement satisfy the process — going
    // over is a deliberate overcharge (more quality, more instability) rather
    // than a mistake. Only underfiring/understirring breaks the process here.
    let process_match = heat >= recipe.required_heat
        && stirs >= recipe.required_stirs
        && timing_match
        && sequence_match
        && catalyst_match;
    let instability = brew_instability(
        recipe,
        &ingredient_items,
        catalyst,
        catalyst_match,
        heat,
        stirs,
        mastery_brews,
        super::super::quality::mastery_threshold(&data.config.balance.alchemy),
        &data.config.balance.alchemy.volatility,
    );
    let destabilized = is_destabilized(
        instability,
        data.config.balance.alchemy.volatility.instability_limit,
    );
    let stable = stable_brew(
        process_match,
        minimum_quality_met,
        minimum_elements_met,
        destabilized,
    );
    let inherited_traits = inherited_traits(recipe, &ingredient_items, catalyst);
    let morph_output_item_id = if stable {
        morph_output(
            recipe,
            quality_score,
            catalyst,
            heat,
            stirs,
            timing,
            ingredients,
            room_bonus_applied,
        )
    } else {
        None
    };
    let failure_reasons = brew_failure_reasons(
        recipe,
        heat,
        stirs,
        timing_match,
        sequence_match,
        catalyst_match,
        minimum_quality_met,
        minimum_elements_met,
        destabilized,
    );
    let morph_hint = if stable && morph_output_item_id.is_none() {
        morph_trigger_hint(
            recipe,
            quality_score,
            catalyst,
            heat,
            stirs,
            timing,
            ingredients,
            room_bonus_applied,
        )
    } else {
        None
    };
    let output_item_id = morph_output_item_id.clone().unwrap_or_else(|| {
        if stable {
            recipe.output_item_id.clone()
        } else {
            recipe.unstable_output_item_id.clone()
        }
    });
    let mastery_brews_after = mastery_brews + u32::from(stable);
    let output_amount = recipe.output_amount
        + mastery_output_bonus(mastery_brews_after, &data.config.balance.alchemy);

    BrewResolution {
        recipe: Some(recipe),
        output_item_id,
        output_amount,
        process_match,
        quality_score,
        quality_band: quality_band(quality_score, &data.config.balance.alchemy),
        inherited_traits,
        mastery_stage: mastery_stage(mastery_brews_after, &data.config.balance.alchemy),
        morph_output_item_id,
        minimum_quality_met,
        minimum_elements_met,
        instability,
        destabilized,
        failure_reasons,
        morph_hint,
    }
}

/// The extra bottle a mastered formula yields. It used to arrive at six, one
/// brew before mastery, which left the seventh with nothing to give. Mastery is
/// where it belongs: the run's payoff should land on the step that names it.
fn mastery_output_bonus(mastery_brews: u32, tuning: &crate::data::AlchemyTuning) -> u32 {
    if mastery_brews >= super::super::quality::mastery_threshold(tuning) {
        tuning.scoring.mastery_output_bonus
    } else {
        0
    }
}
