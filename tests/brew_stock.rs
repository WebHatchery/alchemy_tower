//! Protects saved brew stock and experiment records through the real transaction.

use alchemy_tower::{brew_saved_json, SavedBrewSetup};
use serde_json::{json, Value};

fn saved_game() -> Value {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the save fixture should be JSON");
    let config: Value = serde_json::from_str(include_str!("../assets/data/game_data_config.json"))
        .expect("the config should be JSON");
    saved["version"] = config["config"]["save_version"].clone();
    saved
}

fn brew(saved: &Value, station: &str, reagents: &[&str], stirs: u16) -> Value {
    let result = brew_saved_json(
        &saved.to_string(),
        SavedBrewSetup {
            station,
            reagents,
            catalyst: None,
            heat: 1,
            stirs,
            timing: "steady",
        },
    )
    .expect("the saved brew should succeed");
    serde_json::from_str(&result).expect("the resulting save should be JSON")
}

#[test]
fn brewing_spends_the_graded_bottle_it_poured() {
    let mut saved = saved_game();
    saved["inventory"] = json!([{"item_id": "healing_draught", "amount": 2}]);
    saved["bottle_stock"] = json!([
        {"item_id": "healing_draught", "quality_score": 15, "quality_band": "Crude", "traits": [], "count": 1},
        {"item_id": "healing_draught", "quality_score": 92, "quality_band": "Masterwork", "traits": ["luminous"], "count": 1}
    ]);
    let result = brew(&saved, "archive_reading_bench", &["healing_draught"], 1);
    let bottles = result["bottle_stock"]
        .as_array()
        .expect("bottle stock should be an array");
    let remaining: Vec<_> = bottles
        .iter()
        .filter(|b| b["item_id"] == "healing_draught")
        .collect();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["quality_band"], "Crude");
    assert_eq!(remaining[0]["count"], 1);
}

#[test]
fn brewing_spends_the_held_variant_it_used() {
    let mut saved = saved_game();
    saved["inventory"] = json!([{"item_id": "sunleaf", "amount": 2}]);
    saved["variant_stock"] =
        json!([{"item_id": "sunleaf", "variant_id": "sunleaf_highsummer", "count": 1}]);
    let result = brew(&saved, "entry_cauldron", &["sunleaf"], 1);
    assert!(result["variant_stock"]
        .as_array()
        .expect("variant stock should be an array")
        .is_empty());
    let inventory = result["inventory"]
        .as_array()
        .expect("inventory should be an array");
    assert!(inventory
        .iter()
        .any(|item| item["item_id"] == "sunleaf" && item["amount"] == 1));
}

#[test]
fn collapsed_brew_is_recorded_as_unstable() {
    let mut saved = saved_game();
    saved["inventory"] = json!([
        {"item_id": "sunleaf", "amount": 1},
        {"item_id": "whisper_moss", "amount": 1}
    ]);
    let result = brew(&saved, "entry_cauldron", &["sunleaf", "whisper_moss"], 20);
    let log = result["experiment_log"]
        .as_array()
        .expect("experiment log should be an array");
    let recorded = log.last().expect("the brew should be recorded");
    assert_eq!(recorded["stable"], false);
    assert_eq!(recorded["output_item_id"], "soothing_tonic");
}

#[test]
fn saved_brew_rejects_unavailable_or_invalid_stock() {
    let mut saved = saved_game();
    saved["inventory"] =
        json!([{"item_id": "sunleaf", "amount": 1}, {"item_id": "healing_draught", "amount": 1}]);
    for reagents in [&["sunleaf", "sunleaf"][..], &["healing_draught"][..]] {
        let result = brew_saved_json(
            &saved.to_string(),
            SavedBrewSetup {
                station: "entry_cauldron",
                reagents,
                catalyst: None,
                heat: 1,
                stirs: 1,
                timing: "steady",
            },
        );
        assert!(result.is_err(), "invalid stock should not be brewed");
    }
}
