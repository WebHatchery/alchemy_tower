//! Draws the board's request tabs, selection, and explicit transaction action.

use super::{
    draw_action_button, draw_overlay_section_box, draw_overlay_tab, draw_panel,
    draw_selection_card, text::wrapped_lines, ListDetailLayout,
};
use crate::content::ui_copy;
use crate::view_models::quest_board::{QuestBoardDetail, QuestBoardOverlayView};
use macroquad::prelude::*;
use macroquad_toolkit::{colors::dark, ui::draw_ui_text};

pub(crate) fn draw_quest_board_overlay_view(view: &QuestBoardOverlayView) {
    let layout = ListDetailLayout::with_tabs();
    let panel = layout.panel;
    let detail = layout.detail;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    draw_panel(panel.x, panel.y, panel.w, panel.h, view.title);
    draw_action_button(layout.close, ui_copy("overlay_close"), 0.0);
    for (index, (label, active)) in view.tabs.iter().copied().enumerate() {
        draw_overlay_tab(layout.tab(index, view.tabs.len()), label, active);
    }
    if let Some(range) = &view.range_text {
        draw_ui_text(range, detail.x, panel.y + 27.0, 16.0, dark::TEXT_DIM);
        draw_action_button(layout.previous, ui_copy("overlay_inventory_previous"), 0.0);
        draw_action_button(layout.next, ui_copy("overlay_inventory_next"), 0.0);
    }
    for (index, entry) in view.rows.iter().enumerate() {
        let row = layout.row(index);
        let ready = if entry.ready_to_deliver {
            ui_copy("overlay_board_ready")
        } else {
            ""
        };
        draw_selection_card(
            row.x,
            row.y,
            row.w,
            row.h,
            entry.selected,
            true,
            &entry.title,
            "",
            ready,
        );
    }
    draw_overlay_section_box(detail.x, detail.y, detail.w, detail.h);
    if let Some(selected) = &view.selected {
        draw_selected_request(selected, detail);
        if let Some(action) = selected.action {
            draw_action_button(layout.action, action, 0.0);
        }
    } else {
        draw_ui_text(
            view.empty_text,
            detail.x + 12.0,
            detail.y + 26.0,
            18.0,
            dark::TEXT_BRIGHT,
        );
    }
}

fn draw_selected_request(request: &QuestBoardDetail, detail: Rect) {
    let x = detail.x + 12.0;
    let width = (detail.w - 24.0).max(1.0);
    let mut y = detail.y + 26.0;
    for line in wrapped_lines(&request.title, width, 21.0)
        .into_iter()
        .take(2)
    {
        draw_ui_text(&line, x, y, 21.0, dark::TEXT_BRIGHT);
        y += 23.0;
    }
    for term in &request.terms {
        for line in wrapped_lines(term, width, 16.0) {
            if y > detail.bottom() - 8.0 {
                return;
            }
            draw_ui_text(&line, x, y, 16.0, dark::TEXT_BRIGHT);
            y += 18.0;
        }
    }
    y += 5.0;
    for line in wrapped_lines(&request.description, width, 16.0) {
        if y > detail.bottom() - 8.0 {
            return;
        }
        draw_ui_text(&line, x, y, 16.0, dark::TEXT_DIM);
        y += 18.0;
    }
}
