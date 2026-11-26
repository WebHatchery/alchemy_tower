//! Shared window-space bounds for shop rendering and pointer input.

use macroquad::prelude::{screen_height, screen_width, Rect};

const INSET: f32 = 16.0;
const ROW_HEIGHT: f32 = 42.0;
const ROW_STEP: f32 = 48.0;
const ROW_TOP: f32 = 108.0;
const BUTTON_HEIGHT: f32 = 40.0;

pub(crate) struct ShopLayout {
    pub(crate) panel: Rect,
    pub(crate) detail: Rect,
    pub(crate) buy_tab: Rect,
    pub(crate) sell_tab: Rect,
    pub(crate) sort: Rect,
    pub(crate) previous: Rect,
    pub(crate) next: Rect,
    pub(crate) action: Rect,
    pub(crate) close: Rect,
    stock_width: f32,
}

impl ShopLayout {
    pub(crate) fn current() -> Self {
        let width = (screen_width() - 24.0).min(1000.0);
        let height = (screen_height() - 24.0).min(570.0);
        let panel = Rect::new(
            (screen_width() - width) * 0.5,
            (screen_height() - height) * 0.5,
            width,
            height,
        );
        let stock_x = panel.x + INSET;
        let stock_width = (width - 3.0 * INSET) * 0.48;
        let detail_x = stock_x + stock_width + INSET;
        let detail_width = panel.right() - INSET - detail_x;
        let controls_y = panel.y + 51.0;
        let footer_y = panel.bottom() - BUTTON_HEIGHT - INSET;
        let page_width = (stock_width - 8.0) * 0.5;
        let tab_width = page_width.min(76.0);
        let close_width = 100.0;

        Self {
            panel,
            detail: Rect::new(
                detail_x,
                panel.y + ROW_TOP,
                detail_width,
                footer_y - panel.y - ROW_TOP - 10.0,
            ),
            buy_tab: Rect::new(stock_x, controls_y, tab_width, BUTTON_HEIGHT),
            sell_tab: Rect::new(
                stock_x + tab_width + 8.0,
                controls_y,
                tab_width,
                BUTTON_HEIGHT,
            ),
            sort: Rect::new(detail_x, controls_y, detail_width, BUTTON_HEIGHT),
            previous: Rect::new(stock_x, footer_y, page_width, BUTTON_HEIGHT),
            next: Rect::new(
                stock_x + page_width + 8.0,
                footer_y,
                page_width,
                BUTTON_HEIGHT,
            ),
            action: Rect::new(detail_x, footer_y, detail_width, BUTTON_HEIGHT),
            close: Rect::new(
                panel.right() - close_width - INSET,
                panel.y + 5.0,
                close_width,
                36.0,
            ),
            stock_width,
        }
    }

    pub(crate) fn entry(&self, index: usize) -> Rect {
        Rect::new(
            self.panel.x + INSET,
            self.panel.y + ROW_TOP + index as f32 * ROW_STEP,
            self.stock_width,
            ROW_HEIGHT,
        )
    }

    pub(crate) fn visible_rows(&self) -> usize {
        ((self.detail.h + ROW_STEP - ROW_HEIGHT) / ROW_STEP)
            .floor()
            .clamp(1.0, 8.0) as usize
    }
}
