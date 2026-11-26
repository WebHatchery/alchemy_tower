//! Handles archive browsing and explicit reconstruction and item operations.

use super::gameplay_overlay_types::ARCHIVE_TABS;
use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::archive_layout::{archive_panel_rect, archive_tab_rect_at};
use crate::content::{narrative_text, ui_copy};
use crate::data::GameData;
use crate::input::{
    archive_filter_pressed, cancel_pressed, confirm_pressed, left_mouse_released,
    mouse_position_point, rect_contains_point, select_next_pressed, select_previous_pressed,
    switch_next_pressed, switch_previous_pressed,
};

#[path = "gameplay_archive_input_text.rs"]
mod archive_input_text;

impl GameplayState {
    pub(super) fn handle_archive_inputs(&mut self, data: &GameData) {
        if left_mouse_released() {
            let point = mouse_position_point();
            let panel = archive_panel_rect();
            for index in 0..ARCHIVE_TABS.len() {
                if rect_contains_point(archive_tab_rect_at(panel.x, panel.y, index), point) {
                    self.ui.archive_tab = index;
                    self.ui.archive_index = 0;
                    return;
                }
            }
            if self.archive_action_label(data).is_some()
                && rect_contains_point(crate::ui::overlay_primary_action_rect(), point)
            {
                self.confirm_archive_selection(data);
                return;
            }
            if self.archive_tab_id() == "experiments"
                && rect_contains_point(crate::ui::archive_filter_rect(), point)
            {
                self.cycle_archive_experiment_filter();
                return;
            }
            let selection_len = self.archive_selection_len(data);
            if selection_len > 0 {
                if selection_len > super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS
                    && rect_contains_point(crate::ui::archive_previous_rect(), point)
                {
                    let selected = self.archive_selected_index(selection_len);
                    let (start, _) = paged_window(
                        selected,
                        selection_len,
                        super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS,
                    );
                    self.ui.archive_index =
                        start.saturating_sub(super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS);
                    return;
                }
                if selection_len > super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS
                    && rect_contains_point(crate::ui::archive_next_rect(), point)
                {
                    let selected = self.archive_selected_index(selection_len);
                    let (start, _) = paged_window(
                        selected,
                        selection_len,
                        super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS,
                    );
                    self.ui.archive_index = (start
                        + super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS)
                        .min(selection_len.saturating_sub(1));
                    return;
                }
                let selected = self.archive_selected_index(selection_len);
                let (start, _) = paged_window(
                    selected,
                    selection_len,
                    super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS,
                );
                for offset in 0..selection_len
                    .saturating_sub(start)
                    .min(super::gameplay_overlay_window::ARCHIVE_PAGE_ROWS)
                {
                    if !rect_contains_point(crate::ui::archive_list_entry_rect(offset), point) {
                        continue;
                    }
                    self.ui.archive_index = start + offset;
                    return;
                }
            }
        }
        if switch_previous_pressed() {
            self.ui.archive_tab = self.ui.archive_tab.saturating_sub(1);
            self.ui.archive_index = 0;
        }
        if switch_next_pressed() {
            self.ui.archive_tab =
                (self.ui.archive_tab + 1).min(ARCHIVE_TABS.len().saturating_sub(1));
            self.ui.archive_index = 0;
        }

        let selection_len = self.archive_selection_len(data);
        if selection_len > 0 {
            if select_previous_pressed() {
                self.ui.archive_index = self.ui.archive_index.saturating_sub(1);
            }
            if select_next_pressed() {
                self.ui.archive_index =
                    (self.ui.archive_index + 1).min(selection_len.saturating_sub(1));
            }
        } else {
            self.ui.archive_index = 0;
        }

        if ARCHIVE_TABS[self.ui.archive_tab] == "experiments" && archive_filter_pressed() {
            self.cycle_archive_experiment_filter();
        }

        if confirm_pressed() {
            self.confirm_archive_selection(data);
        }
        if cancel_pressed() {
            self.clear_overlay();
            self.runtime.status_text = archive_input_text::closed();
        }
    }

    pub(super) fn archive_action_label(&self, data: &GameData) -> Option<&'static str> {
        let key = match self.archive_tab_id() {
            "timeline"
                if !self
                    .has_journal_milestone(&narrative_text().milestones.archive_revelation.id) =>
            {
                "overlay_archive_reconstruct_action"
            }
            "disassembly" if !self.available_disassembly_recipes(data).is_empty() => {
                "overlay_archive_disassemble_action"
            }
            "duplication" if !self.duplication_candidates(data).is_empty() => {
                "overlay_archive_duplicate_action"
            }
            _ => return None,
        };
        Some(ui_copy(key))
    }

    fn confirm_archive_selection(&mut self, data: &GameData) {
        match ARCHIVE_TABS[self.ui.archive_tab] {
            "timeline" => self.handle_archive_timeline_submit(data),
            "disassembly" => {
                let recipes = self.available_disassembly_recipes(data);
                if let Some(recipe) = recipes
                    .get(self.archive_selected_index(recipes.len()))
                    .copied()
                {
                    self.disassemble_recipe(data, recipe);
                    let remaining = self.available_disassembly_recipes(data);
                    self.ui.archive_index = remaining
                        .iter()
                        .position(|entry| entry.id == recipe.id)
                        .unwrap_or_else(|| self.archive_selected_index(remaining.len()));
                }
            }
            "duplication" => {
                let items = self.duplication_candidates(data);
                if let Some(item_id) = items.get(self.archive_selected_index(items.len())) {
                    self.duplicate_item(data, item_id);
                    let remaining = self.duplication_candidates(data);
                    self.ui.archive_index = remaining
                        .iter()
                        .position(|id| id == item_id)
                        .unwrap_or_else(|| self.archive_selected_index(remaining.len()));
                }
            }
            _ => {}
        }
    }

    fn handle_archive_timeline_submit(&mut self, data: &GameData) {
        let milestone = &narrative_text().milestones.archive_revelation;
        if self.has_journal_milestone(&milestone.id) {
            return;
        }
        if self.can_reconstruct_archive(data) {
            self.push_journal_milestone(&milestone.id, &milestone.title, &milestone.text);
            self.trigger_archive_reconstruction_feedback(
                archive_input_text::timeline_restored_toast(),
            );
            self.runtime.status_text = archive_input_text::timeline_complete();
        } else {
            self.runtime.status_text = archive_input_text::timeline_incomplete();
        }
    }
}
