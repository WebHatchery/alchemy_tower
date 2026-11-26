//! The event banners: what just happened, in the words the caller wrote.
//!
//! Every celebratory moment in the game already raised one of these — a beat
//! recorded, a request delivered, a route reopened, a formula worked out, a
//! commission funded — and every one of them was formatted, passed into
//! `push_event_toast_with_icon`, and dropped on the floor. The struct behind it
//! held nothing but a countdown, six icons were generated for it and never
//! loaded, and the two `ui_art.json` keys that named them were quietly
//! discarded by serde. This is the whole channel, drawn.

use super::hud_primitives::*;
use crate::art::{draw_texture_centered, ArtAssets};
use crate::view_models::hud::HudView;
use macroquad::prelude::*;
use macroquad_toolkit::ui::draw_ui_text;

/// Sat above the status strip, which is itself above the belt. Stacking upward
/// from there keeps the newest banner closest to the eye and clear of the goal
/// note on the left and the bag on the right.
const TOAST_BELT_GAP: f32 = 88.0;
const TOAST_WIDTH: f32 = 680.0;
const TOAST_GOAL_CLEARANCE: f32 = 370.0;
const TOAST_RIGHT_INSET: f32 = 46.0;
const ICON_SIZE: f32 = 26.0;
const TOAST_FONT: f32 = 18.0;
const TOAST_LINE_HEIGHT: f32 = 21.0;
/// A banner holds a short paragraph. Two lines covers every remark and every
/// delivery note; the crow's opening instruction — the first words a new player
/// reads — needs a third, and cutting that one mid-sentence is worse than a
/// slightly taller box.
const TOAST_MAX_LINES: usize = 3;
const TOAST_PADDING: f32 = 19.0;
const TOAST_GAP: f32 = 6.0;

pub(super) fn draw_event_toasts(view: &HudView, art: &ArtAssets, short: bool) {
    let (x, width, mut bottom, font_size, max_lines, top_limit) = if short {
        (
            228.0,
            screen_width() - 248.0,
            screen_height() - 143.0,
            16.0,
            4,
            114.0,
        )
    } else {
        let width = TOAST_WIDTH.min(super::hud_w() - TOAST_GOAL_CLEARANCE - TOAST_RIGHT_INSET);
        (
            ((super::hud_w() - width) * 0.5).max(TOAST_GOAL_CLEARANCE),
            width,
            super::hud_belt::belt_top() - TOAST_BELT_GAP,
            TOAST_FONT,
            TOAST_MAX_LINES,
            0.0,
        )
    };
    let text_width = width - 48.0 - 14.0;
    for toast in &view.toasts {
        // A banner is as tall as what it has to say. Several of these lines run
        // past one line at this width, and a fixed box cut them mid-sentence.
        let lines = super::super::text::wrapped_lines(&toast.text, text_width, font_size);
        let available_lines = ((bottom - top_limit - TOAST_PADDING) / TOAST_LINE_HEIGHT)
            .floor()
            .max(0.0) as usize;
        if available_lines == 0 {
            break;
        }
        let shown = lines.len().max(1).min(max_lines).min(available_lines);
        let height = shown as f32 * TOAST_LINE_HEIGHT + TOAST_PADDING;
        let y = bottom - height;
        bottom = y - TOAST_GAP;
        let rect = Rect::new(x, y, width, height);
        let accent = Color::new(
            toast.color[0],
            toast.color[1],
            toast.color[2],
            toast.color[3] * toast.alpha,
        );

        draw_ornate_panel(
            rect,
            Color::from_rgba(17, 17, 19, (196.0 * toast.alpha) as u8),
            0.72,
        );
        // A bar of the event's own colour down the leading edge, the same
        // language the alchemy slots use for their accents.
        draw_rectangle(rect.x + 3.0, rect.y + 8.0, 4.0, rect.h - 16.0, accent);

        let mut text_x = rect.x + 16.0;
        if let Some(texture) = art.toast_icon(&toast.icon_key) {
            draw_texture_centered(
                texture,
                vec2(rect.x + 28.0, rect.y + rect.h * 0.5),
                vec2(ICON_SIZE, ICON_SIZE),
                Color::new(1.0, 1.0, 1.0, toast.alpha),
            );
            text_x = rect.x + 48.0;
        }

        let ink = Color::new(bright_ink().r, bright_ink().g, bright_ink().b, toast.alpha);
        for (line_index, line) in lines.iter().take(shown).enumerate() {
            // Drawn as wrapped, not re-measured. Wrapping and truncation
            // disagree about how wide a string is — the wrap applies the UI
            // scale to the font size and the truncate does not — so putting a
            // wrapped line back through `truncate_text_to_width` elided a line
            // that already fitted, and the banner showed one cut-off sentence
            // in a box with room for two lines.
            let overflowed = line_index + 1 == shown && lines.len() > shown;
            let text = if overflowed {
                format!("{line}…")
            } else {
                line.clone()
            };
            draw_ui_text(
                &text,
                text_x,
                rect.y + TOAST_PADDING + line_index as f32 * TOAST_LINE_HEIGHT,
                font_size,
                ink,
            );
        }
    }
}
