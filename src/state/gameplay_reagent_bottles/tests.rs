use super::GameplayState;
use crate::data::{BottleBatchEntry, GameData, ItemCategory};

/// A potion that some recipe asks for as a reagent, so these tests follow
/// the content rather than pinning one bottle by name.
fn a_bottle_used_as_a_reagent(data: &GameData) -> String {
    data.recipes
        .iter()
        .flat_map(|recipe| recipe.ingredients.iter())
        .map(|ingredient| ingredient.item_id.clone())
        .find(|item_id| {
            data.item(item_id)
                .is_some_and(|item| item.category == ItemCategory::Potion)
        })
        .expect("some recipe should call for a finished bottle")
}

fn batch(item_id: &str, band: &str, score: u32, count: u32) -> BottleBatchEntry {
    BottleBatchEntry {
        item_id: item_id.to_owned(),
        quality_score: score,
        quality_band: band.to_owned(),
        traits: vec!["luminous".to_owned()],
        count,
    }
}

/// Brewing has to spend the bottle it poured. `take_from_inventory` trims
/// the *worst* batch, which is right for a sale and wrong here: pour a
/// Masterwork and the shelf would quietly keep it and drop a Crude one, so
/// the same bottle would improve every future brew of that recipe.
#[test]
fn brewing_spends_the_bottle_it_poured() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = GameplayState::new(&data);
    let item_id = a_bottle_used_as_a_reagent(&data);

    state.inventory.insert(item_id.clone(), 2);
    state.progression.bottle_stock.insert(
        item_id.clone(),
        vec![
            batch(&item_id, "Crude", 15, 1),
            batch(&item_id, "Masterwork", 92, 1),
        ],
    );

    // The real consume path, so the ordering it depends on is under test
    // rather than the helper on its own.
    state.consume_brew_inputs(&data, std::slice::from_ref(&item_id));

    let left = &state.progression.bottle_stock[&item_id];
    assert_eq!(left.len(), 1);
    assert_eq!(
        left[0].quality_band, "Crude",
        "the masterwork survived the brew that poured it"
    );
}
