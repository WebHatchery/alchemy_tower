//! Resolves off-recipe brews and validates their authored salvage outputs.

use std::collections::BTreeMap;

use crate::data::{GameData, ItemDefinition, SalvageTuning};

use super::quality::weighted_quality_average;

/// Quality of a mixture no recipe describes.
///
/// `familiarity` is how many times the player has made this exact thing before.
/// A first blind attempt is capped hard, because they are guessing; a mixture
/// they have worked out is capped higher and carries a bonus, because by then
/// they are not. Without this the discovery in
/// `state::gameplay_salvage_discovery` would be a journal line about nothing.
pub(super) fn salvage_quality(
    ingredients: &[&ItemDefinition],
    catalyst: Option<&ItemDefinition>,
    familiarity: u32,
    tuning: &SalvageTuning,
) -> u32 {
    let base = weighted_quality_average(ingredients) * ingredients.len().min(3) as u32 / 3;
    let catalyst_bonus = catalyst.map(|item| item.quality / 6).unwrap_or_default();
    let practice = familiarity.min(tuning.practice_cap);
    let cap = tuning.blind_cap + practice * tuning.cap_per_attempt;
    (base + catalyst_bonus + practice * tuning.bonus_per_attempt).min(cap)
}

pub(super) fn fallback_traits(
    ingredients: &[&ItemDefinition],
    catalyst: Option<&ItemDefinition>,
) -> Vec<String> {
    let mut traits = Vec::new();
    for item in ingredients {
        for item_trait in &item.traits {
            if !traits.contains(item_trait) {
                traits.push(item_trait.clone());
            }
            if traits.len() >= 2 {
                return traits;
            }
        }
    }
    if let Some(catalyst) = catalyst {
        for item_trait in &catalyst.traits {
            if !traits.contains(item_trait) {
                traits.push(item_trait.clone());
            }
            if traits.len() >= 2 {
                break;
            }
        }
    }
    traits
}

const RESTORATIVE_SALVAGE: &str = "soothing_tonic";
const LUMINOUS_SALVAGE: &str = "lantern_leak";
const VIGOROUS_SALVAGE: &str = "rush_draught";
const DEFAULT_SALVAGE: &str = "murky_concoction";

/// Off-recipe outputs that authored recipe lists do not enumerate.
pub(crate) const SALVAGE_OUTPUT_ITEM_IDS: [&str; 4] = [
    RESTORATIVE_SALVAGE,
    LUMINOUS_SALVAGE,
    VIGOROUS_SALVAGE,
    DEFAULT_SALVAGE,
];

pub(crate) fn validate_salvage_outputs(data: &GameData) -> Result<(), String> {
    for output in SALVAGE_OUTPUT_ITEM_IDS {
        if data.item(output).is_none() {
            return Err(format!("salvage output {output} is not an item"));
        }
        if !data
            .rune_recipes
            .iter()
            .any(|recipe| recipe.input_item_id == output)
            && !data
                .quests
                .iter()
                .any(|quest| quest.required_item_id == output)
        {
            return Err(format!(
                "salvage output {output} has no rune recipe or request"
            ));
        }
    }
    Ok(())
}

pub(super) fn infer_trait_output<'a>(data: &'a GameData, selected_items: &[String]) -> &'a str {
    let mut traits = BTreeMap::<String, u32>::new();
    for item_id in selected_items {
        if let Some(item) = data.item(item_id) {
            for item_trait in &item.traits {
                *traits.entry(item_trait.clone()).or_insert(0) += 1;
            }
        }
    }

    let dominant = traits
        .into_iter()
        .max_by(|left, right| left.1.cmp(&right.1).then(left.0.cmp(&right.0)))
        .map(|entry| entry.0);

    match dominant.as_deref() {
        Some("healing") => RESTORATIVE_SALVAGE,
        Some("luminous") => LUMINOUS_SALVAGE,
        Some("vigor") | Some("volatile") => VIGOROUS_SALVAGE,
        _ => DEFAULT_SALVAGE,
    }
}

/// Persistent identity of an off-book mixture, independent of slot order.
pub(crate) fn salvage_signature(station_id: &str, selected: &[String]) -> String {
    let mut reagents = selected.to_vec();
    reagents.sort_unstable();
    format!("{station_id}|{}", reagents.join("+"))
}
