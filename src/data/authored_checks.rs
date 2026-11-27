//! Checks cross-file rules for the complete authored alchemy and gathering bundle.

use std::collections::{HashMap, HashSet};

use super::{GameData, ItemCategory};

pub(crate) fn validate_authored_references(data: &GameData) -> Result<(), String> {
    validate_recipe_signatures(data)?;
    validate_gathering_routes(data)?;
    validate_item_sources(data)?;
    validate_apply_targets(data)?;
    validate_rune_patterns(data)?;
    validate_quest_gates(data)?;
    validate_rapport_sources(data)?;
    validate_rapport_dialogue(data)?;
    super::authored_progression::validate_progression(data)
}

/// An apply target needs a potion with its effect. A graded target also
/// needs a recipe that can produce a graded batch of that potion.
fn validate_apply_targets(data: &GameData) -> Result<(), String> {
    for target in data.areas.iter().flat_map(|area| &area.apply_targets) {
        let can_treat = data.items.iter().any(|item| {
            item.category == ItemCategory::Potion
                && item
                    .effects
                    .iter()
                    .any(|effect| effect.kind.as_str() == target.required_effect_kind)
                && (target.minimum_quality_band.is_empty()
                    || data.recipes.iter().any(|recipe| {
                        recipe.output_item_id == item.id
                            || recipe
                                .morph_targets
                                .iter()
                                .any(|morph| morph.output_item_id == item.id)
                    }))
        });
        if !can_treat {
            return Err(format!(
                "apply target {} has no suitable potion for {}",
                target.id, target.required_effect_kind
            ));
        }
    }
    Ok(())
}

/// A repeatable board order records a cooldown rather than a completed quest.
fn validate_quest_gates(data: &GameData) -> Result<(), String> {
    for npc in &data.npcs {
        for quest_id in npc.quest_chain() {
            if !data
                .quest(quest_id)
                .is_some_and(|quest| quest.giver_npc_id == npc.id)
            {
                return Err(format!(
                    "NPC {} lists quest {quest_id} under the wrong giver",
                    npc.id
                ));
            }
        }
    }
    let quest_gates = data
        .quests
        .iter()
        .flat_map(|quest| {
            quest
                .prerequisite_quests
                .iter()
                .map(move |gate| (quest.id.as_str(), gate))
        })
        .chain(data.areas.iter().flat_map(|area| {
            area.warps
                .iter()
                .map(|warp| (warp.id.as_str(), &warp.required_completed_quest))
                .chain(
                    area.gather_nodes
                        .iter()
                        .map(|node| (node.id.as_str(), &node.required_completed_quest)),
                )
        }))
        .chain(
            data.stations
                .iter()
                .map(|station| (station.id.as_str(), &station.required_completed_quest)),
        )
        .chain(
            data.config
                .archive_required_completed_quests
                .iter()
                .map(|gate| ("archive ending", gate)),
        );
    for (owner, gate) in quest_gates.filter(|(_, gate)| !gate.is_empty()) {
        let prerequisite = data
            .quest(gate)
            .ok_or_else(|| format!("{owner} waits on unknown quest {gate}"))?;
        if prerequisite.repeatable && prerequisite.giver_npc_id == "quest_board" {
            return Err(format!(
                "{owner} waits for repeatable board order {gate} to complete"
            ));
        }
    }
    for quest in data
        .quests
        .iter()
        .filter(|quest| !quest.required_mastered_recipe.is_empty())
    {
        let mastered = &quest.required_mastered_recipe;
        let recipe = data
            .recipe(mastered)
            .ok_or_else(|| format!("quest {} waits on unknown recipe {mastered}", quest.id))?;
        if recipe.output_item_id != quest.required_item_id
            && !recipe
                .morph_targets
                .iter()
                .any(|morph| morph.output_item_id == quest.required_item_id)
        {
            return Err(format!(
                "quest {} requires mastery of {mastered}, which cannot produce {}",
                quest.id, quest.required_item_id
            ));
        }
    }
    Ok(())
}

/// Board orders must credit a townsperson. Check that rapport gates have
/// enough standing available from orders and arc beats without rapport gates.
fn validate_rapport_sources(data: &GameData) -> Result<(), String> {
    for order in data
        .quests
        .iter()
        .filter(|quest| quest.giver_npc_id == "quest_board")
    {
        if data.npc(&order.rapport_npc_id).is_none() {
            return Err(format!(
                "board order {} has no rapport beneficiary",
                order.id
            ));
        }
    }
    for quest in data
        .quests
        .iter()
        .filter(|quest| !quest.required_rapport_npc_id.is_empty())
    {
        let npc = &quest.required_rapport_npc_id;
        let mut standing = 0;
        let mut repeatable_source = false;
        for source in data
            .quests
            .iter()
            .filter(|source| source.required_rapport_npc_id.is_empty())
        {
            if source.giver_npc_id == *npc {
                // Accepting an arc beat earns one point and completing it earns two.
                standing += 3;
            } else if source.giver_npc_id == "quest_board" && source.rapport_npc_id == *npc {
                standing += 1;
                repeatable_source |= source.repeatable;
            }
        }
        if !repeatable_source && standing < quest.required_rapport {
            return Err(format!(
                "quest {} requires {} rapport with {npc}, with {standing} available from ungated requests",
                quest.id, quest.required_rapport
            ));
        }
    }
    Ok(())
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
        let recipe_tag = recipe.catalyst_tag.as_str();
        if !recipe_tag.is_empty() && !available_catalyst_tags.contains(recipe_tag) {
            return Err(format!(
                "recipe {} has no source for catalyst {recipe_tag}",
                recipe.id
            ));
        }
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
        if rune.category != ItemCategory::Rune {
            return Err(format!(
                "rune recipe {} uses {} as a rune",
                recipe.id, rune.id
            ));
        }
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
        let uses_potion = recipe.ingredients.iter().any(|ingredient| {
            data.item(&ingredient.item_id)
                .is_some_and(|item| item.category == ItemCategory::Potion)
        });
        if uses_potion
            && !data
                .stations
                .iter()
                .any(|station| station.id == recipe.station_id && station.accepts_potions)
        {
            return Err(format!(
                "recipe {} requires a potion at {} which does not accept potions",
                recipe.id, recipe.station_id
            ));
        }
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

/// Check that friendship arcs conclude and each quest recipient can acknowledge
/// an exceptional delivery. Item and NPC references are checked by the loader.
fn validate_rapport_dialogue(data: &GameData) -> Result<(), String> {
    for npc in &data.npcs {
        if !npc.friendship_line.trim().is_empty() && npc.trusted_line.trim().is_empty() {
            return Err(format!("{} has no closing friendship dialogue", npc.id));
        }
    }

    let mut recipients = data
        .quests
        .iter()
        .flat_map(|quest| {
            [&quest.giver_npc_id, &quest.rapport_npc_id]
                .into_iter()
                .filter(|id| !id.is_empty() && id.as_str() != "quest_board")
        })
        .peekable();
    if recipients.peek().is_none() {
        return Err("no NPCs receive quest deliveries".to_owned());
    }
    for id in recipients {
        if data
            .npc(id)
            .is_none_or(|npc| npc.exceptional_delivery_line.trim().is_empty())
        {
            return Err(format!("{id} has no exceptional delivery dialogue"));
        }
    }
    Ok(())
}
