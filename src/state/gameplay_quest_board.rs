//! Orders board requests and applies accepted requests and deliveries.

use super::gameplay_overlay_types::BoardTab;
use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::data::{GameData, QuestDefinition};
use crate::input::{
    cancel_pressed, confirm_pressed, left_mouse_released, mouse_position_point,
    rect_contains_point, select_next_pressed, select_previous_pressed,
};
use crate::ui::ListDetailLayout;

#[path = "gameplay_quest_board_text.rs"]
mod quest_board_text;

/// One selectable line on the board: either a request to accept or a finished
/// request ready to hand in.
pub(super) struct BoardAction {
    pub(super) quest_id: String,
    pub(super) deliver: bool,
}

pub(super) struct BoardEntry<'a> {
    pub(super) quest: &'a QuestDefinition,
    pub(super) deliver: Option<bool>,
}

impl GameplayState {
    pub(super) fn handle_quest_board_inputs(&mut self, data: &GameData) {
        if cancel_pressed() {
            self.clear_overlay();
            self.runtime.status_text = quest_board_text::closed();
            return;
        }
        let layout = ListDetailLayout::with_tabs();
        let pointer = left_mouse_released().then(mouse_position_point);
        if let Some(point) = pointer {
            for (index, tab) in BoardTab::ALL.into_iter().enumerate() {
                if rect_contains_point(layout.tab(index, BoardTab::ALL.len()), point) {
                    self.ui.board_tab = tab;
                    self.ui.board_index = 0;
                    return;
                }
            }
        }
        let entries = self.board_entries(data);
        if entries.is_empty() {
            return;
        }
        self.ui.board_index = self.ui.board_index.min(entries.len() - 1);
        let mut confirm = confirm_pressed();
        if let Some(point) = pointer {
            let rows = layout.visible_rows();
            let (start, _) = paged_window(self.ui.board_index, entries.len(), rows);
            if entries.len() > rows && rect_contains_point(layout.previous, point) {
                if start > 0 {
                    self.ui.board_index = start.saturating_sub(rows);
                }
                return;
            }
            if entries.len() > rows && rect_contains_point(layout.next, point) {
                if start + rows < entries.len() {
                    self.ui.board_index = start + rows;
                }
                return;
            }
            confirm |= rect_contains_point(layout.action, point);
            for offset in 0..(entries.len() - start).min(rows) {
                if rect_contains_point(layout.row(offset), point) {
                    self.ui.board_index = start + offset;
                    return;
                }
            }
        }
        if select_previous_pressed() {
            self.ui.board_index = self.ui.board_index.saturating_sub(1);
        }
        if select_next_pressed() {
            self.ui.board_index = (self.ui.board_index + 1).min(entries.len() - 1);
        }
        if !confirm {
            return;
        }
        let selected = &entries[self.ui.board_index];
        let Some(deliver) = selected.deliver else {
            return;
        };
        if deliver {
            self.deliver_board_quest(data, &selected.quest.id);
        } else {
            self.accept_board_quest(data, &selected.quest.id);
        }
        // Accept can turn into Deliver immediately. Reopening the board
        // gives the new action a separate deliberate gesture.
        self.clear_overlay();
    }

    fn accept_board_quest(&mut self, data: &GameData, quest_id: &str) {
        self.progression.started_quests.insert(quest_id.to_owned());
        if let Some(quest) = data.quest(quest_id) {
            self.trigger_quest_accepted_feedback(quest_board_text::accepted_toast(quest));
        }
        self.runtime.status_text = self.quest_board_accept_status(data, quest_id);
    }

    /// Hand in a finished board request at the board itself. Repeatable
    /// requests return to the board after a cooldown; one-shot requests are
    /// marked complete like any other quest.
    pub(super) fn deliver_board_quest(&mut self, data: &GameData, quest_id: &str) {
        let Some(quest) = data.quest(quest_id) else {
            return;
        };
        if !self.quest_requirements_met(data, quest) {
            return;
        }
        let delivered_rank = self.spend_bottles_for_quest(data, quest, quest.required_amount);
        self.take_from_inventory(&quest.required_item_id, quest.required_amount);
        self.progression.started_quests.remove(quest_id);
        // Beating the grade the order asked for is paid for, so there is a
        // reason to send good work to the board rather than the worst thing
        // that clears the bar.
        let bonus = self.quality_bonus_coins(quest, delivered_rank);
        self.coins = self
            .coins
            .saturating_sub(quest.coin_cost)
            .saturating_add(quest.reward_coins + bonus);
        // A board order is still somebody's problem solved. Without this the
        // repeatable layer — the bulk of the long tail — earned no standing
        // with anyone, however many times it was run.
        // Beating the bar counts with the person the order serves, on the board
        // as much as face to face — the arc path has awarded this since the
        // quality pass and the board path quietly did not, so the same bottle
        // was worth more standing depending on which counter it crossed.
        let exceptional = self.delivery_was_exceptional(quest, delivered_rank);
        if !quest.rapport_npc_id.is_empty() {
            *self
                .progression
                .relationships
                .entry(quest.rapport_npc_id.clone())
                .or_insert(0) += 1 + i32::from(exceptional);
            if exceptional {
                let npc_id = quest.rapport_npc_id.clone();
                self.remark_on_exceptional_delivery(data, &npc_id);
            }
        }
        self.push_quest_completion_milestones(quest);
        if quest.repeatable {
            let cooldown = quest.repeat_cooldown_days.max(1);
            self.progression
                .board_quest_cooldowns
                .insert(quest_id.to_owned(), self.world.day_index + cooldown);
        } else {
            self.progression
                .completed_quests
                .insert(quest_id.to_owned());
        }
        self.refresh_available_nodes(data);
        self.trigger_quest_complete_feedback(quest_board_text::delivered_toast(quest));
        self.runtime.status_text = quest_board_text::delivered_status(quest);
    }

    fn quest_board_accept_status(&self, data: &GameData, quest_id: &str) -> String {
        data.quest(quest_id)
            .map(|quest| {
                quest_board_text::accepted_status(quest, &self.quest_location_hint(data, quest))
            })
            .unwrap_or_else(quest_board_text::accepted_default)
    }

    /// Ordered selectable board lines: ready hand-ins first, then requests that
    /// can be accepted.
    pub(super) fn board_actions(&self, data: &GameData) -> Vec<BoardAction> {
        let mut actions: Vec<BoardAction> = data
            .quests
            .iter()
            .filter(|quest| quest.giver_npc_id == "quest_board")
            .filter(|quest| self.progression.started_quests.contains(&quest.id))
            .filter(|quest| self.quest_requirements_met(data, quest))
            .map(|quest| BoardAction {
                quest_id: quest.id.clone(),
                deliver: true,
            })
            .collect();
        actions.extend(
            self.available_board_quests(data)
                .into_iter()
                .map(|quest_id| BoardAction {
                    quest_id,
                    deliver: false,
                }),
        );
        actions
    }

    pub(super) fn available_board_quests(&self, data: &GameData) -> Vec<String> {
        data.quests
            .iter()
            .filter(|quest| quest.giver_npc_id == "quest_board")
            .filter(|quest| !self.progression.started_quests.contains(&quest.id))
            .filter(|quest| !self.progression.completed_quests.contains(&quest.id))
            .filter(|quest| self.board_quest_off_cooldown(quest))
            .filter(|quest| self.quest_is_available(quest))
            .map(|quest| quest.id.clone())
            .collect()
    }

    /// A repeatable request stays off the board until its cooldown day arrives.
    fn board_quest_off_cooldown(&self, quest: &crate::data::QuestDefinition) -> bool {
        self.progression
            .board_quest_cooldowns
            .get(&quest.id)
            .is_none_or(|available_day| self.world.day_index >= *available_day)
    }

    pub(super) fn board_entries<'a>(&self, data: &'a GameData) -> Vec<BoardEntry<'a>> {
        if self.ui.board_tab == BoardTab::Available {
            return self
                .board_actions(data)
                .into_iter()
                .filter_map(|action| {
                    data.quest(&action.quest_id).map(|quest| BoardEntry {
                        quest,
                        deliver: Some(action.deliver),
                    })
                })
                .collect();
        }
        data.quests
            .iter()
            .filter(|quest| match self.ui.board_tab {
                BoardTab::Available => false,
                BoardTab::Active => {
                    self.progression.started_quests.contains(&quest.id)
                        && (quest.giver_npc_id != "quest_board"
                            || !self.quest_requirements_met(data, quest))
                }
                BoardTab::Locked => {
                    quest.giver_npc_id == "quest_board"
                        && !self.progression.started_quests.contains(&quest.id)
                        && !self.progression.completed_quests.contains(&quest.id)
                        && !self.quest_is_available(quest)
                }
            })
            .map(|quest| BoardEntry {
                quest,
                deliver: None,
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "gameplay_quest_board/tests.rs"]
mod tests;
