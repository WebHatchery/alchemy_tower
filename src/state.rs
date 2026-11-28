//! Top-level game screens and transitions.

mod gameplay;
mod menu;
mod pause;

pub(crate) use gameplay::gameplay_tutorial_hint_selection::validate_tutorial_hint_copy;
pub(crate) use gameplay::gameplay_world_checks::{
    validate_world_placement, validate_world_sources,
};
pub(crate) use gameplay::{gameplay_from_save, restore_save_data, GameplayState};
pub(crate) use menu::MenuState;
pub(crate) use pause::PauseState;

#[allow(clippy::large_enum_variant)]
pub(crate) enum StateTransition {
    EnterGameplay(GameplayState),
    ReturnToMenu,
    Pause,
    ResumeGame,
}
