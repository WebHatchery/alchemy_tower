//! Defines runtime effects and gameplay feedback records.

use crate::data::EffectKind;

#[derive(Clone, Debug)]
pub(super) struct ActiveEffect {
    pub(super) kind: EffectKind,
    pub(super) magnitude: f32,
    pub(super) remaining_seconds: f32,
    pub(super) description: String,
}

/// An event banner: what just happened, in words, with the mark that goes with
/// it. The text, colour and icon key were passed in by every caller and thrown
/// away on arrival for the whole life of the project — thirteen authored
/// strings and six generated icons that nothing could ever show.
#[derive(Clone, Debug)]
pub(super) struct GatherToast {
    pub(super) text: String,
    pub(super) color: [f32; 4],
    pub(super) icon_key: String,
    pub(super) remaining_seconds: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GatherFeedback {
    pub(super) position: [f32; 2],
    pub(super) remaining_seconds: f32,
    pub(super) color: [f32; 4],
    pub(super) emphasis: bool,
    pub(super) burst_scale: f32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct FieldDiscoveryFeedback {
    pub(super) new_note: bool,
    pub(super) improved_quality: bool,
    pub(super) variant_discovered: bool,
}
