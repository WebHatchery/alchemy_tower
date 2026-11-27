//! Draws the bench material list from the prepared view.

use super::GameplayState;
use crate::art::ArtAssets;
use crate::data::GameData;

impl GameplayState {
    pub(super) fn draw_alchemy_materials_panel(
        &self,
        data: &GameData,
        art: &ArtAssets,
        x: f32,
        y: f32,
    ) {
        let view = self.alchemy_materials_panel_view(data);
        crate::ui::draw_alchemy_materials_panel_view(&view, art, x, y);
    }
}
