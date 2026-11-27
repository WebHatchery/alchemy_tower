//! Evaluates exit requirements and applies travel and unlock actions.

use super::GameplayState;
use crate::data::{GameData, WarpDefinition};

#[path = "gameplay_warp_requirement_text.rs"]
mod requirement_text;

use self::requirement_text::WarpRequirementProgress;

impl GameplayState {
    pub(super) fn warp_is_unlocked(&self, warp: &WarpDefinition) -> bool {
        self.progression.unlocked_warps.contains(&warp.id)
            || (warp.required_total_brews == 0
                && warp.required_coins == 0
                && warp.required_item_id.is_empty()
                && warp.required_journal_milestone.is_empty()
                && warp.required_completed_quest.is_empty()
                && warp.required_mastered_recipe.is_empty())
    }

    /// True when the warp has no story gate, or the quest behind it is finished.
    pub(super) fn quest_requirement_met(&self, warp: &WarpDefinition) -> bool {
        warp.required_completed_quest.is_empty()
            || self
                .progression
                .completed_quests
                .contains(&warp.required_completed_quest)
    }

    pub(super) fn can_unlock_warp(&self, warp: &WarpDefinition) -> bool {
        self.progression.total_brews >= warp.required_total_brews
            && self.coins >= warp.required_coins
            && (warp.required_item_id.is_empty()
                || self
                    .inventory
                    .get(&warp.required_item_id)
                    .copied()
                    .unwrap_or_default()
                    >= warp.required_item_amount)
            && (warp.required_journal_milestone.is_empty()
                || self.has_journal_milestone(&warp.required_journal_milestone))
            && self.quest_requirement_met(warp)
            && self.mastery_requirement_met(warp)
    }

    /// True when the warp has no mastery gate, or the named recipe has reached
    /// the mastered stage.
    pub(super) fn mastery_requirement_met(&self, warp: &WarpDefinition) -> bool {
        warp.required_mastered_recipe.is_empty()
            || self.recipe_mastery_brews(&warp.required_mastered_recipe) >= self.mastery_threshold
    }

    pub(super) fn pay_warp_costs(&mut self, warp: &WarpDefinition) {
        self.coins = self.coins.saturating_sub(warp.required_coins);
        if !warp.required_item_id.is_empty() {
            self.take_from_inventory(&warp.required_item_id, warp.required_item_amount);
        }
    }

    pub(super) fn locked_warps<'a>(&self, data: &'a GameData) -> Vec<&'a WarpDefinition> {
        data.areas
            .iter()
            .flat_map(|area| area.warps.iter())
            .filter(|warp| !self.warp_is_unlocked(warp))
            .collect()
    }

    pub(super) fn next_locked_warp<'a>(&self, data: &'a GameData) -> Option<&'a WarpDefinition> {
        self.locked_warps(data)
            .into_iter()
            .min_by_key(|warp| self.warp_progress_score(warp))
    }

    pub(super) fn warp_progress_score(&self, warp: &WarpDefinition) -> u32 {
        let owned = self
            .inventory
            .get(&warp.required_item_id)
            .copied()
            .unwrap_or_default();
        let item_missing = warp.required_item_amount.saturating_sub(owned);
        let milestone_missing = u32::from(
            !warp.required_journal_milestone.is_empty()
                && !self.has_journal_milestone(&warp.required_journal_milestone),
        );
        let mastery_missing = u32::from(!self.mastery_requirement_met(warp));
        let quest_missing = u32::from(!self.quest_requirement_met(warp));

        warp.required_total_brews
            .saturating_sub(self.progression.total_brews)
            .saturating_mul(100)
            .saturating_add(warp.required_coins.saturating_sub(self.coins))
            .saturating_add(item_missing.saturating_mul(25))
            .saturating_add(milestone_missing.saturating_mul(150))
            .saturating_add(mastery_missing.saturating_mul(150))
            .saturating_add(quest_missing.saturating_mul(150))
    }

    pub(super) fn warp_requirement_summary(
        &self,
        data: &GameData,
        warp: &WarpDefinition,
    ) -> String {
        requirement_text::warp_requirement_summary(data, warp, self.warp_requirement_progress(warp))
    }

    pub(super) fn warp_lock_text(&self, data: &GameData, warp: &WarpDefinition) -> String {
        let requirement_summary = self.warp_requirement_summary(data, warp);
        requirement_text::warp_lock_text(warp, requirement_summary)
    }

    fn warp_requirement_progress(&self, warp: &WarpDefinition) -> WarpRequirementProgress {
        let owned_required_item = self
            .inventory
            .get(&warp.required_item_id)
            .copied()
            .unwrap_or_default();
        let missing_journal_milestone = !warp.required_journal_milestone.is_empty()
            && !self.has_journal_milestone(&warp.required_journal_milestone);
        let mastered_recipe_brews = if warp.required_mastered_recipe.is_empty() {
            0
        } else {
            self.recipe_mastery_brews(&warp.required_mastered_recipe)
        };

        WarpRequirementProgress::new(
            self.progression.total_brews,
            self.coins,
            owned_required_item,
            missing_journal_milestone,
            !self.quest_requirement_met(warp),
            mastered_recipe_brews,
        )
    }
}

/// Check the authored quest and recipe gates through the travel interaction.
pub(super) fn validate_warp_progression(data: &GameData) -> Result<(), String> {
    let warps = data.areas.iter().flat_map(|area| &area.warps);
    if !warps.clone().any(|warp| {
        warp.id == "containment_to_rune_workshop"
            && warp.required_mastered_recipe == "glow_potion_recipe"
    }) {
        return Err("the rune workshop must require Glow Potion mastery".to_owned());
    }
    if !warps.clone().any(|warp| {
        warp.id == "town_to_pass"
            && warp.required_completed_quest == "nightwatch_for_elric"
            && warp
                .unlock_milestones
                .iter()
                .any(|entry| entry.id == "pass_road_open")
    }) {
        return Err(
            "the Southern Pass must require Elric's quest and record its opening".to_owned(),
        );
    }

    for warp in warps.filter(|warp| {
        !warp.required_completed_quest.is_empty() || !warp.required_mastered_recipe.is_empty()
    }) {
        let mut state = GameplayState::new(data);
        state.coins = warp.required_coins;
        state.progression.total_brews = warp.required_total_brews;
        if !warp.required_item_id.is_empty() {
            state
                .inventory
                .insert(warp.required_item_id.clone(), warp.required_item_amount);
        }
        if !warp.required_journal_milestone.is_empty() {
            state.push_journal_milestone(&warp.required_journal_milestone, "", "");
        }
        if state.warp_is_unlocked(warp) {
            return Err(format!(
                "{} starts unlocked despite its progression gate",
                warp.id
            ));
        }
        let recipe = &warp.required_mastered_recipe;
        if !recipe.is_empty() {
            state
                .progression
                .recipe_mastery
                .insert(recipe.clone(), state.mastery_threshold);
        }
        let quest = &warp.required_completed_quest;
        if !quest.is_empty() {
            if state.can_unlock_warp(warp) {
                return Err(format!("{} can unlock before completing {quest}", warp.id));
            }
            state.progression.completed_quests.insert(quest.clone());
        }
        if !recipe.is_empty() {
            let below_mastery = state
                .mastery_threshold
                .checked_sub(1)
                .ok_or_else(|| format!("{} has no positive mastery threshold", warp.id))?;
            state
                .progression
                .recipe_mastery
                .insert(recipe.clone(), below_mastery);
            if state.can_unlock_warp(warp) {
                return Err(format!("{} can unlock before mastering {recipe}", warp.id));
            }
            state
                .progression
                .recipe_mastery
                .insert(recipe.clone(), state.mastery_threshold);
        }
        state.handle_warp_interaction(data, warp);
        if !state.warp_is_unlocked(warp) || state.world.current_area_id != warp.target_area {
            return Err(format!(
                "{} does not open after meeting its requirements",
                warp.id
            ));
        }
        for entry in &warp.unlock_milestones {
            if !state.has_journal_milestone(&entry.id) {
                return Err(format!("{} opens without recording {}", warp.id, entry.id));
            }
        }
    }
    Ok(())
}
