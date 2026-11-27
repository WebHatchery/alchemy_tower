//! Combines process, quality, and instability checks into a matched recipe outcome.

use crate::data::{GameData, ItemDefinition, MorphDefinition, RecipeDefinition, StationDefinition};

use super::super::matching::{sequence_matches, total_elements};
use super::super::morphs::{morph_process_matches, morph_trigger_hint};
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
    let room_bonus_applied = room_bonus_applies(station, &ingredient_items, catalyst);
    let score = |process: &RecipeDefinition| {
        score_process(
            data,
            station,
            &ingredient_items,
            ingredients,
            catalyst,
            heat,
            stirs,
            timing,
            mastery_brews,
            process,
            room_bonus_applied,
        )
    };
    let base = score(recipe);
    let morph = recipe.morph_targets.iter().find_map(|target| {
        if !morph_process_matches(
            target,
            catalyst,
            heat,
            stirs,
            timing,
            ingredients,
            room_bonus_applied,
        ) {
            return None;
        }

        if base.stable() && base.quality_score >= target.minimum_quality {
            return Some((target, base));
        }

        let branch = score(&morph_process(recipe, target));
        (branch.stable() && branch.quality_score >= target.minimum_quality)
            .then_some((target, branch))
    });
    let (morph_output_item_id, result) = match morph {
        Some((target, branch)) => (Some(target.output_item_id.clone()), branch),
        None => (None, base),
    };
    let ProcessScore {
        timing_match,
        sequence_match,
        catalyst_match,
        quality_score,
        process_match,
        minimum_quality_met,
        minimum_elements_met,
        instability,
        destabilized,
    } = result;
    let stable = result.stable();
    let inherited_traits = inherited_traits(recipe, &ingredient_items, catalyst);
    let failure_reasons = if stable {
        Vec::new()
    } else {
        brew_failure_reasons(
            recipe,
            heat,
            stirs,
            timing_match,
            sequence_match,
            catalyst_match,
            minimum_quality_met,
            minimum_elements_met,
            destabilized,
        )
    };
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

/// Explicit branch requirements replace their base counterparts. Empty branch
/// fields inherit the base requirement, and compatible overcharge still uses
/// the original heat and stir targets.
fn morph_process(recipe: &RecipeDefinition, target: &MorphDefinition) -> RecipeDefinition {
    let mut process = recipe.clone();
    process.required_heat = recipe.required_heat.min(target.required_heat);
    process.required_stirs = recipe.required_stirs.min(target.required_stirs);
    if !target.required_timing.is_empty() {
        process.required_timing.clone_from(&target.required_timing);
    }
    if !target.required_sequence.is_empty() {
        process
            .required_sequence
            .clone_from(&target.required_sequence);
    }
    if !target.catalyst_tag.is_empty() {
        process.catalyst_tag.clone_from(&target.catalyst_tag);
    }
    process
}

#[derive(Clone, Copy)]
struct ProcessScore {
    timing_match: bool,
    sequence_match: bool,
    catalyst_match: bool,
    quality_score: u32,
    process_match: bool,
    minimum_quality_met: bool,
    minimum_elements_met: bool,
    instability: u32,
    destabilized: bool,
}

impl ProcessScore {
    fn stable(self) -> bool {
        stable_brew(
            self.process_match,
            self.minimum_quality_met,
            self.minimum_elements_met,
            self.destabilized,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn score_process(
    data: &GameData,
    station: &StationDefinition,
    ingredients: &[&ItemDefinition],
    reagents: &[ItemDefinition],
    catalyst: Option<&ItemDefinition>,
    heat: i32,
    stirs: u32,
    timing: &str,
    mastery_brews: u32,
    process: &RecipeDefinition,
    room_bonus_applied: bool,
) -> ProcessScore {
    let timing_match = process.required_timing.is_empty() || process.required_timing == timing;
    let sequence_match = sequence_matches(reagents, &process.required_sequence);
    let catalyst_match = process.catalyst_tag.is_empty()
        || catalyst
            .map(|item| {
                item.catalyst_tags
                    .iter()
                    .any(|tag| tag == &process.catalyst_tag)
            })
            .unwrap_or(false);
    let elements = total_elements(ingredients, catalyst);
    let minimum_elements_met = elements.meets(&process.minimum_elements);
    let quality_score = calculate_quality(
        process,
        station,
        ingredients,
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
    let minimum_quality_met = quality_score >= process.minimum_quality;
    // Heat and stirs at or *above* the requirement satisfy the process — going
    // over is a deliberate overcharge (more quality, more instability) rather
    // than a mistake. Only underfiring/understirring breaks the process here.
    let process_match = heat >= process.required_heat
        && stirs >= process.required_stirs
        && timing_match
        && sequence_match
        && catalyst_match;
    let instability = brew_instability(
        process,
        ingredients,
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
    ProcessScore {
        timing_match,
        sequence_match,
        catalyst_match,
        quality_score,
        process_match,
        minimum_quality_met,
        minimum_elements_met,
        instability,
        destabilized,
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
