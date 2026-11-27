use super::GameplayState;
use crate::data::GameData;

#[test]
fn drinking_a_potion_spends_the_bottle_and_starts_its_effects() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    state.inventory.insert("glow_potion".to_owned(), 1);

    state.consume_potion(&data, "glow_potion");

    assert!(!state.inventory.contains_key("glow_potion"));
    assert!(!state.runtime.active_effects.is_empty());
}
