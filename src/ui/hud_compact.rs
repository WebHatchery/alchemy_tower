//! Window-space HUD for short landscapes with full-sized touch targets.

use super::hud_belt::draw_short_potion_belt;
use super::hud_palette::{brass_light, bright_ink, fill_slate, muted_ink};
use super::hud_primitives::draw_ornate_panel;
use super::hud_text::draw_wrapped_text_limited;
use super::{hud_toasts, truncate_text_to_width, HudView};
use crate::art::ArtAssets;
use crate::ui::hud_density::{hud_density, HudDensity};
use crate::ui::touch_controls::touch_pause_rect;
use macroquad::prelude::*;
use macroquad_toolkit::ui::draw_ui_text;

const HUD_LEFT: f32 = 20.0;
const HEADER_Y: f32 = 18.0;
const HEADER_HEIGHT: f32 = 44.0;
const SECOND_ROW_Y: f32 = 70.0;

pub(super) fn draw_short_hud(view: &HudView, art: &ArtAssets) {
    draw_short_header(view);
    draw_short_goal(view);
    draw_short_potion_belt(view, art);
    if let Some(warning) = &view.sleep_warning_text {
        let rect = Rect::new(280.0, SECOND_ROW_Y, screen_width() - 300.0, 44.0);
        draw_ornate_panel(rect, Color::from_rgba(74, 42, 31, 238), 0.82);
        draw_wrapped_text_limited(
            warning,
            rect.x + 10.0,
            rect.y + 16.0,
            rect.w - 20.0,
            16.0,
            17.0,
            Color::from_rgba(255, 224, 168, 255),
            2,
            &view.truncation_suffix,
        );
    }

    if view.toasts.is_empty() {
        if hud_density() == HudDensity::Full && !view.status_text.is_empty() {
            let rect = Rect::new(228.0, screen_height() - 174.0, screen_width() - 248.0, 32.0);
            draw_ornate_panel(rect, fill_slate(), 0.86);
            draw_panel_line(rect, &view.status_text, 22.0, 16.0, bright_ink());
        }
    } else {
        hud_toasts::draw_event_toasts(view, art, true);
    }
}

fn draw_short_header(view: &HudView) {
    let vitality = Rect::new(HUD_LEFT, HEADER_Y, 108.0, HEADER_HEIGHT);
    draw_ornate_panel(vitality, fill_slate(), 0.9);
    draw_panel_line(vitality, &view.vitality_label, 16.0, 14.0, brass_light());
    draw_panel_line(vitality, &view.vitality_text, 36.0, 20.0, bright_ink());

    let clock = Rect::new(136.0, HEADER_Y, 178.0, HEADER_HEIGHT);
    draw_ornate_panel(clock, fill_slate(), 0.9);
    let time = format!("{} · {}", view.clock_text, view.day_text);
    draw_panel_line(clock, &time, 19.0, 17.0, bright_ink());
    draw_panel_line(clock, &view.season_weather_text, 36.0, 14.0, muted_ink());

    if view.area_banner_alpha > 0.0 {
        let pause = touch_pause_rect();
        let x = clock.right() + 8.0;
        let rect = Rect::new(x, HEADER_Y, pause.x - x - 8.0, HEADER_HEIGHT);
        let alpha = view.area_banner_alpha;
        draw_ornate_panel(
            rect,
            Color::from_rgba(52, 42, 30, (210.0 * alpha) as u8),
            alpha,
        );
        draw_panel_line(
            rect,
            &view.area_label,
            27.0,
            17.0,
            Color::new(0.98, 0.92, 0.77, alpha),
        );
    }
}

fn draw_short_goal(view: &HudView) {
    let rect = Rect::new(HUD_LEFT, SECOND_ROW_Y, 252.0, 44.0);
    draw_ornate_panel(rect, fill_slate(), 0.9);
    draw_panel_line(rect, &view.goal.title, 18.0, 17.0, bright_ink());
    let action = if view.goal.action.is_empty() {
        &view.goal.body
    } else {
        &view.goal.action
    };
    draw_panel_line(rect, action, 36.0, 14.0, muted_ink());
}

fn draw_panel_line(rect: Rect, text: &str, baseline: f32, size: f32, color: Color) {
    draw_ui_text(
        &truncate_text_to_width(text, rect.w - 20.0, size),
        rect.x + 10.0,
        rect.y + baseline,
        size,
        color,
    );
}
