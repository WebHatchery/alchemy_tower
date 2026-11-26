use super::hud_belt_frame::*;
use super::hud_belt_slots::*;
use super::hud_primitives::*;
use super::truncate_text_to_width;
use super::HudView;
use crate::art::ArtAssets;
use macroquad::prelude::*;
use macroquad_toolkit::ui::draw_ui_text;

const SLOT_SIZE: f32 = 58.0;
const SLOT_GAP: f32 = 12.0;
const BELT_INSET: f32 = 40.0;
const SHORT_SLOT_SIZE: f32 = 44.0;
const SHORT_SLOT_GAP: f32 = 4.0;
const SHORT_BELT_BOTTOM: f32 = 91.0;

pub(super) fn belt_top() -> f32 {
    super::hud_h() - 190.0
}

pub(super) fn draw_potion_belt(view: &HudView, art: &ArtAssets) {
    let slot_count = displayed_slot_count(view);
    let width = slot_span(slot_count, SLOT_SIZE, SLOT_GAP) + BELT_INSET * 2.0;
    let height = 96.0;
    let x = super::hud_w() * 0.5 - width * 0.5;
    let y = belt_top();
    let rect = Rect::new(x, y, width, height);
    draw_belt_backplate(rect);
    draw_ornate_panel(rect, Color::from_rgba(43, 35, 28, 224), 0.92);
    draw_flourish_line(
        rect.x - 26.0,
        rect.y + rect.h * 0.5,
        rect.x + 20.0,
        rect.y + rect.h * 0.5,
        true,
    );
    draw_flourish_line(
        rect.x + rect.w - 20.0,
        rect.y + rect.h * 0.5,
        rect.x + rect.w + 26.0,
        rect.y + rect.h * 0.5,
        false,
    );
    draw_line(
        rect.x + 28.0,
        rect.y + 13.0,
        rect.x + rect.w - 28.0,
        rect.y + 13.0,
        1.0,
        Color::from_rgba(255, 236, 180, 48),
    );
    draw_line(
        rect.x + 28.0,
        rect.y + rect.h - 18.0,
        rect.x + rect.w - 28.0,
        rect.y + rect.h - 18.0,
        1.0,
        Color::from_rgba(0, 0, 0, 92),
    );
    draw_belt_hardware(rect, slot_count, SLOT_SIZE, SLOT_GAP);
    draw_gem(vec2(rect.x + rect.w * 0.5, rect.y + rect.h + 2.0), 9.0);

    for (index, slot) in view.potions.iter().take(slot_count).enumerate() {
        let slot_rect = potion_slot_rect(index, slot_count);
        draw_hotbar_slot(slot_rect, slot, art, index);
    }
}

pub(super) fn draw_short_potion_belt(view: &HudView, art: &ArtAssets) {
    let slot_count = displayed_slot_count(view);
    for (index, slot) in view.potions.iter().take(slot_count).enumerate() {
        draw_hotbar_slot(potion_slot_rect(index, slot_count), slot, art, index);
    }
}

fn displayed_slot_count(view: &HudView) -> usize {
    view.potions
        .iter()
        .rposition(|slot| slot.icon_id.is_some())
        .map(|index| index + 1)
        .unwrap_or(1)
}

pub(crate) fn potion_slot_rect(index: usize, slot_count: usize) -> Rect {
    if crate::ui_scale::uses_short_landscape_hud() {
        let width = slot_span(slot_count, SHORT_SLOT_SIZE, SHORT_SLOT_GAP);
        return Rect::new(
            screen_width() - 20.0 - width + index as f32 * (SHORT_SLOT_SIZE + SHORT_SLOT_GAP),
            screen_height() - SHORT_BELT_BOTTOM - SHORT_SLOT_SIZE,
            SHORT_SLOT_SIZE,
            SHORT_SLOT_SIZE,
        );
    }

    let slot_width = slot_span(slot_count, SLOT_SIZE, SLOT_GAP);
    Rect::new(
        (super::hud_w() - slot_width) * 0.5 + index as f32 * (SLOT_SIZE + SLOT_GAP),
        belt_top() + 16.0,
        SLOT_SIZE,
        SLOT_SIZE,
    )
}

fn slot_span(slot_count: usize, slot_size: f32, gap: f32) -> f32 {
    slot_size * slot_count as f32 + gap * slot_count.saturating_sub(1) as f32
}

pub(super) fn draw_status_strip(view: &HudView) {
    if view.status_text.is_empty() {
        return;
    }

    let width = (super::hud_w() - 320.0).min(560.0);
    let x = super::hud_w() * 0.5 - width * 0.5;
    let y = belt_top() - 40.0;
    let rect = Rect::new(x, y, width, 34.0);
    draw_ornate_panel(rect, Color::from_rgba(17, 17, 19, 168), 0.66);
    draw_ui_text(
        &truncate_text_to_width(&view.status_text, width - 24.0, 17.0),
        x + 12.0,
        y + 22.0,
        17.0,
        muted_ink(),
    );
}
