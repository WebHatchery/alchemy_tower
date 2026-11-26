//! Playability checks over the authored content: that a new game can be
//! finished, that every quest spec can actually be brewed, and that nothing
//! waits on a flag the game never sets.
//!
//! Split out of `game_data.rs` when its test module alone passed 700 lines.

#[cfg(test)]
mod tests {
    use crate::data::load_embedded;
    use crate::data::GameData;

    /// A brew keeps about two traits, chosen by the recipe's guaranteed and
    /// preferred lists and by what its reagents have most of. A request naming
    /// traits the delivered bottle can never carry looks perfectly reasonable in
    /// the data and can never be handed in, so ask the real rule rather than
    /// guessing at it.
    #[test]
    fn every_quest_spec_can_actually_be_brewed() {
        let data = load_embedded().expect("embedded game data should load");
        let mut impossible = Vec::new();

        for quest in &data.quests {
            let required_traits = quest
                .required_traits
                .iter()
                .chain((!quest.required_trait.is_empty()).then_some(&quest.required_trait))
                .collect::<std::collections::BTreeSet<_>>();
            let required_effects = quest
                .required_effect_kinds
                .iter()
                .chain(
                    (!quest.required_effect_kind.is_empty()).then_some(&quest.required_effect_kind),
                )
                .collect::<std::collections::BTreeSet<_>>();
            if required_traits.is_empty() && required_effects.is_empty() {
                continue;
            }

            let trait_target = if quest.minimum_trait_matches == 0 {
                required_traits.len()
            } else {
                (quest.minimum_trait_matches as usize).min(required_traits.len())
            };
            let effect_target = if quest.minimum_effect_matches == 0 {
                required_effects.len()
            } else {
                (quest.minimum_effect_matches as usize).min(required_effects.len())
            };

            if let Some(item) = data.item(&quest.required_item_id) {
                let carried = item
                    .effects
                    .iter()
                    .map(|effect| effect.kind.as_str())
                    .collect::<std::collections::BTreeSet<_>>();
                let hits = required_effects
                    .iter()
                    .filter(|kind| carried.contains(kind.as_str()))
                    .count();
                if hits < effect_target {
                    impossible.push(format!(
                        "{}: {} only does {:?}, short of {:?}",
                        quest.id, quest.required_item_id, carried, required_effects
                    ));
                }
            }

            if trait_target == 0 {
                continue;
            }
            let reachable = reachable_traits(&data, &quest.required_item_id);
            let hits = required_traits
                .iter()
                .filter(|wanted| reachable.contains(wanted.as_str()))
                .count();
            if hits < trait_target {
                impossible.push(format!(
                    "{}: {} can carry {:?}, so it cannot meet {} of {:?}",
                    quest.id, quest.required_item_id, reachable, trait_target, required_traits
                ));
            }
        }

        assert!(
            impossible.is_empty(),
            "quest specs no brew can satisfy:\n{impossible:#?}"
        );
    }

    /// What a bottle of this item can carry, taken from the real rules. A
    /// catalyst can add more, so this is the honest floor.
    ///
    /// Two sources, because there are two ways to end up holding one. A brew
    /// inherits from its recipe and its reagents. Anything that did not come off
    /// a bench — bought, gifted, or handed back by the rune workshop — carries
    /// the item's own authored traits, which is exactly what
    /// `plain_bottle_qualifies` checks a delivery against. Walking only the
    /// recipes made every imbued bottle look traitless, so a request for the
    /// pattern a rune had just put into it read as impossible.
    fn reachable_traits(data: &GameData, item_id: &str) -> std::collections::BTreeSet<String> {
        let mut reachable: std::collections::BTreeSet<String> = data
            .item(item_id)
            .map(|item| item.traits.iter().cloned().collect())
            .unwrap_or_default();
        for recipe in &data.recipes {
            let produces = recipe.output_item_id == item_id
                || recipe
                    .morph_targets
                    .iter()
                    .any(|morph| morph.output_item_id == item_id);
            if !produces {
                continue;
            }
            let ingredients = recipe
                .ingredients
                .iter()
                .filter_map(|ingredient| data.item(&ingredient.item_id))
                .collect::<Vec<_>>();
            reachable.extend(crate::alchemy::inherited_traits(recipe, &ingredients, None));
        }
        reachable
    }

    /// Areas a new game can walk to before satisfying any gate at all.
    fn areas_open_at_the_start(data: &GameData) -> std::collections::HashSet<String> {
        let mut open = std::collections::HashSet::new();
        let mut frontier = vec![data.config.starting_area.clone()];
        while let Some(area_id) = frontier.pop() {
            if !open.insert(area_id.clone()) {
                continue;
            }
            let Some(area) = data.area(&area_id) else {
                continue;
            };
            for warp in &area.warps {
                let ungated = warp.required_total_brews == 0
                    && warp.required_coins == 0
                    && warp.required_item_id.is_empty()
                    && warp.required_mastered_recipe.is_empty()
                    && warp.required_journal_milestone.is_empty()
                    && warp.required_completed_quest.is_empty();
                if ungated {
                    frontier.push(warp.target_area.clone());
                }
            }
        }
        open
    }

    /// The first request a player can accept must be completable with what a
    /// new game can actually reach. Twenty-three passes of content moved the
    /// world around underneath the opening — the tower entry's only gatherables
    /// ended up behind a late-game quest — and nothing would have said so.
    #[test]
    fn the_opening_can_be_completed_from_a_new_game() {
        let data = load_embedded().expect("embedded game data should load");
        let open_areas = areas_open_at_the_start(&data);

        let mut available = std::collections::HashSet::new();
        for area_id in &open_areas {
            let Some(area) = data.area(area_id) else {
                continue;
            };
            for node in &area.gather_nodes {
                if node.required_completed_quest.is_empty() {
                    available.insert(node.item_id.clone());
                }
            }
            for station in data.stations.iter().filter(|s| &s.area_id == area_id) {
                if station.required_completed_quest.is_empty()
                    && station.required_journal_milestone.is_empty()
                {
                    available.extend(station.stock.iter().map(|s| s.item_id.clone()));
                }
            }
        }

        let opening_quests = data
            .quests
            .iter()
            .filter(|quest| {
                // Every gate, not just the three this originally knew about. A
                // request waiting on a journal beat, a mastered formula or
                // somebody's standing is not on offer at the start, and reading
                // it as one made the post-ending board look like the opening.
                quest.prerequisite_quests.is_empty()
                    && quest.required_unlocked_warp.is_empty()
                    && quest.minimum_total_brews == 0
                    && quest.required_journal_milestone.is_empty()
                    && quest.required_mastered_recipe.is_empty()
                    && quest.required_rapport_npc_id.is_empty()
                    && !quest.required_item_id.is_empty()
            })
            .collect::<Vec<_>>();
        assert!(
            !opening_quests.is_empty(),
            "no quest is available at the very start"
        );

        let mut blocked = Vec::new();
        for quest in opening_quests {
            let brewable = data.recipes.iter().any(|recipe| {
                recipe.output_item_id == quest.required_item_id
                    && recipe
                        .ingredients
                        .iter()
                        .all(|ingredient| available.contains(&ingredient.item_id))
                    && data
                        .stations
                        .iter()
                        .any(|s| s.id == recipe.station_id && open_areas.contains(&s.area_id))
            });
            if !brewable {
                blocked.push(format!(
                    "{} wants {}, which cannot be brewed from what a new game can reach",
                    quest.id, quest.required_item_id
                ));
            }
        }

        assert!(
            blocked.is_empty(),
            "the opening is not completable:
{blocked:#?}
reachable areas: {open_areas:?}"
        );
    }

    /// Imbuing spends a rune and a finished bottle, and three of the four runes
    /// cost coin while the fourth can only be prised off ward frames that have
    /// already let go. A pattern whose output is worth less than what went into
    /// it is therefore a trap, and the drafts list advertises every pattern
    /// equally — the player has no way to tell before spending the rune.
    ///
    /// All seventeen already honour this, including the four salvage reworks,
    /// which take a spoiled brew and are the largest upgrades in the layer.
    /// Base value is the honest proxy here: it is what the game itself uses to
    /// price a bottle.
    #[test]
    fn imbuing_is_never_a_downgrade() {
        let data = load_embedded().expect("embedded game data should load");
        let mut traps = Vec::new();

        for recipe in &data.rune_recipes {
            let (Some(input), Some(output)) = (
                data.item(&recipe.input_item_id),
                data.item(&recipe.output_item_id),
            ) else {
                continue; // resolution is `quest_chains_and_gates_resolve`'s job
            };
            if output.base_value <= input.base_value {
                traps.push(format!(
                    "{}: {} at {}c becomes {} at {}c",
                    recipe.id, input.id, input.base_value, output.id, output.base_value
                ));
            }
        }

        assert!(
            !data.rune_recipes.is_empty(),
            "no rune patterns loaded at all"
        );
        assert!(
            traps.is_empty(),
            "rune patterns that cost more than they give:\n{traps:#?}"
        );
    }

    /// A habitat only does anything once a creature is put in it, so a habitat
    /// whose creature exists nowhere in the valley is furniture: it can be
    /// built, gated, drawn and walked past, and never stocked. That has already
    /// shipped once — the bloomwing habitat went in a whole pass before there
    /// was any way to meet a bloomwing — and it was found by hand rather than
    /// by the suite, which is the argument for spending a test on it.
    ///
    /// Buying counts. The valley's counters sell things nobody will say where
    /// they got, and a habitat stocked from a shop is stocked.
    #[test]
    fn every_habitat_creature_can_be_met() {
        let data = load_embedded().expect("embedded game data should load");
        let mut sources = std::collections::HashSet::new();
        for area in &data.areas {
            for node in &area.gather_nodes {
                sources.insert(node.item_id.as_str());
            }
        }
        for station in &data.stations {
            for stocked in &station.stock {
                sources.insert(stocked.item_id.as_str());
            }
        }

        let mut housed = 0usize;
        let mut orphans = Vec::new();
        for station in &data.stations {
            for creature_id in &station.habitat_creature_ids {
                housed += 1;
                if !sources.contains(creature_id.as_str()) {
                    orphans.push(format!(
                        "{} houses {creature_id}, which cannot be gathered or bought anywhere",
                        station.id
                    ));
                }
            }
        }

        // Zero habitats would pass the loop above without asserting anything.
        assert!(housed > 0, "no habitat houses anything at all");
        assert!(
            orphans.is_empty(),
            "habitats waiting on creatures that cannot be met:\n{orphans:#?}"
        );
    }

    /// Every way the game knows to make an item: brewing it, or branching a brew
    /// into one of its morphs.
    fn ways_to_make<'a>(
        data: &'a GameData,
        item_id: &str,
    ) -> Vec<&'a crate::data::RecipeDefinition> {
        data.recipes
            .iter()
            .filter(|recipe| {
                recipe.output_item_id == item_id
                    || recipe
                        .morph_targets
                        .iter()
                        .any(|morph| morph.output_item_id == item_id)
            })
            .collect()
    }

    /// True when no route to `item_id` avoids the forbidden ingredients — an
    /// item is blocked when it is forbidden outright, or when every recipe for
    /// it has at least one blocked ingredient. Items nothing brews are ground
    /// or shop stock and count as available.
    fn item_is_blocked(
        data: &GameData,
        item_id: &str,
        forbidden: &std::collections::HashSet<&str>,
        visiting: &mut Vec<String>,
    ) -> bool {
        if forbidden.contains(item_id) {
            return true;
        }
        // A recipe reachable only by looping back through itself is no route.
        if visiting.iter().any(|seen| seen == item_id) {
            return true;
        }
        let recipes = ways_to_make(data, item_id);
        if recipes.is_empty() {
            return false;
        }
        visiting.push(item_id.to_owned());
        let blocked = recipes.iter().all(|recipe| {
            recipe
                .ingredients
                .iter()
                .any(|ingredient| item_is_blocked(data, &ingredient.item_id, forbidden, visiting))
        });
        visiting.pop();
        blocked
    }

    /// A warp gated on a finished quest can strand the player in one very quiet
    /// way: put the ingredients that quest needs on the far side of the gate it
    /// opens. Nothing about the authoring makes that visible — the Southern
    /// Pass carries five ingredients found nowhere else, and its gate went
    /// unenforced for months, so the arrangement was never under any pressure.
    /// Now that the gate is real, this asserts the key is not locked inside the
    /// door it opens.
    #[test]
    fn a_story_gate_never_locks_away_its_own_key() {
        let data = load_embedded().expect("embedded game data should load");
        let mut gates = 0usize;
        let mut deadlocks = Vec::new();

        for area in &data.areas {
            for warp in &area.warps {
                if warp.required_completed_quest.is_empty() {
                    continue;
                }
                gates += 1;

                // Ingredients the far side is the only source of. Approximate
                // "far side" as the target area itself, which is where a gate's
                // exclusive ground actually sits.
                let Some(target) = data.area(&warp.target_area) else {
                    continue;
                };
                let mut elsewhere = std::collections::HashSet::new();
                for other in data.areas.iter().filter(|a| a.id != target.id) {
                    elsewhere.extend(other.gather_nodes.iter().map(|node| node.item_id.as_str()));
                }
                for station in &data.stations {
                    elsewhere.extend(station.stock.iter().map(|stocked| stocked.item_id.as_str()));
                }
                let behind_the_gate = target
                    .gather_nodes
                    .iter()
                    .map(|node| node.item_id.as_str())
                    .filter(|item_id| !elsewhere.contains(item_id))
                    .collect::<std::collections::HashSet<_>>();
                if behind_the_gate.is_empty() {
                    continue;
                }

                // Everything the gate quest and its prerequisites ask for.
                let mut chain = vec![warp.required_completed_quest.clone()];
                let mut walked = std::collections::HashSet::new();
                while let Some(quest_id) = chain.pop() {
                    if !walked.insert(quest_id.clone()) {
                        continue;
                    }
                    let Some(quest) = data.quest(&quest_id) else {
                        continue;
                    };
                    chain.extend(quest.prerequisite_quests.iter().cloned());
                    if quest.required_item_id.is_empty() {
                        continue;
                    }
                    if item_is_blocked(
                        &data,
                        &quest.required_item_id,
                        &behind_the_gate,
                        &mut Vec::new(),
                    ) {
                        deadlocks.push(format!(
                            "{} opens on {}, but {} needs {} and only {} carries the makings",
                            warp.id,
                            warp.required_completed_quest,
                            quest.id,
                            quest.required_item_id,
                            target.id
                        ));
                    }
                }
            }
        }

        assert!(gates > 0, "no warp in the world waits on a finished quest");
        assert!(
            deadlocks.is_empty(),
            "story gates that lock away their own key:\n{deadlocks:#?}"
        );
    }
}
