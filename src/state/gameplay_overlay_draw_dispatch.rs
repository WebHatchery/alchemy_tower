use super::gameplay_overlay_types::OverlayScreen;
use super::GameplayState;
use crate::art::ArtAssets;
use crate::data::{AreaDefinition, GameData};
use macroquad::prelude::*;

impl GameplayState {
    pub(super) fn draw_overlay_or_prompt(
        &self,
        area: &AreaDefinition,
        data: &GameData,
        art: &ArtAssets,
    ) {
        let Some(overlay) = self.overlay() else {
            self.draw_prompt(area, data);
            return;
        };

        let is_shop = matches!(overlay, OverlayScreen::Shop);
        // Dim the letterbox margins around the scaled overlay so the bare world
        // does not show brightly beside it on small windows.
        if !is_shop && crate::ui_scale::is_scaling() {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::from_rgba(0, 0, 0, 150),
            );
        }

        let scaled = !is_shop && crate::ui_scale::begin_ui_camera();
        crate::ui_scale::set_overlay_mouse(!is_shop);
        match overlay {
            OverlayScreen::Dialogue(_) => self.draw_dialogue_overlay(data),
            OverlayScreen::Shop => self.draw_shop_overlay(data, art),
            OverlayScreen::Rune => self.draw_rune_overlay(data, art),
            OverlayScreen::Archive => self.draw_archive_overlay(data),
            OverlayScreen::Ending => self.draw_ending_overlay(),
            OverlayScreen::QuestBoard => self.draw_quest_board_overlay(data),
            OverlayScreen::Journal => self.draw_field_journal(data, art),
            OverlayScreen::Alchemy => self.draw_alchemy_overlay(data, art),
            OverlayScreen::Inventory => self.draw_inventory_overlay(data, art),
        }
        if !matches!(overlay, OverlayScreen::Alchemy | OverlayScreen::Shop) {
            crate::ui::draw_overlay_close_control();
        }
        crate::ui_scale::set_overlay_mouse(false);
        crate::ui_scale::end_ui_camera(scaled);
    }
}
