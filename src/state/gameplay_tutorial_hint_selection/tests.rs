use super::{GameplayState, TUTORIAL_CROW_INTRO, TUTORIAL_SAVE};

#[test]
fn shown_hints_are_skipped_when_selecting_the_next_hint() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);
    state
        .progression
        .shown_tutorial_hints
        .insert(TUTORIAL_CROW_INTRO.to_owned());

    let next = state
        .next_tutorial_hint(&data)
        .expect("the save hint is pending");
    assert_eq!(next.key, TUTORIAL_SAVE);
    assert!(state.take_next_tutorial_hint(&data).is_some());
    assert!(state
        .progression
        .shown_tutorial_hints
        .contains(TUTORIAL_SAVE));
}
