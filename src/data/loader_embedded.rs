//! Assembles the authored content files before cross-reference validation.

use serde::Deserialize;

use crate::data::{
    AreaDefinition, GameConfig, GameDataParts, GatheringRouteDefinition, ItemDefinition,
    MutationFormulaDefinition, NpcDefinition, QuestDefinition, RecipeDefinition,
    RuneRecipeDefinition, StationDefinition,
};

/// One file per area, so a room's blockers, warps and gather nodes stay small
/// enough to read at once. This order is the order areas load in.
const AREA_SOURCES: &[(&str, &str)] = &[
    (
        "world/areas/tower_entry",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/tower_entry.json"),
    ),
    (
        "world/areas/north_plains",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/north_plains.json"),
    ),
    (
        "world/areas/town_square",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/town_square.json"),
    ),
    (
        "world/areas/moonlit_forest",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/moonlit_forest.json"),
    ),
    (
        "world/areas/rock_fields",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/rock_fields.json"),
    ),
    (
        "world/areas/lake_shore",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/lake_shore.json"),
    ),
    (
        "world/areas/sunscar_desert",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/sunscar_desert.json"),
    ),
    (
        "world/areas/tropical_rainforest",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/areas/tropical_rainforest.json"
        ),
    ),
    (
        "world/areas/greenhouse_floor",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/greenhouse_floor.json"),
    ),
    (
        "world/areas/containment_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/areas/containment_floor.json"
        ),
    ),
    (
        "world/areas/rune_workshop_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/areas/rune_workshop_floor.json"
        ),
    ),
    (
        "world/areas/archive_floor",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/archive_floor.json"),
    ),
    (
        "world/areas/observatory_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/areas/observatory_floor.json"
        ),
    ),
    (
        "world/areas/southern_pass",
        macroquad_toolkit::include_json_str!("../../assets/data/world/areas/southern_pass.json"),
    ),
];

/// Ingredients are filed under the biome that anchors them. Herbs gathered in
/// three or more areas, or produced rather than gathered, live in `shared`.
const ITEM_SOURCES: &[(&str, &str)] = &[
    (
        "items/ingredients_shared",
        macroquad_toolkit::include_json_str!("../../assets/data/items/ingredients_shared.json"),
    ),
    (
        "items/ingredients_plains",
        macroquad_toolkit::include_json_str!("../../assets/data/items/ingredients_plains.json"),
    ),
    (
        "items/ingredients_moonlit_forest",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_moonlit_forest.json"
        ),
    ),
    (
        "items/ingredients_rock_fields",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_rock_fields.json"
        ),
    ),
    (
        "items/ingredients_lake_shore",
        macroquad_toolkit::include_json_str!("../../assets/data/items/ingredients_lake_shore.json"),
    ),
    (
        "items/ingredients_sunscar_desert",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_sunscar_desert.json"
        ),
    ),
    (
        "items/ingredients_rainforest",
        macroquad_toolkit::include_json_str!("../../assets/data/items/ingredients_rainforest.json"),
    ),
    (
        "items/ingredients_containment",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_containment.json"
        ),
    ),
    (
        "items/ingredients_southern_pass",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_southern_pass.json"
        ),
    ),
    (
        "items/ingredients_observatory",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/items/ingredients_observatory.json"
        ),
    ),
    (
        "items/ingredients_archive",
        macroquad_toolkit::include_json_str!("../../assets/data/items/ingredients_archive.json"),
    ),
    (
        "items/materials",
        macroquad_toolkit::include_json_str!("../../assets/data/items/materials.json"),
    ),
    (
        "items/potions_restore",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_restore.json"),
    ),
    (
        "items/potions_restore_tower",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_restore_tower.json"),
    ),
    (
        "items/potions_glow",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_glow.json"),
    ),
    // The archive's lights are a family of their own: they show a surface
    // rather than a distance, and they are brewed at the reading bench, which
    // already has its own recipe file.
    (
        "items/potions_glow_reading",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_glow_reading.json"),
    ),
    (
        "items/potions_speed",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_speed.json"),
    ),
    (
        "items/potions_unstable",
        macroquad_toolkit::include_json_str!("../../assets/data/items/potions_unstable.json"),
    ),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedConfigData {
    config: GameConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedRouteData {
    #[serde(default)]
    gathering_routes: Vec<GatheringRouteDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedStationData {
    #[serde(default)]
    stations: Vec<StationDefinition>,
}

/// One file per room, like the areas themselves. A room's benches, beds,
/// habitats and counters are read together and belong together.
const STATION_SOURCES: &[(&str, &str)] = &[
    (
        "world/stations/tower_entry",
        macroquad_toolkit::include_json_str!("../../assets/data/world/stations/tower_entry.json"),
    ),
    (
        "world/stations/greenhouse_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/stations/greenhouse_floor.json"
        ),
    ),
    (
        "world/stations/town_square",
        macroquad_toolkit::include_json_str!("../../assets/data/world/stations/town_square.json"),
    ),
    (
        "world/stations/containment_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/stations/containment_floor.json"
        ),
    ),
    (
        "world/stations/rune_workshop_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/stations/rune_workshop_floor.json"
        ),
    ),
    (
        "world/stations/archive_floor",
        macroquad_toolkit::include_json_str!("../../assets/data/world/stations/archive_floor.json"),
    ),
    (
        "world/stations/observatory_floor",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/world/stations/observatory_floor.json"
        ),
    ),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedNpcData {
    #[serde(default)]
    npcs: Vec<NpcDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedQuestData {
    #[serde(default)]
    quests: Vec<QuestDefinition>,
}

/// Requests split by who hands them out and what it takes to be offered one: a
/// townsperson working through their own arc, the open board in the square, the
/// standing work that only comes to somebody who has earned it, the commissions
/// the player pays into rather than being paid for, the unsigned notes, and the
/// work the valley places once it no longer needs rescuing.
///
/// The unsigned chain came out of the standing board because it is a story
/// rather than a supply arrangement — five notes in one hand with their own
/// beats — and because that file had reached 776 lines.
const QUEST_SOURCES: &[(&str, &str)] = &[
    (
        "town/quests_arcs",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_arcs.json"),
    ),
    (
        "town/quests_board",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board.json"),
    ),
    (
        "town/quests_board_standing",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board_standing.json"),
    ),
    (
        "town/quests_board_commissions",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/town/quests_board_commissions.json"
        ),
    ),
    (
        "town/quests_board_unsigned",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board_unsigned.json"),
    ),
    (
        "town/quests_board_afterward",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board_afterward.json"),
    ),
    // Orders that exist only because a particular piece of ground does. Filed
    // apart from the standing orders because the standing file was at 658 lines
    // and because these six share a cause rather than a tier: each is the
    // greenhouse's flat, two-reagent brew for somewhere an arc opened, and none
    // of them had a buyer until the bench was counted room by room.
    (
        "town/quests_board_ground",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board_ground.json"),
    ),
    // The plain supply lines: bottles the valley simply uses, ordered because
    // somebody has run out rather than because anything is wrong. Filed apart
    // because that is what they have in common — these are the last ten potions
    // in the game that nothing at all asked for, and the reason each is here is
    // that its own description had already named a buyer.
    (
        "town/quests_board_supply",
        macroquad_toolkit::include_json_str!("../../assets/data/town/quests_board_supply.json"),
    ),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedItemData {
    items: Vec<ItemDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedRecipeData {
    #[serde(default)]
    recipes: Vec<RecipeDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedRuneRecipeData {
    #[serde(default)]
    rune_recipes: Vec<RuneRecipeDefinition>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmbeddedMutationData {
    #[serde(default)]
    mutation_formulas: Vec<MutationFormulaDefinition>,
}

/// Recipes are filed under the effect kind their output potion leads with, so
/// a formula's home is decided by what it does rather than when it was added.
const RECIPE_SOURCES: &[(&str, &str)] = &[
    (
        "crafting/recipes_restore_entry_cauldron",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_restore_entry_cauldron.json"
        ),
    ),
    (
        "crafting/recipes_restore_greenhouse_still",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_restore_greenhouse_still.json"
        ),
    ),
    (
        "crafting/recipes_restore_containment_cold_bench",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_restore_containment_cold_bench.json"
        ),
    ),
    (
        "crafting/recipes_restore_rune_forge_bench",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_restore_rune_forge_bench.json"
        ),
    ),
    (
        "crafting/recipes_restore_archive_reading_bench",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_restore_archive_reading_bench.json"
        ),
    ),
    (
        "crafting/recipes_glow",
        macroquad_toolkit::include_json_str!("../../assets/data/crafting/recipes_glow.json"),
    ),
    (
        "crafting/recipes_glow_archive_reading_bench",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_glow_archive_reading_bench.json"
        ),
    ),
    (
        "crafting/recipes_speed",
        macroquad_toolkit::include_json_str!("../../assets/data/crafting/recipes_speed.json"),
    ),
    (
        "crafting/recipes_speed_archive_reading_bench",
        macroquad_toolkit::include_json_str!(
            "../../assets/data/crafting/recipes_speed_archive_reading_bench.json"
        ),
    ),
];

fn load_areas() -> Result<Vec<AreaDefinition>, String> {
    AREA_SOURCES
        .iter()
        .map(|&(label, source)| {
            macroquad_toolkit::data_loader::load_embedded_json_labeled(label, source)
        })
        .collect()
}

fn load_items() -> Result<Vec<ItemDefinition>, String> {
    let mut items = Vec::new();
    for &(label, source) in ITEM_SOURCES {
        let part: EmbeddedItemData =
            macroquad_toolkit::data_loader::load_embedded_json_labeled(label, source)?;
        items.extend(part.items);
    }
    Ok(items)
}

fn load_stations() -> Result<Vec<StationDefinition>, String> {
    let mut stations = Vec::new();
    for &(label, source) in STATION_SOURCES {
        let part: EmbeddedStationData =
            macroquad_toolkit::data_loader::load_embedded_json_labeled(label, source)?;
        stations.extend(part.stations);
    }
    Ok(stations)
}

fn load_quests() -> Result<Vec<QuestDefinition>, String> {
    let mut quests = Vec::new();
    for &(label, source) in QUEST_SOURCES {
        let part: EmbeddedQuestData =
            macroquad_toolkit::data_loader::load_embedded_json_labeled(label, source)?;
        quests.extend(part.quests);
    }
    Ok(quests)
}

fn load_recipes(replacement: Option<(&str, &str)>) -> Result<Vec<RecipeDefinition>, String> {
    let mut recipes = Vec::new();
    for &(label, source) in RECIPE_SOURCES {
        let part: EmbeddedRecipeData = macroquad_toolkit::data_loader::load_embedded_json_labeled(
            label,
            candidate_source(label, source, replacement),
        )?;
        recipes.extend(part.recipes);
    }
    Ok(recipes)
}

fn candidate_source<'a>(
    label: &str,
    embedded: &'a str,
    replacement: Option<(&str, &'a str)>,
) -> &'a str {
    replacement
        .filter(|(candidate, _)| *candidate == label)
        .map_or(embedded, |(_, json)| json)
}

pub(super) fn load_embedded_parts(
    replacement: Option<(&str, &str)>,
) -> Result<GameDataParts, String> {
    if let Some((label, _)) = replacement {
        if label != "game_data_config" && !RECIPE_SOURCES.iter().any(|(name, _)| *name == label) {
            return Err(format!("unknown replaceable content label {label}"));
        }
    }
    let config: EmbeddedConfigData = macroquad_toolkit::data_loader::load_embedded_json_labeled(
        "game_data_config",
        candidate_source(
            "game_data_config",
            macroquad_toolkit::include_json_str!("../../assets/data/game_data_config.json"),
            replacement,
        ),
    )?;
    let routes: EmbeddedRouteData = macroquad_toolkit::data_loader::load_embedded_json_labeled(
        "world/gathering_routes",
        macroquad_toolkit::include_json_str!("../../assets/data/world/gathering_routes.json"),
    )?;
    let npc: EmbeddedNpcData = macroquad_toolkit::data_loader::load_embedded_json_labeled(
        "town/npcs",
        macroquad_toolkit::include_json_str!("../../assets/data/town/npcs.json"),
    )?;
    let runes: EmbeddedRuneRecipeData = macroquad_toolkit::data_loader::load_embedded_json_labeled(
        "crafting/rune_recipes",
        macroquad_toolkit::include_json_str!("../../assets/data/crafting/rune_recipes.json"),
    )?;
    let mutations: EmbeddedMutationData =
        macroquad_toolkit::data_loader::load_embedded_json_labeled(
            "crafting/mutation_formulas",
            macroquad_toolkit::include_json_str!(
                "../../assets/data/crafting/mutation_formulas.json"
            ),
        )?;

    Ok(GameDataParts {
        config: config.config,
        areas: load_areas()?,
        gathering_routes: routes.gathering_routes,
        npcs: npc.npcs,
        quests: load_quests()?,
        items: load_items()?,
        recipes: load_recipes(replacement)?,
        rune_recipes: runes.rune_recipes,
        mutation_formulas: mutations.mutation_formulas,
        stations: load_stations()?,
    })
}
