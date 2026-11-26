//! Handles archive browsing and explicit reconstruction and item operations.

use super::gameplay_overlay_types::ARCHIVE_TABS;
use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{narrative_text, ui_copy};
use crate::data::GameData;
use crate::input::{
    archive_filter_pressed, cancel_pressed, confirm_pressed, left_mouse_released,
    mouse_position_point, rect_contains_point, select_next_pressed, select_previous_pressed,
    switch_next_pressed, switch_previous_pressed,
};

use crate::ui::{archive_controls, ListDetailLayout};

#[path = "gameplay_archive_input_text.rs"]
mod archive_input_text;

impl GameplayState {
    pub(super) fn handle_archive_inputs(&mut self, data: &GameData) {
        if left_mouse_released() && self.handle_archive_click(data, mouse_position_point()) {
            return;
        }
        if switch_previous_pressed() {
            self.select_archive_tab(self.ui.archive_tab.saturating_sub(1));
        }
        if switch_next_pressed() {
            self.select_archive_tab((self.ui.archive_tab + 1).min(ARCHIVE_TABS.len() - 1));
        }

        let total = self.archive_selection_len(data);
        let selected = self.archive_selected_index(total);
        if select_previous_pressed() {
            self.select_archive_row(selected.saturating_sub(1));
        }
        if select_next_pressed() {
            self.select_archive_row((selected + 1).min(total.saturating_sub(1)));
        }
        if self.archive_tab_id() == "experiments" && archive_filter_pressed() {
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

    fn handle_archive_click(&mut self, data: &GameData, point: [f32; 2]) -> bool {
        let layout = ListDetailLayout::with_tabs();
        let rows = layout.visible_rows();
        if let Some(index) = (0..ARCHIVE_TABS.len())
            .find(|&index| rect_contains_point(layout.tab(index, ARCHIVE_TABS.len()), point))
        {
            self.select_archive_tab(index);
            return true;
        }
        if rect_contains_point(layout.action, point) {
            let view = self.archive_overlay_view(data, rows);
            let controls = archive_controls(&layout, &view.section);
            if controls
                .details
                .is_some_and(|rect| rect_contains_point(rect, point))
            {
                let page = self.ui.archive_detail_page.min(controls.detail_pages - 1);
                self.ui.archive_detail_page = (page + 1) % controls.detail_pages;
            } else if view.action.is_some() && rect_contains_point(controls.action, point) {
                if self.archive_tab_id() == "experiments" {
                    self.cycle_archive_experiment_filter();
                } else {
                    self.confirm_archive_selection(data);
                }
            }
            return true;
        }

        let total = self.archive_selection_len(data);
        let selected = self.archive_selected_index(total);
        let (start, _) = paged_window(selected, total, rows);
        if total > rows && rect_contains_point(layout.previous, point) {
            if start > 0 {
                self.select_archive_row(start.saturating_sub(rows));
            }
            return true;
        }
        if total > rows && rect_contains_point(layout.next, point) {
            if start + rows < total {
                self.select_archive_row(start + rows);
            }
            return true;
        }
        if let Some(offset) = (0..total.saturating_sub(start).min(rows))
            .find(|&offset| rect_contains_point(layout.row(offset), point))
        {
            self.select_archive_row(start + offset);
            return true;
        }
        false
    }

    fn select_archive_tab(&mut self, tab: usize) {
        self.ui.archive_tab = tab;
        self.ui.archive_index = 0;
        self.ui.archive_detail_page = 0;
    }

    fn select_archive_row(&mut self, index: usize) {
        if index != self.ui.archive_index {
            self.ui.archive_index = index;
            self.ui.archive_detail_page = 0;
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
        self.ui.archive_detail_page = 0;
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
