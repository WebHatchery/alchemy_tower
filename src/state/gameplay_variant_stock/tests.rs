use super::GameplayState;
use crate::data::GameData;

/// The first item in the data that has a variant worth something, so these
/// tests follow the content rather than pinning one herb by name.
fn an_item_with_a_variant(data: &GameData) -> (String, String) {
    let item = data
        .items
        .iter()
        .find(|item| {
            item.wild_variants
                .iter()
                .any(|variant| variant.quality_bonus > 0)
        })
        .expect("some ingredient should have a variant worth gathering for");
    let variant = item
        .wild_variants
        .iter()
        .max_by_key(|variant| variant.quality_bonus)
        .expect("the variant just found");
    (item.id.clone(), variant.id.clone())
}

#[test]
fn brewing_spends_the_variant_it_used() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);
    let (item_id, variant_id) = an_item_with_a_variant(&data);
    state.note_variant_gathered(&item_id, &variant_id);
    assert!(state.best_held_variant(&data, &item_id).is_some());

    state.spend_brew_variants(&data, std::slice::from_ref(&item_id));
    assert!(
        state.best_held_variant(&data, &item_id).is_none(),
        "the variant survived the brew that used it"
    );
    assert!(
        !state.progression.variant_stock.contains_key(&item_id),
        "an emptied entry should be dropped rather than left at zero"
    );
}
