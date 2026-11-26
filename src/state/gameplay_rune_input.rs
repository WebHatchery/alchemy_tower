//! Selects rune drafts and commits an imbuement through an explicit action.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::data::{GameData, StationKind};
use crate::input::{
    cancel_pressed, confirm_pressed, interact_pressed, left_mouse_released, mouse_position_point,
    rect_contains_point, select_next_pressed, select_previous_pressed,
};
use crate::ui::ListDetailLayout;

#[path = "gameplay_rune_input_text.rs"]
mod rune_input_text;

impl GameplayState {
    pub(super) fn handle_rune_inputs(&mut self, data: &GameData) {
        let Some(station) = self.nearby_station(data) else {
            self.clear_overlay();
            return;
        };
        if station.kind != StationKind::RuneWorkshop {
            self.clear_overlay();
            return;
        }
        let recipes = self.available_rune_recipes(data, station);
        if recipes.is_empty() {
            if cancel_pressed() || interact_pressed() {
                self.clear_overlay();
            }
            return;
        }
        let mut confirm = confirm_pressed();
        self.ui.rune_index = self.ui.rune_index.min(recipes.len() - 1);
        if left_mouse_released() {
            let layout = ListDetailLayout::current();
            let rows = layout.visible_rows();
            let point = mouse_position_point();
            let (start, _) = paged_window(self.ui.rune_index, recipes.len(), rows);
            if recipes.len() > rows && rect_contains_point(layout.previous, point) {
                if start > 0 {
                    self.ui.rune_index = start.saturating_sub(rows);
                }
                return;
            }
            if recipes.len() > rows && rect_contains_point(layout.next, point) {
                if start + rows < recipes.len() {
                    self.ui.rune_index = start + rows;
                }
                return;
            }
            confirm |= rect_contains_point(layout.action, point);
            for offset in 0..(recipes.len() - start).min(rows) {
                if rect_contains_point(layout.row(offset), point) {
                    self.ui.rune_index = start + offset;
                    return;
                }
            }
        }
        if select_previous_pressed() {
            self.ui.rune_index = self.ui.rune_index.saturating_sub(1);
        }
        if select_next_pressed() {
            self.ui.rune_index = (self.ui.rune_index + 1).min(recipes.len().saturating_sub(1));
        }
        if confirm {
            let recipe = recipes[self.ui.rune_index];
            self.apply_rune_recipe(data, recipe);
            let remaining = self.available_rune_recipes(data, station);
            self.ui.rune_index = remaining
                .iter()
                .position(|entry| entry.id == recipe.id)
                .unwrap_or_else(|| self.ui.rune_index.min(remaining.len().saturating_sub(1)));
        }
        if cancel_pressed() {
            self.clear_overlay();
            self.runtime.status_text = rune_input_text::closed();
        }
    }
}
