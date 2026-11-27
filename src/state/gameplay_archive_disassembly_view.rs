//! Builds the archive view of formulas available for disassembly.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::view_models::archive::{ArchiveDisassemblyRecipeEntry, ArchiveDisassemblySectionView};

impl GameplayState {
    pub(super) fn archive_disassembly_section_view(
        &self,
        data: &GameData,
        rows_per_page: usize,
    ) -> ArchiveDisassemblySectionView {
        let recipes = self.available_disassembly_recipes(data);
        if recipes.is_empty() {
            return ArchiveDisassemblySectionView {
                title: ui_copy("overlay_disassembly").to_string(),
                selected_inputs_title: ui_copy("overlay_recovered_inputs").to_string(),
                help_text: disassembly_help_text(),
                page_text: None,
                empty_text: self
                    .unavailable_state_text(ui_copy("overlay_archive_empty_disassembly")),
                entries: Vec::new(),
                selected_inputs: Vec::new(),
            };
        }

        let selected_index = self.archive_selected_index(recipes.len());
        let (page_start, page_text) = paged_window(selected_index, recipes.len(), rows_per_page);
        let entries = recipes
            .iter()
            .skip(page_start)
            .take(rows_per_page)
            .enumerate()
            .map(|(index, recipe)| ArchiveDisassemblyRecipeEntry {
                title: data.item_name(&recipe.output_item_id).to_owned(),
                detail: recipe.name.clone(),
                meta: ui_format(
                    "overlay_archive_owned",
                    &[(
                        "count",
                        &self
                            .inventory
                            .get(&recipe.output_item_id)
                            .copied()
                            .unwrap_or_default()
                            .to_string(),
                    )],
                ),
                selected: page_start + index == selected_index,
            })
            .collect();

        // What comes back, not what the recipe was written with. A batch recipe
        // returns one bottle's share, so listing the authored amounts here
        // advertised more than the console hands over.
        let selected = recipes[selected_index];
        let selected_inputs = selected
            .ingredients
            .iter()
            .map(|ingredient| {
                (
                    ingredient,
                    super::gameplay_disassembly::salvage_share(selected, ingredient.amount),
                )
            })
            .filter(|(_, share)| *share > 0)
            .map(|(ingredient, share)| {
                ui_format(
                    "overlay_input_amount",
                    &[
                        ("item", data.item_name(&ingredient.item_id)),
                        ("amount", &share.to_string()),
                    ],
                )
            })
            .collect();

        ArchiveDisassemblySectionView {
            title: ui_copy("overlay_disassembly").to_string(),
            selected_inputs_title: ui_copy("overlay_recovered_inputs").to_string(),
            help_text: disassembly_help_text(),
            page_text,
            empty_text: String::new(),
            entries,
            selected_inputs,
        }
    }
}

fn disassembly_help_text() -> String {
    ui_copy("overlay_archive_disassembly_help").to_owned()
}
