//! Uniform down-scaling of the on-screen UI (HUD + modal overlays) for windows
//! smaller than the reference resolution.
//!
//! The HUD and overlays are authored for [`UI_DESIGN_W`] x [`UI_DESIGN_H`]. When
//! the window is at least that big everything uses real screen coordinates and
//! this module is a no-op (so large/normal windows are unaffected). When the
//! window is smaller, the UI is laid out at the design size and rendered into a
//! centered, uniformly scaled viewport (letterbox) — via the toolkit's
//! [`VirtualUi`] mapper — so its fixed-size panels stay readable and never
//! overlap. Mouse input for overlays is transformed back through the same scale
//! so clicks still land on the right controls.

use macroquad::prelude::*;
use macroquad_toolkit::ui::VirtualUi;
use std::cell::Cell;

pub(crate) const UI_DESIGN_W: f32 = 1280.0;
pub(crate) const UI_DESIGN_H: f32 = 720.0;
pub(crate) const UI_SUPPORTED_W: f32 = 960.0;
pub(crate) const UI_SUPPORTED_H: f32 = 540.0;
const UI_COMPACT_W: f32 = 1200.0;
const UI_COMPACT_H: f32 = 675.0;
pub(crate) const WORLD_SAFE_TOP: f32 = 76.0;
pub(crate) const WORLD_SAFE_BOTTOM_BAND: f32 = 180.0;
const SHORT_LANDSCAPE_SAFE_TOP: f32 = 120.0;

thread_local! {
    // True while overlay mouse coordinates are being read, so the transform only
    // applies to gameplay overlays (never the menu/pause screens, which lay out
    // at the real window size).
    static OVERLAY_MOUSE: Cell<bool> = const { Cell::new(false) };
}

/// The centered letterbox mapper, or `None` when the window is at least design
/// size and no scaling is applied.
fn virtual_ui() -> Option<VirtualUi> {
    let sw = screen_width();
    let sh = screen_height();
    if sw >= UI_DESIGN_W && sh >= UI_DESIGN_H {
        return None;
    }
    let logical_size = logical_ui_size(vec2(sw, sh));
    let mut ui = VirtualUi::new(logical_size.x, logical_size.y);
    if ui.scale < 0.1 {
        ui.scale = 0.1;
        ui.offset = vec2(
            (sw - UI_DESIGN_W * ui.scale) * 0.5,
            (sh - UI_DESIGN_H * ui.scale) * 0.5,
        );
    }
    Some(ui)
}

pub(crate) fn is_scaling() -> bool {
    virtual_ui().is_some()
}

/// The landscape HUD reflows in real window coordinates before its panels
/// would collide with the unscaled movement and interaction controls.
pub(crate) fn uses_short_landscape_hud() -> bool {
    is_short_landscape(vec2(screen_width(), screen_height()))
}

fn is_short_landscape(viewport: Vec2) -> bool {
    viewport.x >= 600.0 && (360.0..UI_SUPPORTED_H).contains(&viewport.y) && viewport.x >= viewport.y
}

/// Layout width the UI anchors to: the design width when scaling, else the real
/// window width.
pub(crate) fn ui_w() -> f32 {
    logical_ui_size(vec2(screen_width(), screen_height())).x
}

pub(crate) fn ui_h() -> f32 {
    logical_ui_size(vec2(screen_width(), screen_height())).y
}

/// Pick the authored canvas for each supported breakpoint. The compact canvas
/// gives the 960x540 contract 20% more logical room for text and touch targets
/// than the old full-design shrink, while the smaller stress sizes retain the
/// design canvas until their dedicated reflow pass is complete.
fn logical_ui_size(viewport: Vec2) -> Vec2 {
    if viewport.x >= UI_DESIGN_W && viewport.y >= UI_DESIGN_H {
        viewport
    } else if viewport.x >= UI_SUPPORTED_W && viewport.y >= UI_SUPPORTED_H {
        vec2(UI_COMPACT_W, UI_COMPACT_H)
    } else {
        vec2(UI_DESIGN_W, UI_DESIGN_H)
    }
}

/// Screen-space rectangle left for the world after the persistent HUD and
/// movement controls are subtracted. Camera framing uses this same contract so
/// a player or gather node is not deliberately centred underneath a control.
pub(crate) fn world_safe_rect() -> Rect {
    safe_play_rect(vec2(screen_width(), screen_height()))
}

fn safe_play_rect(viewport: Vec2) -> Rect {
    let top = if is_short_landscape(viewport) {
        SHORT_LANDSCAPE_SAFE_TOP
    } else {
        WORLD_SAFE_TOP
    };
    let height = (viewport.y - top - WORLD_SAFE_BOTTOM_BAND).max(1.0);
    Rect::new(0.0, top, viewport.x, height)
}

/// Install the scaled UI camera. Returns whether a camera was set (i.e. whether
/// scaling is active); pass that value to [`end_ui_camera`].
pub(crate) fn begin_ui_camera() -> bool {
    let Some(ui) = virtual_ui() else {
        return false;
    };
    ui.begin();
    true
}

pub(crate) fn end_ui_camera(active: bool) {
    if active {
        set_default_camera();
    }
}

/// Marks whether subsequent mouse reads belong to a gameplay overlay (and so
/// should be transformed into design space when scaling).
pub(crate) fn set_overlay_mouse(active: bool) {
    OVERLAY_MOUSE.with(|flag| flag.set(active));
}

/// Transforms a raw window-space mouse position into UI design space. Identity
/// unless an overlay is being read *and* the UI is currently scaled.
pub(crate) fn transform_mouse(point: [f32; 2]) -> [f32; 2] {
    if !OVERLAY_MOUSE.with(|flag| flag.get()) {
        return point;
    }
    match virtual_ui() {
        Some(ui) => {
            let mapped = ui.screen_to_ui(vec2(point[0], point[1]));
            [mapped.x, mapped.y]
        }
        None => point,
    }
}

/// HUD touch targets are always authored in design space, unlike the menu and
/// world prompt controls. This is the matching input transform for those
/// scaled panels.
pub(crate) fn transform_hud_mouse(point: [f32; 2]) -> [f32; 2] {
    match virtual_ui() {
        Some(ui) => {
            let mapped = ui.screen_to_ui(vec2(point[0], point[1]));
            [mapped.x, mapped.y]
        }
        None => point,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        logical_ui_size, safe_play_rect, UI_DESIGN_H, UI_DESIGN_W, UI_SUPPORTED_H, UI_SUPPORTED_W,
        WORLD_SAFE_BOTTOM_BAND, WORLD_SAFE_TOP,
    };
    use macroquad::prelude::vec2;

    #[test]
    fn world_safe_rect_leaves_both_persistent_control_bands_clear() {
        let rect = safe_play_rect(vec2(1280.0, 720.0));

        assert_eq!(rect.y, WORLD_SAFE_TOP);
        assert_eq!(rect.bottom(), 720.0 - WORLD_SAFE_BOTTOM_BAND);
    }

    #[test]
    fn world_safe_rect_stays_non_empty_at_stress_height() {
        assert!(safe_play_rect(vec2(360.0, 360.0)).h > 0.0);
    }

    #[test]
    fn supported_landscape_uses_the_compact_canvas() {
        let size = logical_ui_size(vec2(UI_SUPPORTED_W, UI_SUPPORTED_H));

        assert_eq!(size, vec2(1200.0, 675.0));
    }

    #[test]
    fn stress_viewport_keeps_the_design_canvas_until_reflow_exists() {
        let size = logical_ui_size(vec2(640.0, 360.0));

        assert_eq!(size, vec2(UI_DESIGN_W, UI_DESIGN_H));
    }

    #[test]
    fn large_viewport_uses_its_real_dimensions() {
        let size = logical_ui_size(vec2(1920.0, 1080.0));

        assert_eq!(size, vec2(1920.0, 1080.0));
    }
}
