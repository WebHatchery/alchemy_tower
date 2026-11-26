use crate::ui_scale::{ui_h, ui_w};
use macroquad::prelude::Rect;

/// Kept outside every panel so it remains a consistent, generous exit target
/// regardless of the overlay currently open.
pub(crate) fn overlay_close_rect() -> Rect {
    Rect::new(ui_w() - 136.0, 18.0, 116.0, 38.0)
}

pub(crate) fn overlay_primary_action_rect() -> Rect {
    Rect::new(ui_w() - 176.0, ui_h() - 60.0, 156.0, 36.0)
}
