//! Presents available imbuements and the cost of the selected draft.

use super::{
    draw_action_button, draw_item_selection_card, draw_overlay_section_box, draw_panel,
    text::wrapped_lines, truncate_text_to_width, ListDetailLayout,
};
use crate::art::ArtAssets;
use crate::content::ui_copy;
use crate::view_models::rune::RuneOverlayView;
use macroquad::prelude::*;
use macroquad_toolkit::{colors::dark, ui::draw_ui_text};

pub(crate) fn draw_rune_overlay_view(view: &RuneOverlayView, art: &ArtAssets) {
    let layout = ListDetailLayout::current();
    let panel = layout.panel;
    let detail = layout.detail;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    let title = truncate_text_to_width(&view.station_name, layout.close.x - panel.x - 28.0, 22.0);
    draw_panel(panel.x, panel.y, panel.w, panel.h, &title);
    draw_action_button(layout.close, ui_copy("overlay_close"), 0.0);

    let first = layout.row(0);
    draw_ui_text(
        &view.drafts_title,
        first.x,
        first.y - 12.0,
        20.0,
        dark::TEXT_BRIGHT,
    );
    if let Some(range) = &view.range_text {
        draw_ui_text(
            range,
            first.x + first.w * 0.68,
            first.y - 12.0,
            16.0,
            dark::TEXT_DIM,
        );
        draw_action_button(layout.previous, ui_copy("overlay_inventory_previous"), 0.0);
        draw_action_button(layout.next, ui_copy("overlay_inventory_next"), 0.0);
    }
    for (index, entry) in view.entries.iter().enumerate() {
        let row = layout.row(index);
        draw_item_selection_card(
            art,
            &entry.output_item_id,
            row.x,
            row.y,
            row.w,
            row.h,
            entry.selected,
            true,
            &entry.title,
            "",
            "",
        );
    }
    draw_overlay_section_box(detail.x, detail.y, detail.w, detail.h);
    let content_x = detail.x + 12.0;
    let content_width = (detail.w - 24.0).max(1.0);
    let mut y = detail.y + 26.0;
    if let Some(entry) = view.entries.iter().find(|entry| entry.selected) {
        let title = truncate_text_to_width(&entry.title, content_width, 22.0);
        draw_ui_text(&title, content_x, y, 22.0, dark::TEXT_BRIGHT);
        y += 28.0;
        for line in wrapped_lines(&entry.cost, content_width, 17.0) {
            draw_ui_text(&line, content_x, y, 17.0, dark::TEXT_BRIGHT);
            y += 20.0;
        }
        y += 7.0;
        for line in wrapped_lines(&entry.detail, content_width, 17.0) {
            if y > detail.bottom() - 10.0 {
                break;
            }
            draw_ui_text(&line, content_x, y, 17.0, dark::TEXT_DIM);
            y += 20.0;
        }
        draw_action_button(layout.action, &view.action_label, 0.0);
    } else {
        for line in wrapped_lines(&view.empty_text, content_width, 18.0) {
            draw_ui_text(&line, content_x, y, 18.0, dark::TEXT_BRIGHT);
            y += 22.0;
        }
    }
}
