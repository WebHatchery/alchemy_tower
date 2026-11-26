//! Renders the selected dialogue page and the controls to read or act on it.

use super::overlay_dialogue_layout::{
    DialogueLayout, BODY_FONT, BODY_LINE_HEIGHT, BODY_TOP, FOOTER_FONT, FOOTER_LINE_HEIGHT,
    TEXT_INSET,
};
use super::{draw_action_button, draw_panel, truncate_text_to_width};
use crate::content::{ui_copy, ui_format};
use crate::view_models::dialogue::DialogueOverlayView;
use macroquad::prelude::*;
use macroquad_toolkit::{colors::dark, ui::draw_ui_text};

pub(crate) fn draw_dialogue_overlay_view(view: &DialogueOverlayView, requested_page: usize) {
    let layout = DialogueLayout::current();
    let text = layout.text(view);
    let pages = text.page_count();
    let page = requested_page.min(pages - 1);
    let has_next = page + 1 < pages;
    let panel = layout.fit_panel(&text);

    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    let title = truncate_text_to_width(&view.title, panel.w - 32.0, 22.0);
    draw_panel(panel.x, panel.y, panel.w, panel.h, &title);
    draw_action_button(layout.close, ui_copy("overlay_close"), 0.0);

    let text_x = panel.x + TEXT_INSET;
    for (index, line) in text.page_lines(page).iter().enumerate() {
        draw_ui_text(
            line,
            text_x,
            panel.y + BODY_TOP + index as f32 * BODY_LINE_HEIGHT,
            BODY_FONT,
            dark::TEXT_BRIGHT,
        );
    }
    if !has_next && !text.footer.is_empty() {
        let footer_y =
            layout.advance.y - 13.0 - (text.footer.len() - 1) as f32 * FOOTER_LINE_HEIGHT;
        draw_line(
            text_x,
            footer_y - 18.0,
            panel.right() - TEXT_INSET,
            footer_y - 18.0,
            1.0,
            Color::from_rgba(223, 184, 111, 70),
        );
        for (index, line) in text.footer.iter().enumerate() {
            draw_ui_text(
                line,
                text_x,
                footer_y + index as f32 * FOOTER_LINE_HEIGHT,
                FOOTER_FONT,
                dark::TEXT_BRIGHT,
            );
        }
    }
    if pages > 1 {
        let page_label = ui_format(
            "overlay_page_of",
            &[
                ("page", &(page + 1).to_string()),
                ("count", &pages.to_string()),
            ],
        );
        let label_x = if page > 0 {
            layout.previous.right()
        } else {
            layout.close.right()
        } + 10.0;
        if layout.advance.x - label_x >= 60.0 {
            draw_ui_text(
                &page_label,
                label_x,
                layout.advance.y + 26.0,
                16.0,
                dark::TEXT_DIM,
            );
        }
    }
    if page > 0 {
        draw_action_button(layout.previous, ui_copy("overlay_inventory_previous"), 0.0);
    }
    let action = if has_next {
        "overlay_inventory_next"
    } else {
        "quests_dialogue_continue"
    };
    draw_action_button(layout.advance, ui_copy(action), 0.0);
}
