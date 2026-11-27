//! Updates player movement and handles world interactions.

use super::GameplayState;
use crate::audio::AudioAssets;
use crate::data::GameData;
use crate::input::{
    interact_pressed, left_mouse_down, left_mouse_released, mouse_position_point,
    movement_direction, rect_contains_point,
};

impl GameplayState {
    pub(super) fn update_movement(&mut self, data: &GameData, frame_time: f32) {
        let Some(area) = data.area(&self.world.current_area_id) else {
            return;
        };
        let direction = touch_movement_direction().unwrap_or_else(movement_direction);
        if direction.length_squared() == 0.0 {
            self.world.player.moving = false;
            return;
        }

        let normalized = direction.normalize();
        let speed = data.config.move_speed * self.move_speed_multiplier();
        let previous = self.world.player.position;
        let candidate = self.world.player.position + normalized * speed * frame_time;
        self.world.player.position = self.resolve_area_collision(area, candidate);
        self.world.player.facing = normalized;
        self.world.player.moving = self.world.player.position.distance_squared(previous) > 0.01;
    }

    pub(super) fn update_footstep_audio(
        &mut self,
        data: &GameData,
        audio: &AudioAssets,
        frame_time: f32,
    ) {
        if !self.world.player.moving {
            self.runtime.footstep_cooldown_seconds =
                self.runtime.footstep_cooldown_seconds.min(0.06);
            return;
        }
        let step_interval = (0.34 / self.move_speed_multiplier()).clamp(0.16, 0.34);
        if self.runtime.footstep_cooldown_seconds > 0.0 {
            self.runtime.footstep_cooldown_seconds =
                (self.runtime.footstep_cooldown_seconds - frame_time).max(0.0);
            return;
        }
        if let Some(area) = data.area(&self.world.current_area_id) {
            audio.play_footstep_for_area(area);
        }
        self.runtime.footstep_cooldown_seconds = step_interval;
    }

    pub(super) fn handle_interactions(&mut self, data: &GameData, audio: &AudioAssets) {
        if self.try_open_nearby_alchemy_shortcut(data, audio) {
            return;
        }

        let Some(area) = data.area(&self.world.current_area_id) else {
            return;
        };
        if !self.interaction_requested(area, data) {
            return;
        }

        if let Some(npc) = self.nearby_npc(data) {
            self.handle_npc_interaction(npc);
            return;
        }

        if let Some(station) = self.nearby_station(data) {
            if self.handle_station_interaction(data, station) {
                return;
            }
        }

        if let Some(target) = self.interaction_apply_target(area) {
            self.handle_apply_target_interaction(data, target);
            return;
        }

        if let Some(warp) = self.interaction_warp(area) {
            self.handle_warp_interaction(data, warp);
            return;
        }

        if let Some(node) = self.interaction_gather_node(area, data) {
            self.handle_gather_node_interaction(data, audio, node);
        }
    }

    fn interaction_requested(&self, area: &crate::data::AreaDefinition, data: &GameData) -> bool {
        // The release opens the next screen. It cannot also hit that screen's
        // confirm control if the two targets share the same space.
        interact_pressed()
            || (left_mouse_released()
                && self.world_prompt_view(area, data).is_some_and(|prompt| {
                    rect_contains_point(
                        crate::ui::interaction_prompt_rect(&prompt.text),
                        mouse_position_point(),
                    )
                }))
    }
}

fn touch_movement_direction() -> Option<macroquad::prelude::Vec2> {
    if !left_mouse_down() {
        return None;
    }
    let point = mouse_position_point();
    if rect_contains_point(crate::ui::touch_move_up_rect(), point) {
        return Some(macroquad::prelude::vec2(0.0, -1.0));
    }
    if rect_contains_point(crate::ui::touch_move_down_rect(), point) {
        return Some(macroquad::prelude::vec2(0.0, 1.0));
    }
    if rect_contains_point(crate::ui::touch_move_left_rect(), point) {
        return Some(macroquad::prelude::vec2(-1.0, 0.0));
    }
    rect_contains_point(crate::ui::touch_move_right_rect(), point)
        .then(|| macroquad::prelude::vec2(1.0, 0.0))
}
