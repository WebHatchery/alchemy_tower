//! Checks cross-file rules for the complete authored alchemy and gathering bundle.

use std::collections::{HashMap, HashSet};

use super::{GameData, ItemCategory};

pub(crate) fn validate_authored_references(data: &GameData) -> Result<(), String> {
    validate_recipe_signatures(data)?;
    validate_gathering_routes(data)?;
    validate_item_sources(data)?;
    validate_rune_patterns(data)
}

/// Check that requested items have a source and that every other item has
/// a source or an authored use as an input.
fn validate_item_sources(data: &GameData) -> Result<(), String> {
    let mut sources = HashSet::from(crate::alchemy::SALVAGE_OUTPUT_ITEM_IDS);
    let mut inputs = HashSet::new();
    for area in &data.areas {
        sources.extend(area.gather_nodes.iter().map(|node| node.item_id.as_str()));
    }
    for station in &data.stations {
        sources.extend(station.stock.iter().map(|stock| stock.item_id.as_str()));
        sources.insert(station.habitat_output_item_id.as_str());
        inputs.extend(station.planter_seed_ids.iter().map(String::as_str));
    }
    for recipe in &data.recipes {
        sources.extend([
            recipe.output_item_id.as_str(),
            recipe.unstable_output_item_id.as_str(),
        ]);
        sources.extend(
            recipe
                .morph_targets
                .iter()
                .map(|target| target.output_item_id.as_str()),
        );
        inputs.extend(
            recipe
                .ingredients
                .iter()
                .map(|ingredient| ingredient.item_id.as_str()),
        );
    }
    for recipe in &data.rune_recipes {
        sources.insert(recipe.output_item_id.as_str());
        inputs.extend([recipe.input_item_id.as_str(), recipe.rune_item_id.as_str()]);
    }
    for npc in &data.npcs {
        sources.extend([
            npc.friendship_reward_item_id.as_str(),
            npc.trusted_reward_item_id.as_str(),
        ]);
    }
    for quest in &data.quests {
        if !quest.required_item_id.is_empty() && !sources.contains(quest.required_item_id.as_str())
        {
            return Err(format!(
                "quest {} requests item {} with no source",
                quest.id, quest.required_item_id
            ));
        }
    }
    let available_catalyst_tags: HashSet<_> = data
        .items
        .iter()
        .filter(|item| sources.contains(item.id.as_str()))
        .flat_map(|item| item.catalyst_tags.iter().map(String::as_str))
        .collect();
    for recipe in &data.recipes {
        for morph in &recipe.morph_targets {
            let tag = morph.catalyst_tag.as_str();
            if !tag.is_empty() && !available_catalyst_tags.contains(tag) {
                return Err(format!(
                    "recipe {} has no source for morph catalyst {tag}",
                    recipe.id
                ));
            }
        }
    }
    for item in &data.items {
        if item.category == ItemCategory::Ingredient && !inputs.contains(item.id.as_str()) {
            return Err(format!("ingredient {} has no authored use", item.id));
        }
        if !sources.contains(item.id.as_str()) && !inputs.contains(item.id.as_str()) {
            return Err(format!("item {} has no source or use as an input", item.id));
        }
    }
    Ok(())
}

/// Preserve each rune's effect marker so trait-based requests and brewing can
/// distinguish the imbued bottle.
fn validate_rune_patterns(data: &GameData) -> Result<(), String> {
    for recipe in &data.rune_recipes {
        let rune = data.item(&recipe.rune_item_id).ok_or_else(|| {
            format!(
                "rune recipe {} references unknown rune {}",
                recipe.id, recipe.rune_item_id
            )
        })?;
        let output = data.item(&recipe.output_item_id).ok_or_else(|| {
            format!(
                "rune recipe {} references unknown output {}",
                recipe.id, recipe.output_item_id
            )
        })?;
        let pattern = rune
            .traits
            .iter()
            .find(|name| name.as_str() != "arcane")
            .ok_or_else(|| format!("rune {} has no pattern trait", rune.id))?;
        if !output.traits.contains(pattern) {
            return Err(format!(
                "rune recipe {} output {} lacks {pattern}",
                recipe.id, output.id
            ));
        }
    }
    Ok(())
}

fn validate_recipe_signatures(data: &GameData) -> Result<(), String> {
    let mut seen = HashMap::new();
    for recipe in &data.recipes {
        let mut ingredients: Vec<_> = recipe
            .ingredients
            .iter()
            .map(|ingredient| (ingredient.item_id.as_str(), ingredient.amount))
            .collect();
        ingredients.sort_unstable();
        let signature = (recipe.station_id.as_str(), ingredients);
        if let Some(existing) = seen.insert(signature, recipe.id.as_str()) {
            return Err(format!(
                "{existing} and {} share an ingredient set at station {}",
                recipe.id, recipe.station_id
            ));
        }
    }
    Ok(())
}

fn validate_gathering_routes(data: &GameData) -> Result<(), String> {
    let mut populated = HashSet::new();
    for area in &data.areas {
        for node in &area.gather_nodes {
            // The journal records the node's route as its source.
            let route = data.route(&node.route_id).ok_or_else(|| {
                format!("gather node {} in {} has no valid route", node.id, area.id)
            })?;
            if route.area_id != area.id {
                return Err(format!(
                    "gather node {} in {} uses route {} in {}",
                    node.id, area.id, route.id, route.area_id
                ));
            }
            if node.seasons.is_empty() && node.weathers.is_empty() && node.time_windows.is_empty() {
                return Err(format!(
                    "gather node {} has no availability condition",
                    node.id
                ));
            }
            populated.insert(route.id.as_str());
        }
    }
    if let Some(route) = data
        .gathering_routes
        .iter()
        .find(|route| !populated.contains(route.id.as_str()))
    {
        return Err(format!(
            "gathering route {} in {} has no nodes",
            route.id, route.area_id
        ));
    }
    Ok(())
}
