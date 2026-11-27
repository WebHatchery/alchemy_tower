use super::GameplayState;
use crate::data::{BottleBatchEntry, GameData};

#[test]
fn duplication_consumes_catalyst_and_coins() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);

    state.coins = 99;
    state.inventory.insert("glow_potion".to_owned(), 1);
    state.inventory.insert("starlight_shard".to_owned(), 1);

    state.duplicate_item(&data, "glow_potion");

    assert_eq!(
        state
            .inventory
            .get("glow_potion")
            .copied()
            .unwrap_or_default(),
        2
    );
    assert_eq!(
        state
            .inventory
            .get("starlight_shard")
            .copied()
            .unwrap_or_default(),
        0
    );
    assert_eq!(state.coins, 63);
}

#[test]
fn duplication_copies_the_worst_live_bottle_without_flattening_its_grade() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    state.coins = 999;
    state.inventory.insert("glow_potion".to_owned(), 2);
    state.inventory.insert("starlight_shard".to_owned(), 1);
    state.progression.bottle_stock.insert(
        "glow_potion".to_owned(),
        vec![
            BottleBatchEntry {
                item_id: "glow_potion".to_owned(),
                quality_score: 15,
                quality_band: "Crude".to_owned(),
                traits: vec!["faint".to_owned()],
                count: 1,
            },
            BottleBatchEntry {
                item_id: "glow_potion".to_owned(),
                quality_score: 90,
                quality_band: "Masterwork".to_owned(),
                traits: vec!["luminous".to_owned()],
                count: 1,
            },
        ],
    );

    state.duplicate_item(&data, "glow_potion");

    let batches = state.live_batches("glow_potion");
    assert_eq!(state.inventory["glow_potion"], 3);
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0].quality_score, 15);
    assert_eq!(batches[0].traits, vec!["faint"]);
    assert_eq!(batches[0].count, 2, "the Crude source was not the copy");
    assert_eq!(batches[1].quality_score, 90);
    assert_eq!(batches[1].count, 1);
}
