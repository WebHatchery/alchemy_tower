//! Dispatches potion controls to gameplay actions.

use super::GameplayState;
use crate::data::GameData;
use crate::input::{
    hud_mouse_position_point, left_mouse_released, mouse_position_point, quick_potion_pressed,
    rect_contains_point,
};
use crate::view_models::hud::HOTBAR_SLOT_COUNT;

impl GameplayState {
    pub(super) fn handle_potion_inputs(&mut self, data: &GameData) -> bool {
        let potions = self.quick_potions(data);
        let visible_count = potions.len().min(HOTBAR_SLOT_COUNT);
        let pointer = left_mouse_released().then(|| {
            if crate::ui_scale::uses_short_landscape_hud() {
                mouse_position_point()
            } else {
                hud_mouse_position_point()
            }
        });
        for (index, item_id) in potions.iter().take(visible_count).enumerate() {
            if quick_potion_pressed(index)
                || pointer.is_some_and(|point| {
                    rect_contains_point(
                        crate::ui::hud_potion_slot_rect(index, visible_count),
                        point,
                    )
                })
            {
                self.consume_potion(data, item_id);
                return true;
            }
        }
        false
    }
}
