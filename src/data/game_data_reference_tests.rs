//! Referential-integrity checks over the authored content: every id a piece of
//! content names must land on something real, and everything authored must be
//! reachable by some route the player actually has.
//!
//! Split out of `game_data.rs` when its test module alone passed 700 lines.

#[cfg(test)]
mod tests {
    use crate::data::load_embedded;

    #[test]
    fn every_quest_asks_for_a_quality_band_the_game_knows() {
        use crate::content::ui_copy;

        let known = [
            ui_copy("quality_band_crude"),
            ui_copy("quality_band_serviceable"),
            ui_copy("quality_band_fine"),
            ui_copy("quality_band_excellent"),
            ui_copy("quality_band_masterwork"),
        ];

        let data = load_embedded().expect("embedded game data should load");
        let unknown = data
            .quests
            .iter()
            .filter(|quest| !known.contains(&quest.minimum_quality_band.as_str()))
            .map(|quest| format!("{}: {:?}", quest.id, quest.minimum_quality_band))
            .collect::<Vec<_>>();

        assert!(
            unknown.is_empty(),
            "quests naming a band the game will silently read as Crude: {unknown:#?}"
        );
    }

    /// A room the player has to walk to should hold more than one thing. Two
    /// did not: the observatory, which the game *ends* in, and the archive,
    /// which holds the story's largest revelation — both a single node in a
    /// 960x720 floor. A room with one pickup in it is a corridor with a stop
    /// sign, and it reads as unfinished however good the writing on the walls.
    ///
    /// Two is a floor, not a target, and it is set at the leanest room that
    /// ships (the entry lab and the rune workshop, which are mostly benches and
    /// are meant to be).
    /// A warp's label is the sign on the door, and the area banner is the sign
    /// in the room. Nineteen of twenty-six matched exactly, so the intent was
    /// never in doubt — the other seven had simply drifted, and the same
    /// archive was reachable through a door marked "Archives" from one floor
    /// and "Tower Archives" from another. Nothing broke; the player was just
    /// told two different names for one room.
    /// A morph is the precision reward at the end of a recipe, and every one of
    /// them is gated on a catalyst tag. If the only thing carrying that tag
    /// comes from a single gather node, the whole branch inherits that node's
    /// weather: `kilnfire` gated **five** morphs behind one quarry node that
    /// appears twelve days in a hundred and cannot be bought.
    ///
    /// So each tag needs either a second source or a counter that sells it. The
    /// rule is deliberately about **routes, not rates** — counting days would
    /// mean picking a threshold, and a shop line is a real answer to scarcity
    /// even when the wild source stays rare.
    #[test]
    fn no_morph_branch_hangs_on_a_single_gather_node() {
        let data = load_embedded().expect("embedded game data should load");

        let wanted = data
            .recipes
            .iter()
            .flat_map(|recipe| recipe.morph_targets.iter())
            .filter(|morph| !morph.catalyst_tag.is_empty())
            .map(|morph| morph.catalyst_tag.clone())
            .collect::<std::collections::BTreeSet<_>>();

        let mut fragile = Vec::new();
        for tag in &wanted {
            let carriers = data
                .items
                .iter()
                .filter(|item| item.catalyst_tags.iter().any(|owned| owned == tag))
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>();
            let purchasable = data.stations.iter().any(|station| {
                station
                    .stock
                    .iter()
                    .any(|line| carriers.contains(&line.item_id.as_str()))
            });
            if carriers.len() < 2 && !purchasable {
                fragile.push(format!("{tag}: only {carriers:?}, and nowhere sells it"));
            }
        }

        assert!(
            fragile.is_empty(),
            "morph branches resting on one gather node: {fragile:#?}"
        );
    }

    #[test]
    fn every_door_is_signed_with_the_name_of_the_room_behind_it() {
        let data = load_embedded().expect("embedded game data should load");
        let names = data
            .areas
            .iter()
            .map(|area| (area.id.as_str(), area.name.as_str()))
            .collect::<std::collections::HashMap<_, _>>();

        let mismatched = data
            .areas
            .iter()
            .flat_map(|area| area.warps.iter().map(move |warp| (area, warp)))
            .filter_map(|(area, warp)| {
                let behind = names.get(warp.target_area.as_str())?;
                (warp.label != *behind).then(|| {
                    format!(
                        "{} in {}: labelled {:?}, room is {:?}",
                        warp.id, area.id, warp.label, behind
                    )
                })
            })
            .collect::<Vec<_>>();

        assert!(
            mismatched.is_empty(),
            "doors signed with a name the room does not use: {mismatched:#?}"
        );
    }

    #[test]
    fn no_room_is_worth_only_one_stop() {
        const MINIMUM_NODES: usize = 2;

        let data = load_embedded().expect("embedded game data should load");
        let sparse = data
            .areas
            .iter()
            .filter(|area| !area.gather_nodes.is_empty())
            .filter(|area| area.gather_nodes.len() < MINIMUM_NODES)
            .map(|area| format!("{}: {} node", area.id, area.gather_nodes.len()))
            .collect::<Vec<_>>();

        assert!(
            sparse.is_empty(),
            "rooms holding a single thing to find: {sparse:#?}"
        );
    }

    /// A plain ingredient earns its place by being wanted somewhere. Two herbs
    /// on the southern pass — `coldiron_lichen` and `rimeflower` — were authored
    /// with conditions, variants and prose, and then no recipe in the game
    /// asked for either, so the newest biome's whole harvest fed nothing. They
    /// were pickable, describable, and pointless.
    ///
    /// Creatures and catalysts are excluded deliberately: creatures feed
    /// habitats and catalysts are matched by `catalyst_tag` rather than by id,
    /// so neither shows up in a recipe's ingredient list even when in demand.
    #[test]
    fn every_gatherable_ingredient_is_wanted_by_some_recipe() {
        use crate::data::ItemCategory;

        let data = load_embedded().expect("embedded game data should load");
        let wanted = data
            .recipes
            .iter()
            .flat_map(|recipe| recipe.ingredients.iter().map(|entry| entry.item_id.clone()))
            .collect::<std::collections::HashSet<_>>();

        let idle = data
            .items
            .iter()
            .filter(|item| item.category == ItemCategory::Ingredient)
            .filter(|item| !wanted.contains(&item.id))
            .map(|item| item.id.clone())
            .collect::<std::collections::BTreeSet<_>>();

        assert!(
            idle.is_empty(),
            "ingredients that can be picked but that nothing brews with: {idle:?}"
        );
    }

    #[test]
    fn every_brewing_trait_has_a_bench_that_favours_it() {
        use crate::data::ItemCategory;

        let data = load_embedded().expect("embedded game data should load");
        let favoured = data
            .stations
            .iter()
            .filter(|station| station.kind == crate::data::StationKind::Alchemy)
            .flat_map(|station| station.room_bonus.favored_traits.iter().cloned())
            .collect::<std::collections::HashSet<_>>();

        let unrewarded = data
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item.category,
                    ItemCategory::Ingredient | ItemCategory::Catalyst | ItemCategory::Creature
                )
            })
            .flat_map(|item| item.traits.iter().cloned())
            .filter(|item_trait| !favoured.contains(item_trait))
            .collect::<std::collections::BTreeSet<_>>();

        assert!(
            unrewarded.is_empty(),
            "traits no bench rewards, so nowhere is the right place to brew them: {unrewarded:?}"
        );
    }

    /// Imbuing has to leave a mark the rest of the game can read.
    ///
    /// The rune floor is the deepest verb in the tower and its outputs were
    /// indistinguishable, to every trait check in the game, from any other
    /// bottle: `spread`, `echo` and `delay` sat on the three runes and on
    /// nothing else, so a pattern was a name and a price and no property. Now
    /// each output carries the pattern its rune put into it, which is what lets
    /// a request ask for the echoed dose specifically and what a compound brew
    /// reads when one is folded in.
    ///
    /// The rule is per-rune rather than a hardcoded list, so a fifth rune is
    /// covered the day it is authored.
    #[test]
    fn an_imbued_bottle_carries_the_pattern_it_was_given() {
        let data = load_embedded().expect("embedded game data should load");
        let mut unmarked = Vec::new();

        for recipe in &data.rune_recipes {
            let (Some(rune), Some(output)) = (
                data.item(&recipe.rune_item_id),
                data.item(&recipe.output_item_id),
            ) else {
                continue; // resolution is `quest_chains_and_gates_resolve`'s job
            };
            // `arcane` is what every rune is; the other trait is what it does.
            let Some(pattern) = rune.traits.iter().find(|held| *held != "arcane") else {
                unmarked.push(format!("{} has no pattern trait at all", rune.id));
                continue;
            };
            if !output.traits.contains(pattern) {
                unmarked.push(format!(
                    "{}: {} leaves no {pattern} on {}",
                    recipe.id, rune.id, output.id
                ));
            }
        }

        assert!(
            unmarked.is_empty(),
            "rune patterns that leave no mark:
{unmarked:#?}"
        );
    }

    /// A pattern nothing asks for is a label. Each one has to be wanted by a
    /// request or rewarded by a bench, or the rune floor is making bottles that
    /// differ from ordinary ones only in price.
    #[test]
    fn every_rune_pattern_is_asked_for_by_something() {
        let data = load_embedded().expect("embedded game data should load");

        let mut wanted = std::collections::HashSet::new();
        for quest in &data.quests {
            wanted.insert(quest.required_trait.clone());
            wanted.extend(quest.required_traits.iter().cloned());
        }
        for recipe in &data.recipes {
            wanted.extend(recipe.preferred_traits.iter().cloned());
            wanted.extend(recipe.required_sequence.iter().cloned());
        }
        for station in &data.stations {
            wanted.extend(station.room_bonus.favored_traits.iter().cloned());
        }

        let ignored = data
            .items
            .iter()
            .filter(|item| item.category == crate::data::ItemCategory::Rune)
            .flat_map(|rune| rune.traits.iter())
            .filter(|held| *held != "arcane")
            .filter(|pattern| !wanted.contains(*pattern))
            .collect::<std::collections::BTreeSet<_>>();

        assert!(
            ignored.is_empty(),
            "rune patterns nothing wants: {ignored:?}"
        );
    }
}
