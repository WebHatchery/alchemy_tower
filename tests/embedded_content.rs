//! Checks authored content through the headless validation API.

use alchemy_tower::validate_content_replacement;
use serde_json::{json, Value};

#[test]
fn embedded_content_loads_and_authored_reagent_orders_can_be_assembled() {
    alchemy_tower::validate_embedded_content().expect("embedded game content should validate");
}

#[test]
fn rejects_replacement_with_an_unknown_recipe_output() {
    let mut draft: Value = serde_json::from_str(include_str!(
        "../assets/data/crafting/recipes_restore_entry_cauldron.json"
    ))
    .expect("recipe source should be JSON");
    draft["recipes"][0]["output_item_id"] = json!("missing_output");
    let error = validate_content_replacement(
        "crafting/recipes_restore_entry_cauldron",
        &draft.to_string(),
    )
    .expect_err("missing recipe output should fail");
    assert!(
        error.contains("recipe") && error.contains("output"),
        "{error}"
    );
}

#[test]
fn rejects_invalid_replacement_balance() {
    let config = include_str!("../assets/data/game_data_config.json");
    let mut draft: Value = serde_json::from_str(config).expect("config should be JSON");
    draft["config"]["balance"]["rapport"]["kin"] = json!(1);
    let error = validate_content_replacement("game_data_config", &draft.to_string())
        .expect_err("descending rapport should fail");
    assert!(error.contains("rapport"), "{error}");

    let mut draft: Value = serde_json::from_str(config).expect("config should be JSON");
    draft["config"]["balance"]["alchemy"]["quality_bands"][0]["label_key"] = json!("");
    let error = validate_content_replacement("game_data_config", &draft.to_string())
        .expect_err("missing alchemy label should fail");
    assert!(error.contains("threshold labels"), "{error}");
}

#[test]
fn rejects_a_morph_with_no_resolvable_reagent_order() {
    let mut draft: Value = serde_json::from_str(include_str!(
        "../assets/data/crafting/recipes_restore_entry_cauldron.json"
    ))
    .expect("recipe source should be JSON");
    draft["recipes"][0]["morph_targets"][0]["required_sequence"] =
        json!(["sunleaf", "sunleaf", "sunleaf"]);
    let error = validate_content_replacement(
        "crafting/recipes_restore_entry_cauldron",
        &draft.to_string(),
    )
    .expect_err("the branch has only two reagent slots filled");
    assert!(
        error.contains("cannot brew morph clearspring_draught"),
        "{error}"
    );
}
