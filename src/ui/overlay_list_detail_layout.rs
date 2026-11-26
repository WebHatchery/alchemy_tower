//! Window-space geometry for a paged selection beside its inspector.

use macroquad::prelude::{screen_height, screen_width, Rect};

const INSET: f32 = 16.0;
const ROW_HEIGHT: f32 = 42.0;
const ROW_STEP: f32 = 48.0;

pub(crate) struct ListDetailLayout {
    pub(super) panel: Rect,
    pub(super) detail: Rect,
    pub(crate) close: Rect,
    pub(crate) action: Rect,
    pub(crate) previous: Rect,
    pub(crate) next: Rect,
    list: Rect,
}

impl ListDetailLayout {
    pub(crate) fn current() -> Self {
        Self::with_body_top(82.0)
    }

    pub(crate) fn with_tabs() -> Self {
        Self::with_body_top(106.0)
    }

    fn with_body_top(body_top: f32) -> Self {
        let width = (screen_width() - 24.0).min(980.0);
        let height = (screen_height() - 24.0).min(508.0);
        let panel = Rect::new(
            (screen_width() - width) * 0.5,
            (screen_height() - height) * 0.5,
            width,
            height,
        );
        let footer_y = panel.bottom() - 56.0;
        let body_y = panel.y + body_top;
        let body_height = (footer_y - 10.0 - body_y).max(1.0);
        let list = Rect::new(
            panel.x + INSET,
            body_y,
            (width - 3.0 * INSET) * 0.45,
            body_height,
        );
        let detail_x = list.right() + INSET;
        let detail = Rect::new(
            detail_x,
            body_y,
            panel.right() - INSET - detail_x,
            body_height,
        );
        let page_width = (list.w - 8.0) * 0.5;
        Self {
            panel,
            detail,
            list,
            close: Rect::new(panel.right() - 116.0, panel.y + 5.0, 100.0, 36.0),
            action: Rect::new(detail.x, footer_y, detail.w, 40.0),
            previous: Rect::new(list.x, footer_y, page_width, 40.0),
            next: Rect::new(list.x + page_width + 8.0, footer_y, page_width, 40.0),
        }
    }

    pub(crate) fn visible_rows(&self) -> usize {
        ((self.list.h + ROW_STEP - ROW_HEIGHT) / ROW_STEP)
            .floor()
            .max(1.0) as usize
    }

    pub(crate) fn row(&self, offset: usize) -> Rect {
        Rect::new(
            self.list.x,
            self.list.y + offset as f32 * ROW_STEP,
            self.list.w,
            ROW_HEIGHT,
        )
    }

    pub(crate) fn tab(&self, index: usize, count: usize) -> Rect {
        let gap = 8.0;
        let width =
            (self.panel.w - 2.0 * INSET - gap * count.saturating_sub(1) as f32) / count as f32;
        Rect::new(
            self.list.x + index as f32 * (width + gap),
            self.panel.y + 52.0,
            width,
            39.0,
        )
    }
}
