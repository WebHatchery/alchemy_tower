//! Records progression and feedback from the resolved brew.

use super::GameplayState;
use crate::alchemy::{mastery_stage, resolve_brew, BrewResolution};
use crate::data::GameData;

#[path = "gameplay_brew_outcome_text.rs"]
mod outcome_text;

impl GameplayState {
    pub(super) fn update_brew_result_status(
        &mut self,
        data: &GameData,
        resolution: &BrewResolution<'_>,
        stable_brew: bool,
    ) {
        if let Some(recipe) = resolution.recipe {
            let previous_mastery = self.recipe_mastery_brews(&recipe.id);
            let mastery_improved = if stable_brew {
                let mastery = self
                    .progression
                    .recipe_mastery
                    .entry(recipe.id.clone())
                    .or_insert(0);
                *mastery += 1;
                *mastery > previous_mastery
            } else {
                false
            };
            let current_mastery_stage = mastery_stage(
                self.recipe_mastery_brews(&recipe.id),
                &data.config.balance.alchemy,
            );
            let recipe_discovered = self.progression.known_recipes.insert(recipe.id.clone());
            if recipe_discovered {
                for milestone in &recipe.discovery_milestones {
                    self.push_journal_milestone(&milestone.id, &milestone.title, &milestone.text);
                }
                self.trigger_recipe_logged_feedback(outcome_text::recipe_logged(&recipe.name));
                self.runtime.status_text = outcome_text::recipe_discovered(
                    &recipe.name,
                    resolution,
                    current_mastery_stage,
                );
            } else {
                self.runtime.status_text =
                    outcome_text::brewed(data, resolution, stable_brew, current_mastery_stage);
            }
            if mastery_improved {
                self.trigger_mastery_improved_feedback(outcome_text::mastery_improved(
                    &recipe.name,
                    current_mastery_stage,
                ));
            }
        } else {
            self.runtime.status_text = outcome_text::collapsed(data, resolution);
        }
    }
}

/// Verify that each authored first-discovery record is awarded exactly once.
pub(super) fn validate_recipe_discoveries(data: &GameData) -> Result<(), String> {
    for recipe in data
        .recipes
        .iter()
        .filter(|recipe| !recipe.discovery_milestones.is_empty())
    {
        let station = data
            .stations
            .iter()
            .find(|station| station.id == recipe.station_id)
            .ok_or_else(|| format!("{} has no brewing station", recipe.id))?;
        let selected = recipe
            .ingredients
            .iter()
            .flat_map(|entry| std::iter::repeat_n(entry.item_id.clone(), entry.amount as usize))
            .collect::<Vec<_>>();
        let mut state = GameplayState::new(data);
        if recipe
            .discovery_milestones
            .iter()
            .any(|entry| state.has_journal_milestone(&entry.id))
        {
            return Err(format!(
                "{} starts with a first-discovery record",
                recipe.id
            ));
        }
        let resolution = resolve_brew(
            data,
            station,
            &selected,
            &state.brew_ingredients(data, &selected),
            None,
            recipe.required_heat,
            recipe.required_stirs,
            &recipe.required_timing,
            0,
        );
        if resolution
            .recipe
            .is_none_or(|matched| matched.id != recipe.id)
        {
            return Err(format!(
                "{} cannot be identified from its ingredients",
                recipe.id
            ));
        }
        let stable = resolution.is_stable();
        state.update_brew_result_status(data, &resolution, stable);
        let first_count = state.progression.journal_milestones.len();
        for entry in &recipe.discovery_milestones {
            if !state.has_journal_milestone(&entry.id) {
                return Err(format!(
                    "discovering {} does not record {}",
                    recipe.id, entry.id
                ));
            }
        }
        state.update_brew_result_status(data, &resolution, stable);
        if state.progression.journal_milestones.len() != first_count {
            return Err(format!(
                "brewing {} twice recorded extra journal milestones",
                recipe.id
            ));
        }
    }
    Ok(())
}
