//! Checks authored placement against the game's movement and interaction rules.

use crate::data::{AreaDefinition, GameData, StationKind};

use super::gameplay_duplication::{duplication_cost, duplication_item_allowed};
use super::gameplay_planters::planter_accepts;
use super::gameplay_reagent_bottles::validate_compound_brew_quality;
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
    validate_resale_prices(data)?;
    validate_compound_brew_quality(data)?;
    validate_glow_reagent_sources(data)?;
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
        for node in &area.gather_nodes {
            if !node.required_journal_milestone.is_empty() {
                state.push_journal_milestone(&node.required_journal_milestone, "", "");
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
