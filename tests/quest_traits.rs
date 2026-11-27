//! Exercises the trait rule shared by quest requests.

use alchemy_tower::matches_trait_requirements;

#[test]
fn a_legacy_trait_is_required_without_a_list() {
    assert!(matches_trait_requirements(
        "restorative",
        &[],
        0,
        &["restorative".into()]
    ));
    assert!(!matches_trait_requirements(
        "restorative",
        &[],
        0,
        &["luminous".into()]
    ));
}

#[test]
fn a_multi_trait_request_respects_its_threshold() {
    let required = ["restorative".into(), "calm".into(), "luminous".into()];
    assert!(matches_trait_requirements(
        "",
        &required,
        2,
        &["restorative".into(), "calm".into()]
    ));
    assert!(!matches_trait_requirements(
        "",
        &required,
        2,
        &["restorative".into()]
    ));
}
