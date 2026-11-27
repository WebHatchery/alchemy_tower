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
