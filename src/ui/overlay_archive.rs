//! Draws the archive's lists and paginated records in window coordinates.

use super::{
    draw_action_button, draw_overlay_section_box, draw_overlay_tab, draw_panel,
    draw_selection_card, text::wrapped_lines, truncate_text_to_width, ListDetailLayout,
};
use crate::content::{ui_copy, ui_format};
use crate::view_models::archive::{ArchiveOverlayView, ArchiveSection};
use macroquad::prelude::*;
use macroquad_toolkit::{colors::dark, ui::draw_ui_text};

const INSET: f32 = 12.0;
const DETAILS_TOP: f32 = 25.0;
const TITLE_FONT: f32 = 21.0;
const BODY_FONT: f32 = 16.0;
const LINE_HEIGHT: f32 = 18.0;

pub(crate) struct ArchiveControls {
    pub(crate) action: Rect,
    pub(crate) details: Option<Rect>,
    pub(crate) detail_pages: usize,
}

pub(crate) fn archive_controls(
    layout: &ListDetailLayout,
    section: &ArchiveSection,
) -> ArchiveControls {
    let text = ArchiveText::new(section, layout.detail);
    ArchiveControls::for_pages(layout.action, text.page_count())
}

impl ArchiveControls {
    fn for_pages(mut action: Rect, detail_pages: usize) -> Self {
        let details = (detail_pages > 1).then(|| {
            let width = (action.w * 0.44).min(148.0);
            let detail_button = Rect::new(action.right() - width, action.y, width, action.h);
            action.w -= width + 8.0;
            detail_button
        });
        Self {
            action,
            details,
            detail_pages,
        }
    }
}

pub(crate) fn draw_archive_overlay_view(view: &ArchiveOverlayView, detail_page: usize) {
    let layout = ListDetailLayout::with_tabs();
    let panel = layout.panel;
    let section = &view.section;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    draw_panel(panel.x, panel.y, panel.w, panel.h, view.title);
    draw_action_button(layout.close, ui_copy("overlay_close"), 0.0);
    for (index, label) in view.tabs.iter().enumerate() {
        draw_overlay_tab(
            layout.tab(index, view.tabs.len()),
            label,
            index == view.selected_tab,
        );
    }

    let title_text = match &section.page_text {
        Some(page) => format!("{} · {page}", section.title),
        None => section.title.clone(),
    };
    let title_width = layout.close.x - layout.detail.x - 10.0;
    draw_ui_text(
        &truncate_text_to_width(&title_text, title_width.max(1.0), 16.0),
        layout.detail.x,
        panel.y + 27.0,
        16.0,
        dark::TEXT_DIM,
    );
    if section.page_text.is_some() {
        draw_action_button(layout.previous, ui_copy("overlay_inventory_previous"), 0.0);
        draw_action_button(layout.next, ui_copy("overlay_inventory_next"), 0.0);
    }
    for (index, row) in section.rows.iter().enumerate() {
        let rect = layout.row(index);
        draw_selection_card(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            row.selected,
            row.enabled,
            &row.title,
            "",
            "",
        );
    }

    let text = ArchiveText::new(section, layout.detail);
    let controls = ArchiveControls::for_pages(layout.action, text.page_count());
    let page = detail_page.min(controls.detail_pages - 1);
    text.draw(layout.detail, page);
    if let Some(action) = &view.action {
        draw_action_button(controls.action, action, 0.0);
    }
    if let Some(details) = controls.details {
        let label = ui_format(
            "overlay_archive_details_page",
            &[
                ("page", &(page + 1).to_string()),
                ("count", &controls.detail_pages.to_string()),
            ],
        );
        draw_action_button(details, &label, 0.0);
    }
}

struct ArchiveText {
    heading: Vec<String>,
    facts: Vec<String>,
    notes: Vec<String>,
    notes_per_page: usize,
}

impl ArchiveText {
    fn new(section: &ArchiveSection, bounds: Rect) -> Self {
        let width = (bounds.w - INSET * 2.0).max(1.0);
        let mut heading = wrapped_lines(&section.detail_title, width, TITLE_FONT);
        let mut facts = wrap_sections(&section.facts, width);
        let mut notes = wrap_sections(&section.notes, width);
        if heading.len() > 2 {
            let remaining = heading.split_off(2).join(" ");
            facts.splice(0..0, wrapped_lines(&remaining, width, BODY_FONT));
        }
        let fixed_height = DETAILS_TOP + heading.len() as f32 * (LINE_HEIGHT + 3.0);
        let rows = ((bounds.h - fixed_height - 9.0) / LINE_HEIGHT)
            .floor()
            .max(1.0) as usize;
        if facts.len() > rows.saturating_sub(1) {
            // Keep the first costs or status lines on every page.
            notes.splice(0..0, facts.split_off(rows.saturating_sub(1)));
        }
        let notes_per_page = rows.saturating_sub(facts.len()).max(1);
        Self {
            heading,
            facts,
            notes,
            notes_per_page,
        }
    }

    fn draw(&self, bounds: Rect, page: usize) {
        draw_overlay_section_box(bounds.x, bounds.y, bounds.w, bounds.h);
        let x = bounds.x + INSET;
        let mut y = bounds.y + DETAILS_TOP;
        for line in &self.heading {
            draw_ui_text(line, x, y, TITLE_FONT, dark::TEXT_BRIGHT);
            y += LINE_HEIGHT + 3.0;
        }
        for line in &self.facts {
            draw_ui_text(line, x, y, BODY_FONT, dark::TEXT_BRIGHT);
            y += LINE_HEIGHT;
        }
        for line in self
            .notes
            .iter()
            .skip(page * self.notes_per_page)
            .take(self.notes_per_page)
        {
            draw_ui_text(line, x, y, BODY_FONT, dark::TEXT_DIM);
            y += LINE_HEIGHT;
        }
    }

    fn page_count(&self) -> usize {
        self.notes.len().div_ceil(self.notes_per_page).max(1)
    }
}

fn wrap_sections(sections: &[String], width: f32) -> Vec<String> {
    sections
        .iter()
        .filter(|line| !line.is_empty())
        .flat_map(|line| wrapped_lines(line, width, BODY_FONT))
        .collect()
}
