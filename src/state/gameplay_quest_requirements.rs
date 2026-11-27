//! Computes trait and effect requirements and match counts.

use crate::data::{GameData, QuestDefinition};

pub(super) use crate::quest_traits::{matching_requirement_count, requirement_target};

pub(super) fn quest_required_traits(quest: &QuestDefinition) -> Vec<&str> {
    crate::quest_traits::required_traits(&quest.required_trait, &quest.required_traits)
}

pub(super) fn quest_required_effect_kinds(quest: &QuestDefinition) -> Vec<&str> {
    let mut effects = quest
        .required_effect_kinds
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    if !quest.required_effect_kind.is_empty()
        && !effects.contains(&quest.required_effect_kind.as_str())
    {
        effects.push(&quest.required_effect_kind);
    }
    effects
}

pub(super) fn trait_requirement_target(quest: &QuestDefinition) -> usize {
    requirement_target(
        quest_required_traits(quest).len(),
        quest.minimum_trait_matches,
    )
}

pub(super) fn effect_requirement_target(quest: &QuestDefinition) -> usize {
    requirement_target(
        quest_required_effect_kinds(quest).len(),
        quest.minimum_effect_matches,
    )
}

pub(super) fn trait_requirement_met(quest: &QuestDefinition, actual_traits: &[String]) -> bool {
    crate::quest_traits::matches_trait_requirements(
        &quest.required_trait,
        &quest.required_traits,
        quest.minimum_trait_matches,
        actual_traits,
    )
}

pub(super) fn effect_requirement_met(
    data: &GameData,
    quest: &QuestDefinition,
    effect_kinds: Option<&[String]>,
) -> bool {
    let required_effects = quest_required_effect_kinds(quest);
    let target = effect_requirement_target(quest);
    if target == 0 {
        return true;
    }

    let owned_effects = effect_kinds
        .map(|effects| effects.to_vec())
        .or_else(|| {
            data.item(&quest.required_item_id).map(|item| {
                item.effects
                    .iter()
                    .map(|effect| effect.kind.to_string())
                    .collect::<Vec<_>>()
            })
        })
        .unwrap_or_default();

    matching_requirement_count(&required_effects, &owned_effects) >= target
}
