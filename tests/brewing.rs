use alchemy_tower::brewing_preview::{preview_brew, BrewPreview, BrewSetup};

fn healing_draught(completed_brews: u32, stirs: u16, catalyst: Option<&str>) -> BrewPreview {
    preview_brew(BrewSetup {
        station: "entry_cauldron",
        reagents: &["sunleaf", "whisper_moss"],
        catalyst,
        heat: 1,
        stirs,
        timing: "steady",
        completed_brews,
    })
    .expect("healing draught setup should resolve")
}

#[test]
fn only_the_successful_mastery_brew_earns_its_reward() {
    let before = healing_draught(5, 1, None);
    let mastered = healing_draught(6, 1, None);
    let failed = healing_draught(6, 0, None);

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

#[test]
fn overcharge_improves_potency_until_instability_collapses_the_brew() {
    let calm = healing_draught(0, 1, None);
    let pushed = healing_draught(0, 5, None);
    let collapsed = healing_draught(0, 20, None);

    assert!(calm.stable);
    assert_eq!(calm.instability, 0);
    assert!(pushed.stable);
    assert!(pushed.quality > calm.quality);
    assert!(pushed.instability > calm.instability);
    assert!(collapsed.destabilized);
    assert!(!collapsed.stable);
    assert_eq!(collapsed.item_id, "soothing_tonic");
}

#[test]
fn mastery_and_a_stabilizing_catalyst_each_reduce_instability() {
    let raw = healing_draught(0, 11, None);
    let practiced = healing_draught(7, 11, None);
    let catalyzed = healing_draught(0, 11, Some("starlight_shard"));

    assert!(raw.destabilized);
    for recovered in [practiced, catalyzed] {
        assert!(recovered.instability < raw.instability);
        assert!(recovered.stable);
    }
}
