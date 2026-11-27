//! Exercises saved JSON through the gameplay restore and snapshot pipeline.

use serde_json::{json, Value};

#[test]
fn an_older_save_without_gender_restores_the_original_male_alchemist() {
    let config: Value = serde_json::from_str(include_str!("../assets/data/game_data_config.json"))
        .expect("embedded config should be JSON");
    let prior_save = json!({
        "version": config["config"]["save_version"],
        "current_area": "north_plains",
        "player_position": [321.0, 654.0],
        "day_clock_seconds": 421.0,
        "inventory": [],
        "gathered_nodes": []
    });
    let restored: Value = serde_json::from_str(
        &alchemy_tower::restore_save_json(&prior_save.to_string())
            .expect("the prior save should restore"),
    )
    .expect("the restored snapshot should be JSON");
    assert_eq!(restored["player_gender"], "male");
}
