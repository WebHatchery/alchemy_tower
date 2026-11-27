//! Which opening hint to show next, and whether it has been shown before.
//!
//! Every one of these was invisible until the event banners were fixed, so this
//! is the first pass in which anybody could read them in the game. Two things
//! were wrong the moment they could be: the shown-flags lived in runtime state,
//! which is rebuilt on load, so the crow's introduction played again every time
//! a save was opened; and three hints named keys as literals — "Press J", "with
//! E" — while `input_bindings.json` owns those keys and the rest of the HUD
//! reads them from it.

use super::GameplayState;
use crate::content::ui_copy;
use crate::data::GameData;

pub(super) enum TutorialHintTone {
    Note,
    Goal,
    Success,
    Item,
}

/// One hint: the copy key that names it and the tone it is raised in. Keeping
/// them in a list rather than a ladder of `if`s is what lets a guard walk every
/// one of them.
struct TutorialHint {
    key: &'static str,
    tone: TutorialHintTone,
}

impl GameplayState {
    pub(super) fn take_next_tutorial_hint(
        &mut self,
        data: &GameData,
    ) -> Option<(String, TutorialHintTone)> {
        let hint = self.next_tutorial_hint(data)?;
        self.progression
            .shown_tutorial_hints
            .insert(hint.key.to_owned());
        Some((ui_copy(hint.key).to_owned(), hint.tone))
    }

    /// The next hint whose moment has come and which has not been shown.
    fn next_tutorial_hint(&self, data: &GameData) -> Option<TutorialHint> {
        let near_alchemy = self.tutorial_near_alchemy_station(data);
        let near_quest_npc = self.tutorial_near_quest_npc(data);
        let nearby_available_node = self.tutorial_near_available_gather_node(data);
        let unlockable_warp_here = self.tutorial_unlockable_warp_here(data);
        let has_quick_potions = !self.quick_potions(data).is_empty();
        let helped_mira = self
            .progression
            .completed_quests
            .contains("healing_for_mira");

        [
            (TUTORIAL_CROW_INTRO, TutorialHintTone::Note, true),
            (TUTORIAL_SAVE, TutorialHintTone::Note, true),
            (TUTORIAL_JOURNAL, TutorialHintTone::Goal, true),
            (
                TUTORIAL_ALCHEMY_OPEN,
                TutorialHintTone::Success,
                near_alchemy,
            ),
            (
                TUTORIAL_BREW_GOAL,
                TutorialHintTone::Goal,
                self.progression.total_brews == 0 && near_alchemy,
            ),
            (TUTORIAL_POTIONS, TutorialHintTone::Item, has_quick_potions),
            (
                TUTORIAL_GATHER,
                TutorialHintTone::Success,
                self.progression.herb_memories.is_empty() && nearby_available_node,
            ),
            (
                TUTORIAL_MIRA_DELIVERY,
                TutorialHintTone::Success,
                self.progression.total_brews > 0 && !helped_mira,
            ),
            (
                TUTORIAL_ROWAN_GOAL,
                TutorialHintTone::Goal,
                helped_mira && !self.progression.completed_quests.contains("glow_for_rowan"),
            ),
            (
                TUTORIAL_QUEST,
                TutorialHintTone::Goal,
                self.progression.started_quests.is_empty()
                    && self.progression.completed_quests.is_empty()
                    && (near_quest_npc || !self.available_board_quests(data).is_empty()),
            ),
            (
                TUTORIAL_DELIVERY_READY,
                TutorialHintTone::Success,
                self.tutorial_delivery_ready(data),
            ),
            (
                TUTORIAL_ROUTE_READY,
                TutorialHintTone::Note,
                unlockable_warp_here,
            ),
        ]
        .into_iter()
        .find(|(key, _, due)| *due && !self.progression.shown_tutorial_hints.contains(*key))
        .map(|(key, tone, _)| TutorialHint { key, tone })
    }
}

pub(super) const TUTORIAL_CROW_INTRO: &str = "tutorial_crow_intro";
pub(super) const TUTORIAL_SAVE: &str = "tutorial_save";
pub(super) const TUTORIAL_JOURNAL: &str = "tutorial_journal";
pub(super) const TUTORIAL_ALCHEMY_OPEN: &str = "tutorial_alchemy_open";
pub(super) const TUTORIAL_BREW_GOAL: &str = "tutorial_brew_goal";
pub(super) const TUTORIAL_POTIONS: &str = "tutorial_potions";
pub(super) const TUTORIAL_GATHER: &str = "tutorial_gather";
pub(super) const TUTORIAL_MIRA_DELIVERY: &str = "tutorial_mira_delivery";
pub(super) const TUTORIAL_ROWAN_GOAL: &str = "tutorial_rowan_goal";
pub(super) const TUTORIAL_QUEST: &str = "tutorial_quest";
pub(super) const TUTORIAL_DELIVERY_READY: &str = "tutorial_delivery_ready";
pub(super) const TUTORIAL_ROUTE_READY: &str = "tutorial_route_ready";

/// Keys used by the opening tutorial.
const TUTORIAL_HINT_KEYS: [&str; 12] = [
    TUTORIAL_CROW_INTRO,
    TUTORIAL_SAVE,
    TUTORIAL_JOURNAL,
    TUTORIAL_ALCHEMY_OPEN,
    TUTORIAL_BREW_GOAL,
    TUTORIAL_POTIONS,
    TUTORIAL_GATHER,
    TUTORIAL_MIRA_DELIVERY,
    TUTORIAL_ROWAN_GOAL,
    TUTORIAL_QUEST,
    TUTORIAL_DELIVERY_READY,
    TUTORIAL_ROUTE_READY,
];

/// Tutorial hints are displayed directly, so every key needs complete copy.
pub(crate) fn validate_tutorial_hint_copy(
    copy: &std::collections::HashMap<String, String>,
) -> Result<(), String> {
    for key in TUTORIAL_HINT_KEYS {
        let text = copy.get(key).map(String::as_str).unwrap_or_default();
        if text.trim().is_empty() || text.contains(['{', '}']) {
            return Err(format!(
                "tutorial hint {key} needs complete text without placeholders"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "gameplay_tutorial_hint_selection/tests.rs"]
mod tests;
