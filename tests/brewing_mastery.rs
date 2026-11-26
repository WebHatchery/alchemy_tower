use alchemy_tower::brewing_preview::{preview_brew, BrewPreview, BrewSetup};

fn healing_draught(completed_brews: u32, stirs: u16) -> BrewPreview {
    preview_brew(BrewSetup {
        station: "entry_cauldron",
        reagents: &["sunleaf", "whisper_moss"],
        catalyst: None,
        heat: 1,
        stirs,
        timing: "steady",
        completed_brews,
    })
    .expect("healing draught setup should resolve")
}

#[test]
fn only_the_successful_mastery_brew_earns_its_reward() {
    let before = healing_draught(5, 1);
    let mastered = healing_draught(6, 1);
    let failed = healing_draught(6, 0);

    assert!(before.stable && mastered.stable);
    assert_eq!(mastered.item_id, "healing_draught");
    assert_eq!(mastered.mastery_stage, "Mastered");
    assert_ne!(before.mastery_stage, mastered.mastery_stage);
    assert!(mastered.quality > before.quality);
    assert!(mastered.amount > before.amount);
    assert!(!failed.stable);
    assert_eq!(failed.item_id, "soothing_tonic");
    assert_eq!(failed.amount, before.amount);
    assert_ne!(failed.mastery_stage, mastered.mastery_stage);
}
