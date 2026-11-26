use super::mastery_threshold;
use crate::alchemy::resolve_brew;

/// Mastery is defined in this crate as being able to make one particular
/// thing the same way twice, so a mastered formula cannot fail its own
/// quality bar however poor the reagents are. Process and stability still
/// apply — this only removes the one failure a practised hand would not make.
#[test]
fn a_mastered_formula_never_falls_below_its_own_bar() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let recipe = data
        .recipes
        .iter()
        .find(|recipe| recipe.minimum_quality > 0)
        .expect("some recipe should set a quality bar");
    let station = data
        .stations
        .iter()
        .find(|station| station.id == recipe.station_id)
        .expect("its bench should exist");
    let selected = recipe
        .ingredients
        .iter()
        .map(|ingredient| ingredient.item_id.clone())
        .collect::<Vec<_>>();

    // Deliberately awful reagents: every quality field zeroed.
    let ingredients = selected
        .iter()
        .filter_map(|item_id| data.item(item_id))
        .map(|item| {
            let mut poor = item.clone();
            poor.quality = 0;
            poor.synthesis_value = 0;
            poor
        })
        .collect::<Vec<_>>();

    let unmastered = resolve_brew(
        &data,
        station,
        &selected,
        &ingredients,
        None,
        recipe.required_heat,
        recipe.required_stirs,
        &recipe.required_timing,
        0,
    );
    let mastered = resolve_brew(
        &data,
        station,
        &selected,
        &ingredients,
        None,
        recipe.required_heat,
        recipe.required_stirs,
        &recipe.required_timing,
        mastery_threshold(&data.config.balance.alchemy),
    );

    assert!(
        mastered.quality_score >= recipe.minimum_quality,
        "a mastered formula scored {} against its own bar of {}",
        mastered.quality_score,
        recipe.minimum_quality
    );
    assert!(mastered.minimum_quality_met);
    assert!(
        mastered.quality_score > unmastered.quality_score,
        "mastery should be worth something with poor reagents too"
    );
}
