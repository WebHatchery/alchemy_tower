//! Exercises saved JSON through the gameplay restore and snapshot pipeline.

use serde_json::{json, Value};

#[test]
fn an_older_save_without_gender_restores_the_original_male_alchemist() {
    let prior_save = json!({
        "version": save_version(),
        "current_area": "north_plains",
        "player_position": [321.0, 654.0],
        "day_clock_seconds": 421.0,
        "inventory": [],
        "gathered_nodes": []
    });
    assert_eq!(restore(&prior_save)["player_gender"], "male");
}

fn save_version() -> Value {
    let config: Value = serde_json::from_str(include_str!("../assets/data/game_data_config.json"))
        .expect("embedded config should be JSON");
    config["config"]["save_version"].clone()
}

fn restore(save: &Value) -> Value {
    let restored =
        alchemy_tower::restore_save_json(&save.to_string()).expect("the save should restore");
    serde_json::from_str(&restored).expect("the restored snapshot should be JSON")
}

#[test]
fn a_save_round_trip_preserves_world_and_progression_records() {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the progression fixture should be JSON");
    saved["version"] = save_version();
    let restored = restore(&saved);
    for (key, expected) in saved.as_object().expect("save fixture is an object") {
        let actual = &restored[key];
        match key.as_str() {
            "herb_memories" | "potion_memories" | "journal_milestones" | "inventory" => {
                let actual_entries = actual
                    .as_array()
                    .expect("restored records must be an array");
                for record in expected
                    .as_array()
                    .expect("fixture records must be an array")
                {
                    assert!(
                        actual_entries.contains(record),
                        "{key} lost {record}: {actual}"
                    );
                }
            }
            _ => assert_eq!(actual, expected, "{key}"),
        }
    }
}

#[test]
fn restoring_a_collapsed_brew_does_not_give_it_a_successful_memory() {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the progression fixture should be JSON");
    saved["version"] = save_version();
    saved["potion_memories"] = json!([]);
    saved["inventory"] = json!([]);
    saved["experiment_log"][0]["stable"] = json!(false);
    saved["experiment_log"][0]["output_item_id"] = json!("soothing_tonic");

    let restored = restore(&saved);
    assert_eq!(restored["experiment_log"][0]["stable"], false);
    let memory = restored["potion_memories"]
        .as_array()
        .expect("restoring should rebuild potion memories")
        .iter()
        .find(|memory| memory["item_id"] == "soothing_tonic")
        .expect("the collapsed output should have a memory");
    assert_eq!(memory["successful_brews"], 0);
}

#[test]
fn saved_bottles_supply_one_grade_and_its_traits_per_slot() {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the progression fixture should be JSON");
    saved["version"] = save_version();
    saved["inventory"] = json!([{"item_id": "healing_draught", "amount": 2}]);
    saved["bottle_stock"] = json!([
        {"item_id": "healing_draught", "quality_score": 15, "quality_band": "Crude", "traits": [], "count": 1},
        {"item_id": "healing_draught", "quality_score": 92, "quality_band": "Masterwork", "traits": ["luminous"], "count": 1}
    ]);
    let reagents = alchemy_tower::preview_saved_reagents(
        &saved.to_string(),
        &["healing_draught", "healing_draught"],
    )
    .expect("both bottles should be available");
    assert_eq!(reagents.len(), 2);
    assert_eq!(reagents[0].quality, 92);
    assert!(reagents[0].traits.iter().any(|value| value == "luminous"));
    assert_eq!(reagents[1].quality, 15);
}

#[test]
fn saved_variant_improves_only_one_held_reagent() {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the progression fixture should be JSON");
    saved["version"] = save_version();
    saved["inventory"] = json!([{"item_id": "sunleaf", "amount": 2}]);
    saved["variant_stock"] = json!([
        {"item_id": "sunleaf", "variant_id": "sunleaf_highsummer", "count": 1}
    ]);
    let reagents =
        alchemy_tower::preview_saved_reagents(&saved.to_string(), &["sunleaf", "sunleaf"])
            .expect("both herbs should be available");
    saved["variant_stock"] = json!([]);
    let plain = alchemy_tower::preview_saved_reagents(&saved.to_string(), &["sunleaf"])
        .expect("the plain herb should be available");
    assert_eq!(reagents.len(), 2);
    assert!(reagents[0].quality > plain[0].quality);
    assert_eq!(reagents[1].quality, plain[0].quality);
    assert_eq!(reagents[1].traits, plain[0].traits);
}
