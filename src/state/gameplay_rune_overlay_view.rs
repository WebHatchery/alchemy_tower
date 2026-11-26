//! Builds the rune draft list and its costs from the available recipes.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::ui::ListDetailLayout;
use crate::view_models::rune::{RuneOverlayEntry, RuneOverlayView};

impl GameplayState {
    pub(super) fn rune_overlay_view(&self, data: &GameData) -> Option<RuneOverlayView> {
        let station = self.nearby_station(data)?;
        let recipes = self.available_rune_recipes(data, station);
        let total = recipes.len();
        let visible_rows = ListDetailLayout::current().visible_rows();
        let selection = self.ui.rune_index.min(total.saturating_sub(1));
        let (start, _) = paged_window(selection, total, visible_rows);
        let range_text = (total > visible_rows).then(|| {
            ui_format(
                "overlay_rune_range",
                &[
                    ("first", &(start + 1).to_string()),
                    ("last", &(start + visible_rows).min(total).to_string()),
                    ("total", &total.to_string()),
                ],
            )
        });
        let entries = recipes
            .into_iter()
            .enumerate()
            .skip(start)
            .take(visible_rows)
            .map(|(index, recipe)| RuneOverlayEntry {
                output_item_id: recipe.output_item_id.clone(),
                title: data.item_name(&recipe.output_item_id).to_owned(),
                detail: recipe.description.clone(),
                cost: ui_format(
                    "overlay_rune_cost",
                    &[
                        ("potion", data.item_name(&recipe.input_item_id)),
                        ("rune", data.item_name(&recipe.rune_item_id)),
                        (
                            "potions",
                            &self
                                .inventory
                                .get(&recipe.input_item_id)
                                .copied()
                                .unwrap_or_default()
                                .to_string(),
                        ),
                        (
                            "runes",
                            &self
                                .inventory
                                .get(&recipe.rune_item_id)
                                .copied()
                                .unwrap_or_default()
                                .to_string(),
                        ),
                    ],
                ),
                selected: index == selection,
            })
            .collect();

        Some(RuneOverlayView {
            station_name: station.name.clone(),
            drafts_title: ui_copy("overlay_rune_drafts").to_owned(),
            empty_text: self.unavailable_state_text(ui_copy("overlay_rune_empty")),
            action_label: ui_copy("overlay_rune_action").to_owned(),
            range_text,
            entries,
        })
    }
}
