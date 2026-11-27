use super::GameplayState;
use crate::data::GameData;

#[test]
fn the_belt_offers_potions_dearest_first_and_nothing_else() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    state.inventory.insert("healing_draught".to_owned(), 1);
    state.inventory.insert("glow_potion".to_owned(), 2);
    state.inventory.insert("sunleaf".to_owned(), 5);

    let potions = state.quick_potions(&data);

    assert_eq!(
        potions,
        vec!["glow_potion".to_owned(), "healing_draught".to_owned()]
    );
}

#[test]
fn drinking_a_potion_spends_the_bottle_and_starts_its_effects() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    state.inventory.insert("glow_potion".to_owned(), 1);

    state.consume_potion(&data, "glow_potion");

    assert!(!state.inventory.contains_key("glow_potion"));
    assert!(!state.runtime.active_effects.is_empty());
}
