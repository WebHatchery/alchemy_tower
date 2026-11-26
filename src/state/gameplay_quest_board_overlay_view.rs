//! Presents the selected request with its costs and state.

use super::gameplay_overlay_types::BoardTab;
use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::ui::ListDetailLayout;
use crate::view_models::quest_board::{
    QuestBoardDetail, QuestBoardOverlayEntry, QuestBoardOverlayView,
};

impl GameplayState {
    pub(super) fn quest_board_overlay_view(&self, data: &GameData) -> QuestBoardOverlayView {
        let entries = self.board_entries(data);
        let total = entries.len();
        let rows_per_page = ListDetailLayout::with_tabs().visible_rows();
        let selection = self.ui.board_index.min(total.saturating_sub(1));
        let (start, _) = paged_window(selection, total, rows_per_page);
        let range_text = (total > rows_per_page).then(|| {
            ui_format(
                "overlay_board_range",
                &[
                    ("first", &(start + 1).to_string()),
                    ("last", &(start + rows_per_page).min(total).to_string()),
                    ("total", &total.to_string()),
                ],
            )
        });
        let selected = entries.get(selection).map(|entry| {
            let quest = entry.quest;
            let mut terms = vec![ui_format(
                "overlay_board_required_item",
                &[
                    ("item", data.item_name(&quest.required_item_id)),
                    ("amount", &quest.required_amount.to_string()),
                ],
            )];
            if !quest.minimum_quality_band.is_empty() {
                terms.push(ui_format(
                    "overlay_board_quality",
                    &[("quality", &quest.minimum_quality_band)],
                ));
            }
            if quest.coin_cost > 0 {
                terms.push(ui_format(
                    "overlay_board_coin_cost",
                    &[
                        ("cost", &quest.coin_cost.to_string()),
                        ("balance", &self.coins.to_string()),
                    ],
                ));
            }
            terms.push(ui_format(
                "overlay_board_reward",
                &[("coins", &quest.reward_coins.to_string())],
            ));
            if self.ui.board_tab == BoardTab::Locked {
                terms.insert(0, self.quest_unlock_summary(data, quest));
            }
            let action = entry.deliver.map(|deliver| {
                ui_copy(if deliver {
                    "overlay_board_deliver"
                } else {
                    "overlay_board_accept"
                })
            });
            QuestBoardDetail {
                title: quest.title.clone(),
                terms,
                description: quest.description.clone(),
                action,
            }
        });
        let rows = entries
            .iter()
            .enumerate()
            .skip(start)
            .take(rows_per_page)
            .map(|(index, entry)| QuestBoardOverlayEntry {
                title: entry.quest.title.clone(),
                ready_to_deliver: entry.deliver == Some(true),
                selected: index == selection,
            })
            .collect();
        let empty_key = match self.ui.board_tab {
            BoardTab::Available => "overlay_quest_none_available",
            BoardTab::Active => "overlay_board_none_active",
            BoardTab::Locked => "overlay_board_none_locked",
        };
        QuestBoardOverlayView {
            title: ui_copy("overlay_quest_board_title"),
            tabs: BoardTab::ALL.map(|tab| (ui_copy(tab.label_key()), tab == self.ui.board_tab)),
            empty_text: ui_copy(empty_key),
            range_text,
            rows,
            selected,
        }
    }
}
