use super::GameplayState;
use crate::data::EffectKind;

/// `Glow` was one of four effect kinds and the only thing it did was tint
/// the player sprite. Twenty-one gather nodes appear only in the dark, and
/// they were picked as easily at midnight as at noon.
#[test]
fn the_dark_needs_a_light_and_a_glow_brew_is_one() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);

    state.set_clock_minutes(13.0 * 60.0);
    assert_eq!(state.current_time_window(), "day");
    assert!(state.can_see_to_gather(&data), "daylight needs no help");

    state.set_clock_minutes(23.0 * 60.0);
    assert_eq!(state.current_time_window(), "night");
    assert!(!state.can_see_to_gather(&data), "midnight is dark");

    let potion = data
        .item("glow_potion")
        .expect("the glow potion should exist");
    let glow = potion
        .effects
        .iter()
        .find(|effect| effect.kind == EffectKind::Glow)
        .expect("a glow potion should glow");
    state.apply_effect(glow);
    assert!(
        state.can_see_to_gather(&data),
        "a lit brew should buy the night shift"
    );
}

/// Which windows are dark is a design knob, not a fact about the clock.
#[test]
fn the_dark_hours_are_read_from_the_data() {
    let mut data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);
    state.set_clock_minutes(13.0 * 60.0);
    assert!(state.can_see_to_gather(&data));

    data.config
        .balance
        .gathering
        .dark_time_windows
        .push("day".to_owned());
    assert!(
        !state.can_see_to_gather(&data),
        "adding a window to the dark list changed nothing"
    );
}
