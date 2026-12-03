use super::game_state::GameState;
use crate::state::StateTransition;

pub(in crate::game) fn apply_transition(transition: StateTransition) -> GameState {
    match transition {
        StateTransition::EnterGameplay(gameplay) => GameState::from_gameplay(gameplay),
    }
}
