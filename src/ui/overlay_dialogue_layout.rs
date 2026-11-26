//! Window-space dialogue bounds and word wrapping for drawing and input.

use super::text::wrapped_lines;
use crate::view_models::dialogue::DialogueOverlayView;
use macroquad::prelude::{screen_height, screen_width, Rect};

pub(super) const BODY_FONT: f32 = 20.0;
pub(super) const BODY_LINE_HEIGHT: f32 = 24.0;
pub(super) const FOOTER_FONT: f32 = 17.0;
pub(super) const FOOTER_LINE_HEIGHT: f32 = 19.0;
pub(super) const TEXT_INSET: f32 = 20.0;
pub(super) const BODY_TOP: f32 = 65.0;
const ACTION_BOTTOM: f32 = 54.0;
const FOOTER_GAP: f32 = 25.0;

pub(crate) struct DialogueLayout {
    pub(super) panel: Rect,
    pub(crate) close: Rect,
    pub(crate) advance: Rect,
    pub(crate) previous: Rect,
}

pub(crate) struct DialogueText {
    lines: Vec<String>,
    lines_per_page: usize,
    pub(super) footer: Vec<String>,
}

impl DialogueLayout {
    pub(crate) fn current() -> Self {
        let width = (screen_width() - 24.0).min(920.0);
        let height = (screen_height() - 24.0).min(394.0);
        let bottom = screen_height() - 12.0;
        let panel = Rect::new(
            (screen_width() - width) * 0.5,
            bottom - height,
            width,
            height,
        );
        let button_y = bottom - ACTION_BOTTOM;
        let close_width = (width * 0.25).min(96.0);
        let previous_width = (width * 0.28).min(114.0);
        let advance_width = (width * 0.30).min(138.0);
        Self {
            panel,
            close: Rect::new(panel.x + 16.0, button_y, close_width, 40.0),
            advance: Rect::new(
                panel.right() - advance_width - 16.0,
                button_y,
                advance_width,
                40.0,
            ),
            previous: Rect::new(panel.x + 24.0 + close_width, button_y, previous_width, 40.0),
        }
    }

    pub(crate) fn text(&self, view: &DialogueOverlayView) -> DialogueText {
        let text_width = (self.panel.w - TEXT_INSET * 2.0).max(1.0);
        let mut lines = wrapped_lines(&view.body, text_width, BODY_FONT);
        let mut footer = wrapped_lines(&view.footer, text_width, FOOTER_FONT);
        let room = (self.advance.y - self.panel.y - BODY_TOP - FOOTER_GAP).max(0.0);
        let footer_limit = ((room - BODY_LINE_HEIGHT) / FOOTER_LINE_HEIGHT)
            .floor()
            .max(1.0) as usize;
        if footer.len() > footer_limit {
            // Long requirements can exceed a short window's footer. Introduce
            // them on a preceding page while keeping the end near the controls.
            lines.push(String::new());
            let split = footer.len() - footer_limit;
            let earlier = footer.drain(..split).collect::<Vec<_>>().join(" ");
            lines.extend(wrapped_lines(&earlier, text_width, BODY_FONT));
        }
        let body_room = room - footer.len() as f32 * FOOTER_LINE_HEIGHT;
        let lines_per_page = (body_room / BODY_LINE_HEIGHT).floor().max(1.0) as usize;
        DialogueText {
            lines,
            lines_per_page,
            footer,
        }
    }

    /// Keep the action row anchored while bringing short exchanges closer
    /// to it, leaving more of the world visible above the conversation.
    pub(super) fn fit_panel(&self, text: &DialogueText) -> Rect {
        let body_rows = text.lines.len().div_ceil(text.page_count()).max(1);
        let content_height = BODY_TOP
            + body_rows as f32 * BODY_LINE_HEIGHT
            + text.footer.len() as f32 * FOOTER_LINE_HEIGHT
            + FOOTER_GAP
            + ACTION_BOTTOM;
        let height = content_height.min(self.panel.h);
        Rect::new(
            self.panel.x,
            self.panel.bottom() - height,
            self.panel.w,
            height,
        )
    }
}

impl DialogueText {
    pub(crate) fn page_count(&self) -> usize {
        self.lines.len().div_ceil(self.lines_per_page).max(1)
    }

    pub(super) fn page_lines(&self, page: usize) -> &[String] {
        // Spread a short final fragment across the pages so an extra line
        // of speech does not produce a nearly empty final page.
        let pages = self.page_count();
        let start = (self.lines.len() * page).div_ceil(pages);
        let end = (self.lines.len() * (page + 1)).div_ceil(pages);
        &self.lines[start..end]
    }
}
