use crate::ui_scale::{ui_h, ui_w};
use macroquad::prelude::Rect;

pub(super) fn standard_overlay_panel_rect() -> Rect {
    Rect::new(180.0, 90.0, ui_w() - 360.0, ui_h() - 180.0)
}

/// Kept outside every panel so it remains a consistent, generous exit target
/// regardless of the overlay currently open.
pub(crate) fn overlay_close_rect() -> Rect {
    Rect::new(ui_w() - 136.0, 18.0, 116.0, 38.0)
}

pub(crate) fn overlay_primary_action_rect() -> Rect {
    Rect::new(ui_w() - 176.0, ui_h() - 60.0, 156.0, 36.0)
}

pub(crate) fn standard_overlay_previous_rect() -> Rect {
    let panel = standard_overlay_panel_rect();
    Rect::new(
        panel.x + panel.w - 266.0,
        panel.y + panel.h - 46.0,
        116.0,
        32.0,
    )
}

pub(crate) fn standard_overlay_next_rect() -> Rect {
    let previous = standard_overlay_previous_rect();
    Rect::new(previous.x + previous.w + 8.0, previous.y, 116.0, previous.h)
}

pub(crate) fn standard_overlay_entry_rect(index: usize, top: f32) -> Rect {
    let panel = standard_overlay_panel_rect();
    Rect::new(
        panel.x + 32.0,
        panel.y + top + index as f32 * 64.0,
        panel.w - 64.0,
        58.0,
    )
}

pub(crate) fn archive_list_entry_rect(index: usize) -> Rect {
    let panel = crate::archive_layout::archive_panel_rect();
    Rect::new(
        panel.x + 20.0,
        panel.y + 130.0 + index as f32 * 64.0,
        360.0,
        58.0,
    )
}

pub(crate) fn archive_filter_rect() -> Rect {
    let panel = crate::archive_layout::archive_panel_rect();
    Rect::new(panel.x + 206.0, panel.y + 96.0, 112.0, 32.0)
}
