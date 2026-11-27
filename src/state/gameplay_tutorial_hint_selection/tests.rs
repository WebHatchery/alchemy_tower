use super::{GameplayState, TUTORIAL_CROW_INTRO};

/// The opening three fire on no condition at all, and the flags saying they
/// had been shown lived in runtime state — which is rebuilt on load. So a
/// player forty hours in was introduced to the crow, told how to save and
/// told how to open the journal every single time they opened a save. It
/// cost nothing while the banners were invisible and became a defect the
/// moment they were not.
#[test]
fn a_hint_already_seen_does_not_come_back_after_a_load() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);

    let (first, _) = state
        .take_next_tutorial_hint(&data)
        .expect("a new game should have something to say");
    assert!(
        first.contains("Crow"),
        "the opening line should be the crow's"
    );
    assert!(state
        .progression
        .shown_tutorial_hints
        .contains(TUTORIAL_CROW_INTRO));

    let snapshot = super::super::gameplay_save_snapshot::build_save_snapshot(&state, &data);
    let mut reloaded = GameplayState::new(&data);
    super::super::gameplay_save_restore::apply_save_snapshot(&mut reloaded, &data, snapshot)
        .expect("the save should load");
    assert!(
        reloaded
            .progression
            .shown_tutorial_hints
            .contains(TUTORIAL_CROW_INTRO),
        "the hint came back after a save and load"
    );
    assert!(
        reloaded
            .take_next_tutorial_hint(&data)
            .is_none_or(|(text, _)| !text.contains("Crow: Nothing grows")),
        "the crow introduced themselves again to a returning player"
    );
}
