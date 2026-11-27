//! Checks quest availability against progression requirements.

use super::GameplayState;
use crate::data::{GameData, QuestDefinition};

#[path = "gameplay_quest_unlock_text.rs"]
mod quest_unlock_text;

use self::quest_unlock_text::QuestUnlockRequirements;

impl GameplayState {
    pub(super) fn quest_is_available(&self, quest: &QuestDefinition) -> bool {
        quest
            .prerequisite_quests
            .iter()
            .all(|quest_id| self.progression.completed_quests.contains(quest_id))
            && (quest.required_unlocked_warp.is_empty()
                || self
                    .progression
                    .unlocked_warps
                    .contains(&quest.required_unlocked_warp))
            && self.progression.total_brews >= quest.minimum_total_brews
            && self.has_mastered_requirement(quest)
            && self.has_rapport_requirement(quest)
            && self.has_journal_requirement(quest)
    }

    /// Beat gate. The same field warps, stations and gather nodes already read,
    /// which is what lets a request wait on the ending without any new gating
    /// machinery — `observatory_ending` is a journal beat like any other.
    fn has_journal_requirement(&self, quest: &QuestDefinition) -> bool {
        quest.required_journal_milestone.is_empty()
            || self.has_journal_milestone(&quest.required_journal_milestone)
    }

    /// Standing gate. A townsperson who counts the player a confidant asks for
    /// things they would not mention to a stranger.
    fn has_rapport_requirement(&self, quest: &QuestDefinition) -> bool {
        quest.required_rapport_npc_id.is_empty()
            || self.rapport_value(&quest.required_rapport_npc_id) >= quest.required_rapport
    }

    /// Mastery is seven clean brews of one formula. `total_brews` measures how
    /// busy somebody has been; this measures whether they can make a particular
    /// thing the same way twice.
    fn has_mastered_requirement(&self, quest: &QuestDefinition) -> bool {
        quest.required_mastered_recipe.is_empty()
            || self.recipe_mastery_brews(&quest.required_mastered_recipe) >= self.mastery_threshold
    }

    pub(super) fn quest_unlock_summary(&self, data: &GameData, quest: &QuestDefinition) -> String {
        // Name the blocking request the way the player saw it. Raw quest ids
        // used to leak straight into this line, and a chain multiplies them.
        let missing_prereqs = quest
            .prerequisite_quests
            .iter()
            .filter(|quest_id| !self.progression.completed_quests.contains(*quest_id))
            .map(|quest_id| {
                data.quest(quest_id)
                    .map(|blocking| blocking.title.clone())
                    .unwrap_or_else(|| quest_id.clone())
            })
            .collect::<Vec<_>>();
        let missing_warp = !quest.required_unlocked_warp.is_empty()
            && !self
                .progression
                .unlocked_warps
                .contains(&quest.required_unlocked_warp);
        let missing_total_brews = self.progression.total_brews < quest.minimum_total_brews;
        // Name the formula the way the bench does, not by its id.
        let missing_mastery = if self.has_mastered_requirement(quest) {
            String::new()
        } else {
            data.recipe(&quest.required_mastered_recipe)
                .map(|recipe| recipe.name.clone())
                .unwrap_or_else(|| quest.required_mastered_recipe.clone())
        };

        // Name the beat the way the journal did. A raw beat id here would be the
        // same leak the prerequisite titles above were fixed for.
        let missing_beat = if self.has_journal_requirement(quest) {
            String::new()
        } else {
            beat_title(data, &quest.required_journal_milestone)
        };

        quest_unlock_text::summary(QuestUnlockRequirements {
            missing_prereqs,
            missing_warp,
            missing_total_brews,
            minimum_total_brews: quest.minimum_total_brews,
            missing_mastery,
            missing_beat,
        })
    }
}

/// A beat's title, wherever it was authored: the narrative spine, a quest's
/// completion milestones, a recipe's discovery milestones, or an apply target.
/// Falls back to the id, which is better than an empty reason.
fn beat_title(data: &GameData, beat_id: &str) -> String {
    let spine = crate::content::narrative_text()
        .milestones
        .all()
        .into_iter()
        .find(|milestone| milestone.id == beat_id)
        .map(|milestone| milestone.title.clone());
    spine
        .or_else(|| {
            data.quests
                .iter()
                .flat_map(|quest| quest.completion_milestones.iter())
                .chain(
                    data.recipes
                        .iter()
                        .flat_map(|recipe| recipe.discovery_milestones.iter()),
                )
                .chain(
                    data.areas
                        .iter()
                        .flat_map(|area| area.apply_targets.iter())
                        .flat_map(|target| target.completion_milestones.iter()),
                )
                .find(|milestone| milestone.id == beat_id)
                .map(|milestone| milestone.title.clone())
        })
        .unwrap_or_else(|| beat_id.to_owned())
}

/// Exercise the authored mastery, standing, and journal gates independently.
pub(super) fn validate_quest_availability(data: &GameData) -> Result<(), String> {
    let confidant_request = data
        .quest("board_confidant_coldread_for_ione")
        .ok_or_else(|| "missing the archivist confidant request".to_owned())?;
    if confidant_request.required_rapport_npc_id != "ione_archivist"
        || confidant_request.required_rapport != data.config.balance.rapport.confidant
    {
        return Err("the archivist request must require confidant standing with Ione".to_owned());
    }
    let mastery_threshold = crate::alchemy::mastery_threshold(&data.config.balance.alchemy);
    for quest in &data.quests {
        let recipe_id = &quest.required_mastered_recipe;
        let beat = &quest.required_journal_milestone;
        let rapport_npc = &quest.required_rapport_npc_id;
        if recipe_id.is_empty() && beat.is_empty() && rapport_npc.is_empty() {
            continue;
        }

        let mut state = GameplayState::new(data);
        state.progression.total_brews = quest.minimum_total_brews;
        state
            .progression
            .completed_quests
            .extend(quest.prerequisite_quests.iter().cloned());
        if !quest.required_unlocked_warp.is_empty() {
            state
                .progression
                .unlocked_warps
                .insert(quest.required_unlocked_warp.clone());
        }
        if !quest.required_rapport_npc_id.is_empty() {
            state.progression.relationships.insert(
                quest.required_rapport_npc_id.clone(),
                quest.required_rapport,
            );
        }
        if !beat.is_empty() {
            state.push_journal_milestone(beat, &beat_title(data, beat), "");
        }
        if !recipe_id.is_empty() {
            let below_mastery = mastery_threshold
                .checked_sub(1)
                .ok_or_else(|| format!("{} needs a positive mastery threshold", quest.id))?;
            state
                .progression
                .recipe_mastery
                .insert(recipe_id.clone(), below_mastery);
            let recipe = data
                .recipe(recipe_id)
                .ok_or_else(|| format!("{} needs unknown recipe {recipe_id}", quest.id))?;
            if state.quest_is_available(quest)
                || !state
                    .quest_unlock_summary(data, quest)
                    .contains(&recipe.name)
            {
                return Err(format!(
                    "{} does not correctly wait for mastery of {}",
                    quest.id, recipe.name
                ));
            }
            state
                .progression
                .recipe_mastery
                .insert(recipe_id.clone(), mastery_threshold);
        }
        if !beat.is_empty() {
            let title = beat_title(data, beat);
            state
                .progression
                .journal_milestones
                .retain(|entry| entry.id != *beat);
            if title == *beat
                || state.quest_is_available(quest)
                || !state.quest_unlock_summary(data, quest).contains(&title)
            {
                return Err(format!(
                    "{} does not correctly wait for journal milestone {beat}",
                    quest.id
                ));
            }
            state.push_journal_milestone(beat, &title, "");
        }
        if !rapport_npc.is_empty() {
            let below_required = quest.required_rapport.checked_sub(1).ok_or_else(|| {
                format!(
                    "{} has no attainable standing below its requirement",
                    quest.id
                )
            })?;
            state
                .progression
                .relationships
                .insert(rapport_npc.clone(), below_required);
            if state.quest_is_available(quest) {
                return Err(format!(
                    "{} is available below its required standing with {rapport_npc}",
                    quest.id
                ));
            }
            state
                .progression
                .relationships
                .insert(rapport_npc.clone(), quest.required_rapport);
        }
        if !state.quest_is_available(quest) {
            return Err(format!(
                "{} remains unavailable after its requirements are met",
                quest.id
            ));
        }
    }
    Ok(())
}
