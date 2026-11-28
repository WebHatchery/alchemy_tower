//! Protects board-delivery stock and progression across save snapshots.

use alchemy_tower::deliver_saved_board_quest;
use serde_json::{json, Value};

const QUEST: &str = "board_restorative_stash";

fn saved_game() -> Value {
    let mut saved: Value = serde_json::from_str(include_str!("fixtures/progression_save.json"))
        .expect("the save fixture should be JSON");
    let config: Value = serde_json::from_str(include_str!("../assets/data/game_data_config.json"))
        .expect("the config should be JSON");
    saved["version"] = config["config"]["save_version"].clone();
    saved["started_quests"] = json!([QUEST]);
    saved["inventory"] = json!([{"item_id": "healing_draught", "amount": 3}]);
    saved["bottle_stock"] = json!([
        {"item_id": "healing_draught", "quality_score": 10, "quality_band": "Crude", "traits": [], "count": 1},
        {"item_id": "healing_draught", "quality_score": 25, "quality_band": "Serviceable", "traits": [], "count": 1},
        {"item_id": "healing_draught", "quality_score": 95, "quality_band": "Masterwork", "traits": [], "count": 1}
    ]);
    saved
}

#[test]
fn delivery_spends_the_worst_qualifying_bottle_and_records_progress() {
    let saved = saved_game();
    let result =
        deliver_saved_board_quest(&saved.to_string(), QUEST).expect("order should be ready");
    let result: Value = serde_json::from_str(&result).expect("result should be JSON");
    let bottles = result["bottle_stock"]
        .as_array()
        .expect("bottle stock should be an array");
    let grades: Vec<_> = bottles
        .iter()
        .filter(|b| b["item_id"] == "healing_draught")
        .map(|b| b["quality_band"].as_str().expect("band should be text"))
        .collect();
    assert_eq!(grades, ["Crude", "Masterwork"]);
    assert!(result["inventory"]
        .as_array()
        .unwrap()
        .iter()
        .any(|item| item["item_id"] == "healing_draught" && item["amount"] == 2));
    assert!(!result["started_quests"]
        .as_array()
        .unwrap()
        .contains(&json!(QUEST)));
    assert!(!result["completed_quests"]
        .as_array()
        .unwrap()
        .contains(&json!(QUEST)));
    assert!(result["board_quest_cooldowns"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry["quest_id"] == QUEST && entry["available_day"] == 20));
    assert!(result["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry["npc_id"] == "wren_physician" && entry["value"] == 1));
    assert!(result["coins"].as_u64().unwrap() > saved["coins"].as_u64().unwrap());
}

#[test]
fn past_masterwork_does_not_qualify_a_crude_bottle() {
    let mut saved = saved_game();
    saved["inventory"] = json!([{"item_id": "healing_draught", "amount": 1}]);
    saved["bottle_stock"] = json!([{ "item_id": "healing_draught", "quality_score": 10, "quality_band": "Crude", "traits": [], "count": 1 }]);
    saved["crafted_item_profiles"] = json!([{ "item_id": "healing_draught", "best_quality_score": 95, "best_quality_band": "Masterwork", "inherited_traits": [], "effect_kinds": ["restore"] }]);
    assert!(deliver_saved_board_quest(&saved.to_string(), QUEST).is_err());
}

#[test]
fn one_shot_delivery_is_recorded_as_completed() {
    let mut saved = saved_game();
    saved["started_quests"] = json!(["board_exacting_pour"]);
    saved["inventory"] = json!([{"item_id": "purified_draught", "amount": 1}]);
    saved["bottle_stock"] = json!([{ "item_id": "purified_draught", "quality_score": 95, "quality_band": "Masterwork", "traits": ["pure", "calm"], "count": 1 }]);
    let result = deliver_saved_board_quest(&saved.to_string(), "board_exacting_pour")
        .expect("the started commission should accept the qualifying draught");
    let result: Value = serde_json::from_str(&result).expect("result should be JSON");
    assert!(result["completed_quests"]
        .as_array()
        .unwrap()
        .contains(&json!("board_exacting_pour")));
    assert!(!result["started_quests"]
        .as_array()
        .unwrap()
        .contains(&json!("board_exacting_pour")));
}
