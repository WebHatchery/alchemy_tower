use crate::art::ArtAssets;
use crate::audio::AudioAssets;
use crate::data::GameData;
use crate::state::{GameplayState, MenuState, StateTransition};

#[allow(clippy::large_enum_variant)]
pub(in crate::game) enum GameState {
    Menu(MenuState),
    Gameplay(GameplayState),
}

impl GameState {
    pub(in crate::game) fn new_menu() -> Self {
        Self::Menu(MenuState::new())
    }

    pub(in crate::game) fn from_gameplay(gameplay: GameplayState) -> Self {
        Self::Gameplay(gameplay)
    }

    pub(in crate::game) fn update(
        &mut self,
        data: &GameData,
        audio: &AudioAssets,
    ) -> Option<StateTransition> {
        match self {
            GameState::Menu(state) => state.update(data),
            GameState::Gameplay(state) => state.update(data, audio),
        }
    }

    pub(in crate::game) fn draw(&self, data: &GameData, art: &ArtAssets) {
        match self {
            GameState::Menu(state) => state.draw(data, art),
            GameState::Gameplay(state) => state.draw(data, art),
        }
    }
}
