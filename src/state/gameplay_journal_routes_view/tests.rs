use super::GameplayState;

#[test]
fn herb_usage_includes_the_known_recipe_and_the_available_formula_lead() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let state = GameplayState::new(&data);
    let recipe = data
        .recipe("healing_draught_recipe")
        .expect("the starter recipe exists");

    for item_id in [
        "whisper_moss",
        "coldiron_lichen",
        "rimeflower",
        "field_bloom",
    ] {
        let usage = state
            .herb_used_in_text(&data, item_id)
            .expect("each herb feeds a recipe");
        let lead = state
            .undiscovered_formula_hint(&data, item_id)
            .expect("each herb has a formula lead");
        assert!(usage.contains(&lead), "{item_id} omitted its formula lead");
        if item_id == "whisper_moss" {
            assert!(
                usage.contains(&recipe.name),
                "the known starter recipe was omitted"
            );
        }
    }
}
