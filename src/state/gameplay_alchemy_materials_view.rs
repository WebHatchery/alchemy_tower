//! Builds material rows from inventory, variants, and slot reservations.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::alchemy_layout::AL_MAT_VISIBLE_ROWS;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::view_models::alchemy::{AlchemyMaterialRowView, AlchemyMaterialsPanelView};

impl GameplayState {
    pub(super) fn alchemy_materials_panel_view(
        &self,
        data: &GameData,
    ) -> AlchemyMaterialsPanelView {
        let sort_label = self.inventory_sort_label();
        let rows = self.alchemy_material_cards(data);
        let (start, _) = paged_window(self.alchemy.index, rows.len(), AL_MAT_VISIBLE_ROWS);
        let range_text = (rows.len() > AL_MAT_VISIBLE_ROWS).then(|| {
            crate::content::ui_format(
                "overlay_alchemy_range",
                &[
                    ("first", &(start + 1).to_string()),
                    (
                        "last",
                        &((start + AL_MAT_VISIBLE_ROWS).min(rows.len()).to_string()),
                    ),
                    ("total", &rows.len().to_string()),
                ],
            )
        });
        AlchemyMaterialsPanelView {
            title: ui_copy("overlay_materials"),
            sort_text: ui_format("overlay_sort_mode", &[("mode", sort_label)]),
            range_text,
            empty_text: self.unavailable_state_text(ui_copy("overlay_alchemy_empty_materials")),
            previous_label: ui_copy("overlay_inventory_previous"),
            next_label: ui_copy("overlay_inventory_next"),
            rows: rows
                .into_iter()
                .map(|card| {
                    let reference = self.inventory_reference_summary(data, &card.item_id);
                    let extra = ui_format(
                        "overlay_materials_meta",
                        &[
                            ("ready", &card.ready.to_string()),
                            ("reserved", &card.reserved.to_string()),
                            ("reference", &reference),
                        ],
                    );
                    AlchemyMaterialRowView {
                        item_id: card.item_id.clone(),
                        // A held wild variant is worth more in the pot and the
                        // bench spends it first, and the belt shows one stack
                        // per id — so until now nothing on screen said which
                        // stacks had one in them. The meta column is about a
                        // dozen characters wide, so the mark is a mark.
                        title: match self.best_held_variant(data, &card.item_id) {
                            Some(_) => ui_format(
                                "overlay_materials_variant_held",
                                &[("name", data.item_name(&card.item_id))],
                            ),
                            None => data.item_name(&card.item_id).to_owned(),
                        },
                        meta: self.item_card_meta_at_quality(
                            data,
                            &card.item_id,
                            card.amount,
                            &extra,
                            self.reagent_quality(data, &card.item_id),
                        ),
                        selected: card.selected,
                        enabled: card.ready > 0,
                    }
                })
                .collect(),
        }
    }
}
