//! Presents the stock list and selected trade using the same bounds as input.

use super::{
    draw_action_button, draw_item_selection_card, draw_overlay_section_box, draw_overlay_tab,
    draw_panel, text::wrapped_lines, truncate_text_to_width, ShopLayout,
};
use crate::art::ArtAssets;
use crate::content::ui_copy;
use crate::view_models::shop::ShopOverlayView;
use macroquad::prelude::*;
use macroquad_toolkit::{colors::dark, ui::draw_ui_text};

pub(crate) fn draw_shop_overlay_view(view: &ShopOverlayView, art: &ArtAssets) {
    let layout = ShopLayout::current();
    let panel = layout.panel;
    let balance_x = layout.detail.x.min(layout.close.x - 120.0);
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    draw_panel(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        &truncate_text_to_width(&view.station_name, balance_x - panel.x - 28.0, 22.0),
    );
    draw_ui_text(
        &truncate_text_to_width(&view.balance, layout.close.x - balance_x - 8.0, 20.0),
        balance_x,
        panel.y + 27.0,
        20.0,
        dark::TEXT_BRIGHT,
    );
    draw_action_button(layout.close, ui_copy("overlay_close"), 0.0);
    draw_overlay_tab(layout.buy_tab, &view.buy_tab_label, view.buy_tab_active);
    draw_overlay_tab(layout.sell_tab, &view.sell_tab_label, !view.buy_tab_active);
    if let Some(sort) = &view.sort_text {
        draw_action_button(layout.sort, sort, 0.0);
    }

    if let Some(range) = &view.range_text {
        let x = layout.sell_tab.right() + 8.0;
        let width = layout.entry(0).right() - x;
        if width >= 72.0 {
            draw_ui_text(
                &truncate_text_to_width(range, width, 16.0),
                x,
                layout.sell_tab.y + 25.0,
                16.0,
                dark::TEXT_BRIGHT,
            );
        }
        draw_action_button(layout.previous, view.previous_label, 0.0);
        draw_action_button(layout.next, view.next_label, 0.0);
    }

    for (index, entry) in view.entries.iter().enumerate() {
        let row = layout.entry(index);
        draw_item_selection_card(
            art,
            &entry.item_id,
            row.x,
            row.y,
            row.w,
            row.h,
            entry.selected,
            entry.enabled,
            &entry.title,
            "",
            "",
        );
    }
    draw_shop_detail(view, &layout);
}

fn draw_shop_detail(view: &ShopOverlayView, layout: &ShopLayout) {
    let detail = layout.detail;
    draw_overlay_section_box(detail.x, detail.y, detail.w, detail.h);
    let x = detail.x + 12.0;
    let width = (detail.w - 24.0).max(1.0);
    let mut y = detail.y + 26.0;
    let mut line_block = |text: &str, font_size: f32, max_lines: usize, color: Color| {
        for line in wrapped_lines(text, width, font_size)
            .into_iter()
            .take(max_lines)
        {
            draw_ui_text(&line, x, y, font_size, color);
            y += font_size + 3.0;
        }
        y += 5.0;
    };

    if let Some(entry) = view.entries.iter().find(|entry| entry.selected) {
        let title = truncate_text_to_width(&entry.title, width, 22.0);
        line_block(&title, 22.0, 1, dark::TEXT_BRIGHT);
        line_block(&entry.meta, 18.0, 2, dark::TEXT_BRIGHT);
        if let Some(note) = &view.selected_note {
            line_block(note, 16.0, 3, dark::TEXT_BRIGHT);
        }
        let lines_left = (((detail.bottom() - y - 8.0) / 19.0).floor() + 1.0).max(0.0) as usize;
        for line in wrapped_lines(&entry.detail, width, 16.0)
            .into_iter()
            .take(lines_left)
        {
            draw_ui_text(&line, x, y, 16.0, dark::TEXT_DIM);
            y += 19.0;
        }
        draw_action_button(layout.action, &view.action_label, 0.0);
    } else {
        line_block(&view.empty_text, 18.0, 4, dark::TEXT_BRIGHT);
    }
}
