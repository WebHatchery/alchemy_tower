//! Matches loaded reagents to recipes and checks authored reagent orders.

use std::collections::BTreeMap;

use crate::data::{ElementProfile, GameData, ItemDefinition, RecipeDefinition, StationDefinition};

pub(crate) fn match_recipe<'a>(
    data: &'a GameData,
    station: &StationDefinition,
    selected_items: &[String],
) -> Option<&'a RecipeDefinition> {
    let selected_counts = item_counts(selected_items);

    data.recipes.iter().find(|recipe| {
        recipe.station_id == station.id
            && recipe.ingredients.len() == selected_counts.len()
            && recipe.ingredients.iter().all(|ingredient| {
                selected_counts.get(&ingredient.item_id) == Some(&ingredient.amount)
            })
    })
}

fn item_counts(selected_items: &[String]) -> BTreeMap<String, u32> {
    let mut counts = BTreeMap::new();
    for item_id in selected_items {
        *counts.entry(item_id.clone()).or_insert(0) += 1;
    }
    counts
}

pub(super) fn total_elements(
    ingredients: &[&ItemDefinition],
    catalyst: Option<&ItemDefinition>,
) -> ElementProfile {
    let mut total = ElementProfile::default();
    for item in ingredients {
        total.add_assign(&item.elements);
    }
    if let Some(catalyst) = catalyst {
        total.add_assign(&catalyst.elements);
    }
    total
}

/// Whether the loaded slots satisfy a required reagent order. Reads the
/// ingredients the brew is actually made from rather than looking them up by id,
/// so a trait a wild variant added can satisfy a sequence token the plain herb
/// could not.
pub(super) fn sequence_matches(
    ingredients: &[ItemDefinition],
    required_sequence: &[String],
) -> bool {
    if required_sequence.is_empty() {
        return true;
    }
    if ingredients.len() < required_sequence.len() {
        return false;
    }

    ingredients
        .iter()
        .zip(required_sequence.iter())
        .all(|(item, token)| sequence_token_matches(item, token))
}

fn sequence_token_matches(item: &ItemDefinition, token: &str) -> bool {
    item.id == token
        || item.category.as_str() == token
        || item.traits.iter().any(|item_trait| item_trait == token)
}

/// Check that each authored recipe order can be assembled with its base
/// reagents. Variant-only traits may help a brew but cannot be mandatory for
/// an undocumented variant of the standard formula.
pub(crate) fn validate_recipe_sequences(data: &GameData) -> Result<(), String> {
    for recipe in &data.recipes {
        let sequence = &recipe.required_sequence;
        if sequence.is_empty() {
            continue;
        }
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
            reagents.extend(std::iter::repeat_n(item, amount));
        }
        if sequence.len() > reagents.len() || !assign_sequence(&mut reagents, sequence) {
            return Err(format!(
                "recipe {} cannot satisfy reagent order {:?} with its base ingredients",
                recipe.id, sequence
            ));
        }
    }
    Ok(())
}

fn assign_sequence(reagents: &mut [&ItemDefinition], sequence: &[String]) -> bool {
    let Some((token, remaining_tokens)) = sequence.split_first() else {
        return true;
    };
    // A broad trait match can use up the only reagent for a later specific
    // token. Try the other slots if the remaining order cannot be assigned.
    for index in 0..reagents.len() {
        if !sequence_token_matches(reagents[index], token) {
            continue;
        }
        reagents.swap(0, index);
        let matched = assign_sequence(&mut reagents[1..], remaining_tokens);
        reagents.swap(0, index);
        if matched {
            return true;
        }
    }
    false
}
