//! Checks authored placement against the game's movement and interaction rules.

use crate::data::{AreaDefinition, GameData, StationKind};

use super::gameplay_apply_targets::validate_roost_treatment;
use super::gameplay_archive_progress::validate_archive_record;
use super::gameplay_brew_outcome::validate_recipe_discoveries;
use super::gameplay_disassembly::validate_disassembly;
use super::gameplay_duplication::{
    duplication_cost, duplication_item_allowed, validate_duplication_catalysts,
    validate_graded_duplication_prices,
};
use super::gameplay_formula_hint::validate_formula_hints;
use super::gameplay_npc_area_paths::validate_npc_area_paths;
use super::gameplay_npc_dialogue::validate_earned_reactions;
use super::gameplay_planter_mutation::validate_moon_fern_mutations;
use super::gameplay_planters::planter_accepts;
use super::gameplay_quest_availability::validate_quest_availability;
use super::gameplay_rapport::validate_trusted_arcs;
use super::gameplay_reagent_bottles::validate_compound_brew_quality;
use super::gameplay_rune_recipes::validate_graded_story_deliveries;
use super::gameplay_warps::validate_warp_progression;
use super::gameplay_world_types::PLAYER_RADIUS;
use super::GameplayState;

pub(crate) fn validate_world_placement(data: &GameData) -> Result<(), String> {
    for area in &data.areas {
        for node in &area.gather_nodes {
            check_interaction_reach(
                area,
                &node.id,
                node.position,
                node.radius + data.config.interaction_range,
            )?;
        }
    }
    for station in &data.stations {
        let area = data.area(&station.area_id).ok_or_else(|| {
            format!(
                "station {} belongs to an unknown area {}",
                station.id, station.area_id
            )
        })?;
        check_interaction_reach(
            area,
            &station.id,
            station.position,
            station.interaction_radius,
        )?;
    }
    for npc in &data.npcs {
        for window in ["morning", "day", "evening", "night"] {
            if !npc.schedule.iter().any(|entry| entry.time_window == window) {
                return Err(format!("{} has no schedule entry for {window}", npc.id));
            }
        }
        for entry in &npc.schedule {
            let area = data.area(&entry.area_id).ok_or_else(|| {
                format!(
                    "{} has a schedule entry in unknown area {}",
                    npc.id, entry.area_id
                )
            })?;
            let [x, y] = entry.position;
            if !(0.0..=area.size[0]).contains(&x) || !(0.0..=area.size[1]).contains(&y) {
                return Err(format!(
                    "{} has a schedule entry outside {}",
                    npc.id, area.id
                ));
            }
        }
    }
    Ok(())
}

/// Check authored content that depends on the runtime world rules.
pub(crate) fn validate_world_sources(data: &GameData) -> Result<(), String> {
    let beds = data
        .stations
        .iter()
        .filter(|station| station.kind == StationKind::Planter);
    for bed in beds.clone() {
        for seed in &bed.planter_seed_ids {
            if !data
                .item(seed)
                .is_some_and(|item| planter_accepts(bed, item, seed))
            {
                return Err(format!(
                    "planter {} does not accept its listed seed {seed}",
                    bed.id
                ));
            }
        }
    }
    for formula in &data.mutation_formulas {
        let seed = &formula.seed_item_id;
        if !data
            .item(seed)
            .is_some_and(|item| beds.clone().any(|bed| planter_accepts(bed, item, seed)))
        {
            return Err(format!(
                "mutation {} has no planter that accepts {seed}",
                formula.id
            ));
        }
    }
    validate_reachable_dialogue(data)?;
    validate_earned_reactions(data)?;
    validate_away_dialogue(data)?;
    validate_npc_area_paths(data)?;
    validate_resale_prices(data)?;
    validate_graded_duplication_prices(data)?;
    validate_duplication_catalysts(data)?;
    validate_disassembly(data)?;
    validate_graded_story_deliveries(data)?;
    validate_archive_record(data)?;
    validate_quest_availability(data)?;
    validate_trusted_arcs(data)?;
    validate_warp_progression(data)?;
    validate_compound_brew_quality(data)?;
    validate_recipe_discoveries(data)?;
    validate_gathering_light(data)?;
    validate_glow_reagent_sources(data)?;
    validate_formula_hints(data)?;
    validate_roost_treatment(data)?;
    validate_moon_fern_mutations(data)?;
    validate_gather_node_spawns(data)
}

/// Use the live resale calculation with one ungraded unit in stock.
fn validate_resale_prices(data: &GameData) -> Result<(), String> {
    let mut stock = GameplayState::new(data);
    let mut price_of = |item_id: &str| {
        stock.inventory.insert(item_id.to_owned(), 1);
        let price = stock.sell_price(data, item_id);
        stock.take_from_inventory(item_id, 1);
        price
    };
    for station in &data.stations {
        for entry in &station.stock {
            let resale = price_of(&entry.item_id);
            if resale >= entry.price {
                return Err(format!(
                    "{} sells {} for {} and buys it back for {resale}",
                    station.id, entry.item_id, entry.price
                ));
            }
        }
    }
    for item in data
        .items
        .iter()
        .filter(|item| duplication_item_allowed(item))
    {
        let resale = price_of(&item.id);
        let cost = duplication_cost(item);
        if resale >= cost {
            return Err(format!(
                "{} costs {cost} to duplicate and sells for {resale}",
                item.id
            ));
        }
    }
    Ok(())
}

/// Check configured gathering visibility with and without a glow effect.
fn validate_gathering_light(data: &GameData) -> Result<(), String> {
    let dark = &data.config.balance.gathering.dark_time_windows;
    let mut without_glow = GameplayState::new(data);
    let mut with_glow = GameplayState::new(data);
    if !dark.is_empty() {
        let effect = data
            .item("glow_potion")
            .and_then(|potion| {
                potion.effects.iter().find(|effect| {
                    effect.kind == crate::data::EffectKind::Glow && effect.duration_seconds > 0.0
                })
            })
            .ok_or_else(|| "dark gathering windows need a usable Glow Potion".to_owned())?;
        with_glow.apply_effect(effect);
    }
    for minutes in [480.0, 780.0, 1080.0, 1380.0] {
        without_glow.set_clock_minutes(minutes);
        with_glow.set_clock_minutes(minutes);
        let window = without_glow.current_time_window();
        let is_dark = dark.iter().any(|configured| configured == window);
        if without_glow.can_see_to_gather(data) == is_dark {
            return Err(format!(
                "gathering visibility disagrees with the configured {window} window"
            ));
        }
        if !with_glow.can_see_to_gather(data) {
            return Err(format!(
                "Glow Potion does not restore gathering visibility in {window}"
            ));
        }
    }
    Ok(())
}

/// The first glow recipe must avoid a reagent that needs its own light to gather.
fn validate_glow_reagent_sources(data: &GameData) -> Result<(), String> {
    let dark = &data.config.balance.gathering.dark_time_windows;
    let nodes = data.areas.iter().flat_map(|area| &area.gather_nodes);
    let always_dark = |node: &crate::data::GatherNodeDefinition| {
        !node.time_windows.is_empty()
            && node.time_windows.iter().all(|window| dark.contains(window))
    };
    let glow = data
        .recipes
        .iter()
        .find(|recipe| recipe.id == "glow_potion_recipe")
        .ok_or_else(|| "the glow potion recipe is missing".to_owned())?;
    for ingredient in &glow.ingredients {
        let sources = nodes
            .clone()
            .filter(|node| node.item_id == ingredient.item_id);
        let sold = data
            .stations
            .iter()
            .flat_map(|station| &station.stock)
            .any(|stock| stock.item_id == ingredient.item_id);
        if !sold
            && sources.clone().any(always_dark)
            && !sources.clone().any(|node| !always_dark(node))
        {
            return Err(format!(
                "the glow potion needs {} from a light-gated gather node",
                ingredient.item_id
            ));
        }
    }
    Ok(())
}

/// Check that nodes spawn and variants win the runtime condition match on
/// a day when a source node is actually available.
fn validate_gather_node_spawns(data: &GameData) -> Result<(), String> {
    let mut state = GameplayState::new(data);
    let mut before_quests = GameplayState::new(data);
    state
        .progression
        .completed_quests
        .extend(data.quests.iter().map(|quest| quest.id.clone()));
    let day_length = state.world.day_length_seconds;
    let mut unseen_variants = data
        .items
        .iter()
        .flat_map(|item| {
            item.wild_variants
                .iter()
                .map(|variant| (item.id.as_str(), variant.id.as_str()))
        })
        .collect::<std::collections::BTreeSet<_>>();
    for area in &data.areas {
        state.world.current_area_id.clone_from(&area.id);
        before_quests.world.current_area_id.clone_from(&area.id);
        let quest_gated = area
            .gather_nodes
            .iter()
            .filter(|node| !node.required_completed_quest.is_empty())
            .collect::<Vec<_>>();
        for node in &area.gather_nodes {
            if !node.required_journal_milestone.is_empty() {
                state.push_journal_milestone(&node.required_journal_milestone, "", "");
                before_quests.push_journal_milestone(&node.required_journal_milestone, "", "");
            }
        }
        let mut unseen: std::collections::HashSet<_> = area
            .gather_nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        for day in 0..60 {
            state.world.day_index = day;
            for fraction in [0.30, 0.50, 0.75, 0.95] {
                state.world.day_clock_seconds = day_length * fraction;
                state.refresh_available_nodes(data);
                if !quest_gated.is_empty() {
                    before_quests.world.day_index = day;
                    before_quests.world.day_clock_seconds = state.world.day_clock_seconds;
                    before_quests.refresh_available_nodes(data);
                    if let Some(node) = quest_gated
                        .iter()
                        .find(|node| before_quests.world.available_nodes.contains(&node.id))
                    {
                        return Err(format!(
                            "gather node {} spawns before quest {}",
                            node.id, node.required_completed_quest
                        ));
                    }
                }
                unseen.retain(|id| !state.world.available_nodes.contains(*id));
                for node in area
                    .gather_nodes
                    .iter()
                    .filter(|node| state.world.available_nodes.contains(&node.id))
                {
                    if let Some(variant) = state.matching_wild_variant(data, &node.item_id) {
                        unseen_variants.remove(&(node.item_id.as_str(), variant.id.as_str()));
                    }
                }
            }
        }
        if !unseen.is_empty() {
            let mut missing = unseen.into_iter().collect::<Vec<_>>();
            missing.sort_unstable();
            return Err(format!(
                "gather nodes in {} did not spawn: {}",
                area.id,
                missing.join(", ")
            ));
        }
    }
    if let Some((item, variant)) = unseen_variants.first() {
        return Err(format!(
            "variant {variant} of {item} did not appear on an available gather node"
        ));
    }
    Ok(())
}

/// A single blocker can prove an interaction unreachable. The check leaves
/// clearance for props such as planters whose interaction radius clears the bed.
fn check_interaction_reach(
    area: &AreaDefinition,
    id: &str,
    [x, y]: [f32; 2],
    reach: f32,
) -> Result<(), String> {
    for blocker in &area.blockers {
        let depth = (x - blocker.x)
            .min(blocker.x + blocker.w - x)
            .min(y - blocker.y)
            .min(blocker.y + blocker.h - y);
        if depth >= 0.0 && depth + PLAYER_RADIUS > reach {
            return Err(format!(
                "{id} in {} is buried beyond its interaction reach",
                area.id
            ));
        }
    }
    Ok(())
}

/// Verify authored lines are reachable across schedule windows and quest states.
fn validate_reachable_dialogue(data: &GameData) -> Result<(), String> {
    let mut silent = Vec::new();

    for npc in &data.npcs {
        if npc.id == "crow_guide" {
            continue;
        }
        let chain = npc.quest_chain().to_vec();
        let mut heard = std::collections::HashSet::new();

        // Before anything; after a brew; then each arc beat accepted and
        // finished in turn; with and without the town having recovered.
        // Every hour band, because where somebody is standing is now part
        // of what they say.
        for minutes in [8.0 * 60.0, 13.0 * 60.0, 18.0 * 60.0, 23.0 * 60.0] {
            for recovered in [false, true] {
                let mut state = GameplayState::new(data);
                state.set_clock_minutes(minutes);
                if recovered {
                    state.push_journal_milestone("greenhouse_repaired", "", "");
                }
                let collect =
                    |state: &GameplayState, heard: &mut std::collections::HashSet<String>| {
                        let selection = state.npc_dialogue_selection(data, npc);
                        heard.insert(selection.start.to_owned());
                        heard.insert(selection.progress.to_owned());
                        heard.insert(selection.complete.to_owned());
                    };

                collect(&state, &mut heard);
                state.progression.total_brews = 1;
                collect(&state, &mut heard);
                for quest_id in &chain {
                    state.progression.started_quests.insert(quest_id.clone());
                    collect(&state, &mut heard);
                    state.progression.started_quests.remove(quest_id);
                    state.progression.completed_quests.insert(quest_id.clone());
                    collect(&state, &mut heard);
                }
            }
        }

        let phase1 = &npc.phase1_dialogue;
        for (label, line) in [
            ("dialogue_complete", npc.dialogue_complete.as_str()),
            ("intro", phase1.intro.as_str()),
            ("pre_help_concern", phase1.pre_help_concern.as_str()),
            ("active_request", phase1.active_request.as_str()),
            ("post_help_relief", phase1.post_help_relief.as_str()),
            (
                "town_recovery_observation",
                phase1.town_recovery_observation.as_str(),
            ),
        ] {
            if !line.is_empty() && !heard.contains(line) {
                silent.push(format!("{}: {label}", npc.id));
            }
        }
        for entry in &npc.schedule {
            if !entry.while_here_line.is_empty() && !heard.contains(&entry.while_here_line) {
                silent.push(format!("{}: while_here_line/{}", npc.id, entry.time_window));
            }
        }
    }

    if !silent.is_empty() {
        silent.sort();
        return Err(format!("unreachable NPC dialogue: {}", silent.join(", ")));
    }
    Ok(())
}

/// Each away stop needs a line explaining that NPC's presence.
fn validate_away_dialogue(data: &GameData) -> Result<(), String> {
    let mut unexplained = Vec::new();
    let mut away = 0usize;

    for npc in &data.npcs {
        if npc.id == "crow_guide" {
            continue;
        }
        for entry in &npc.schedule {
            if entry.area_id == npc.area_id {
                continue;
            }
            away += 1;
            if entry.while_here_line.is_empty() {
                unexplained.push(format!(
                    "{} is in {} at {} for no stated reason",
                    npc.id, entry.area_id, entry.time_window
                ));
            }
        }
    }

    if away == 0 {
        return Err("no NPCs have an away stop".to_owned());
    }
    if !unexplained.is_empty() {
        return Err(format!(
            "unexplained NPC schedule stops: {}",
            unexplained.join(", ")
        ));
    }
    Ok(())
}
