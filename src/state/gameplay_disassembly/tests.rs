use super::GameplayState;
use crate::data::GameData;

#[test]
fn disassembly_returns_recipe_inputs() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    let recipe = data
        .recipe_for_output("healing_draught")
        .expect("healing draught recipe should exist");

    state.progression.known_recipes.insert(recipe.id.clone());
    state.inventory.insert("healing_draught".to_owned(), 1);

    state.disassemble_recipe(&data, recipe);

    assert_eq!(
        state
            .inventory
            .get("healing_draught")
            .copied()
            .unwrap_or_default(),
        0
    );
    assert_eq!(
        state.inventory.get("sunleaf").copied().unwrap_or_default(),
        1
    );
    assert_eq!(
        state
            .inventory
            .get("whisper_moss")
            .copied()
            .unwrap_or_default(),
        1
    );
}
