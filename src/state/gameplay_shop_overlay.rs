//! Builds the shop view from stock and inventory.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::ui::ShopLayout;
use crate::view_models::shop::{ShopOverlayEntry, ShopOverlayView};

struct ShopEntryDraft {
    item_id: String,
    price: u32,
    enabled: bool,
    safe_to_sell: bool,
}

impl GameplayState {
    pub(super) fn shop_overlay_view(&self, data: &GameData) -> Option<ShopOverlayView> {
        let station = self.nearby_station(data)?;
        let buying = self.shop_buy_tab_active();
        let drafts = if buying {
            station
                .stock
                .iter()
                .map(|stock| ShopEntryDraft {
                    item_id: stock.item_id.clone(),
                    price: stock.price,
                    enabled: self.coins >= stock.price,
                    safe_to_sell: false,
                })
                .collect::<Vec<_>>()
        } else {
            self.sell_candidates(data)
                .into_iter()
                .map(|item_id| {
                    let price = self.sell_price(data, &item_id);
                    let amount = self.inventory.get(&item_id).copied().unwrap_or_default();
                    let safe_to_sell = self.sell_is_safe(data, &item_id);
                    ShopEntryDraft {
                        item_id,
                        price,
                        enabled: amount > 0,
                        safe_to_sell,
                    }
                })
                .collect::<Vec<_>>()
        };
        let selected_note = self.selected_shop_entry(&drafts).and_then(|draft| {
            if !buying {
                Some(
                    ui_copy(if draft.safe_to_sell {
                        "overlay_safe_sell"
                    } else {
                        "overlay_keep_stock"
                    })
                    .to_owned(),
                )
            } else if !draft.enabled {
                Some(ui_format(
                    "inventory_not_enough_coins",
                    &[("item", data.item_name(&draft.item_id))],
                ))
            } else {
                None
            }
        });
        let total = drafts.len();
        let visible_rows = ShopLayout::current().visible_rows();
        let (start, _) = paged_window(self.ui.shop_index, total, visible_rows);
        let range_text = (total > visible_rows).then(|| {
            ui_format(
                "overlay_shop_range",
                &[
                    ("first", &(start + 1).to_string()),
                    ("last", &((start + visible_rows).min(total).to_string())),
                    ("total", &total.to_string()),
                ],
            )
        });
        let entries = drafts
            .into_iter()
            .enumerate()
            .skip(start)
            .take(visible_rows)
            .map(|(index, draft)| {
                let amount = self
                    .inventory
                    .get(&draft.item_id)
                    .copied()
                    .unwrap_or_default();
                let detail = self.inventory_reference_summary(data, &draft.item_id);
                let price = draft.price.to_string();
                let meta = if buying {
                    ui_format(
                        "overlay_shop_buy_meta",
                        &[("amount", &amount.to_string()), ("price", &price)],
                    )
                } else if draft.safe_to_sell {
                    ui_format(
                        "overlay_shop_sell_meta_safe",
                        &[("amount", &amount.to_string()), ("price", &price)],
                    )
                } else {
                    ui_format(
                        "overlay_shop_sell_meta",
                        &[("amount", &amount.to_string()), ("price", &price)],
                    )
                };
                let item_facts = self.item_facts_text(data, &draft.item_id, amount);
                ShopOverlayEntry {
                    item_id: draft.item_id.clone(),
                    title: data.item_name(&draft.item_id).to_owned(),
                    detail: if detail.is_empty() {
                        item_facts
                    } else {
                        format!("{item_facts} · {detail}")
                    },
                    meta,
                    enabled: draft.enabled,
                    selected: self.shop_item_selected(index),
                }
            })
            .collect();

        Some(ShopOverlayView {
            station_name: station.name.clone(),
            balance: ui_format(
                "overlay_shop_balance",
                &[("coins", &self.coins.to_string())],
            ),
            buy_tab_label: ui_copy("overlay_shop_buy_tab").to_owned(),
            sell_tab_label: ui_copy("overlay_shop_sell_tab").to_owned(),
            buy_tab_active: buying,
            sort_text: (!buying).then(|| {
                ui_format(
                    "overlay_sort_mode",
                    &[("mode", self.inventory_sort_label())],
                )
            }),
            range_text,
            empty_text: if buying {
                self.unavailable_state_text(ui_copy("overlay_shop_empty_buy"))
            } else {
                self.unavailable_state_text(ui_copy("overlay_shop_empty_sell"))
            },
            selected_note,
            action_label: ui_copy(if buying {
                "overlay_shop_buy_action"
            } else {
                "overlay_shop_sell_action"
            })
            .to_owned(),
            previous_label: ui_copy("overlay_inventory_previous"),
            next_label: ui_copy("overlay_inventory_next"),
            entries,
        })
    }
}
