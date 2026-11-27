//! Draws the NPC dialogue panel and its available actions.

use super::GameplayState;
use crate::data::GameData;

impl GameplayState {
    pub(super) fn draw_dialogue_overlay(&self, data: &GameData) {
        if let Some(view) = self.dialogue_overlay_view(data) {
            crate::ui::draw_dialogue_overlay_view(&view, self.ui.dialogue_page);
        }
    }
}
