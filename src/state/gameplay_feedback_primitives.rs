//! Queues event toasts and updates camera shake.

use super::gameplay_feedback_types::{GatherFeedback, GatherToast};

/// How long a banner stays up. Long enough to read a sentence at a glance and
/// short enough that three landing together do not queue up behind each other.
pub(super) const TOAST_SECONDS: f32 = 2.2;
use super::GameplayState;

impl GameplayState {
    pub(super) fn push_event_toast(&mut self, text: impl Into<String>, color: [f32; 4]) {
        self.push_event_toast_with_icon(text, color, "");
    }

    pub(super) fn push_event_toast_with_icon(
        &mut self,
        text: impl Into<String>,
        color: [f32; 4],
        icon_key: &str,
    ) {
        self.runtime.gather_toasts.insert(
            0,
            GatherToast {
                text: text.into(),
                color,
                icon_key: icon_key.to_owned(),
                remaining_seconds: TOAST_SECONDS,
            },
        );
        self.runtime.gather_toasts.truncate(3);
    }

    pub(super) fn trigger_camera_shake(&mut self, seconds: f32, intensity: f32) {
        self.runtime.camera_shake.max_offset = if self.runtime.camera_shake.is_active() {
            self.runtime.camera_shake.max_offset.max(intensity)
        } else {
            intensity
        };
        self.runtime.camera_shake.shake(1.0, seconds);
    }

    pub(super) fn trigger_world_feedback(
        &mut self,
        position: [f32; 2],
        color: [f32; 4],
        emphasis: bool,
        burst_scale: f32,
    ) {
        self.runtime.gather_feedbacks.push(GatherFeedback {
            position,
            remaining_seconds: if emphasis { 0.9 } else { 0.55 },
            color,
            emphasis,
            burst_scale,
        });
    }

    pub(super) fn player_feedback_position(&self) -> [f32; 2] {
        [self.world.player.position.x, self.world.player.position.y]
    }
}

pub(super) fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> [f32; 4] {
    [
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
        alpha as f32 / 255.0,
    ]
}
