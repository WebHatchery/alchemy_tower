use alchemy_tower::brewing_preview::{preview_brew, BrewPreview, BrewSetup};
use alchemy_tower::brewing_preview::{preview_stock_brew, ReagentQuality};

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

fn stock_draught(values: &[ReagentQuality]) -> BrewPreview {
    preview_stock_brew(
        BrewSetup {
            station: "entry_cauldron",
            reagents: &["sunleaf", "whisper_moss"],
            catalyst: None,
            heat: 1,
            stirs: 1,
            timing: "steady",
            completed_brews: 0,
        },
        values,
    )
    .expect("measured healing draught setup should resolve")
}

#[test]
fn reagent_weight_affects_both_quality_and_synthesis_efficiency() {
    let light = ReagentQuality {
        quality: 20,
        weight: 1,
        synthesis_value: 0,
    };
    let better = ReagentQuality {
        quality: 40,
        ..light
    };
    let heavier = ReagentQuality {
        weight: 3,
        ..better
    };
    assert_eq!(
        stock_draught(&[light, heavier]).quality - stock_draught(&[light, better]).quality,
        5
    );

    let light_efficient = ReagentQuality {
        synthesis_value: 3,
        ..light
    };
    let heavy_efficient = ReagentQuality {
        weight: 3,
        ..light_efficient
    };
    assert!(
        stock_draught(&[light_efficient; 2]).quality > stock_draught(&[heavy_efficient; 2]).quality
    );
}

#[test]
fn mastery_clamps_poor_reagents_to_the_recipe_quality_floor() {
    let poor = ReagentQuality {
        quality: 0,
        weight: 1,
        synthesis_value: 0,
    };
    let lantern = |completed_brews| {
        preview_stock_brew(
            BrewSetup {
                station: "archive_reading_bench",
                reagents: &["lowstar_ash", "mirrorbead", "arcane_dust"],
                catalyst: None,
                heat: 1,
                stirs: 0,
                timing: "early",
                completed_brews,
            },
            &[poor; 3],
        )
        .expect("lowstar lantern setup should resolve")
    };
    let unmastered = lantern(0);
    let mastered = lantern(7);

    assert!(unmastered.quality < 56);
    assert_eq!(mastered.quality, 56);
    assert!(
        !mastered.stable,
        "mastery leaves process requirements in force"
    );
}

#[test]
fn familiarity_raises_the_quality_of_an_off_book_brew() {
    let brew = |completed_brews| {
        preview_brew(BrewSetup {
            station: "entry_cauldron",
            reagents: &["sunleaf", "sunleaf"],
            catalyst: None,
            heat: 2,
            stirs: 2,
            timing: "steady",
            completed_brews,
        })
        .expect("the salvage setup should resolve")
    };
    let blind = brew(0);
    let familiar = brew(3);
    assert!(
        !blind.stable && !familiar.stable,
        "the setup should use salvage"
    );
    assert_eq!(familiar.item_id, blind.item_id);
    assert!(familiar.quality > blind.quality);
}

#[test]
fn reordering_off_book_reagents_preserves_mixture_identity() {
    let brew = |reagents| {
        preview_brew(BrewSetup {
            station: "entry_cauldron",
            reagents,
            catalyst: None,
            heat: 2,
            stirs: 2,
            timing: "steady",
            completed_brews: 0,
        })
        .expect("the setup should resolve")
    };
    let first = brew(&["sunleaf", "sunleaf", "whisper_moss"]);
    let reordered = brew(&["whisper_moss", "sunleaf", "sunleaf"]);
    let fewer_units = brew(&["sunleaf", "whisper_moss"]);
    assert_eq!(
        first.salvage_signature.as_deref(),
        Some("entry_cauldron|sunleaf+sunleaf+whisper_moss")
    );
    assert_eq!(first.salvage_signature, reordered.salvage_signature);
    assert_eq!(fewer_units.salvage_signature, None);
}

#[test]
fn a_draft_salvage_bonus_changes_off_book_brew_quality() {
    use alchemy_tower::brewing_preview::preview_brew_with_config;
    use serde_json::{json, Value};

    let setup = || BrewSetup {
        station: "entry_cauldron",
        reagents: &["sunleaf", "sunleaf"],
        catalyst: None,
        heat: 2,
        stirs: 2,
        timing: "steady",
        completed_brews: 99,
    };
    let original = preview_brew(setup()).expect("the embedded setup should resolve");
    let mut config: Value =
        serde_json::from_str(include_str!("../assets/data/game_data_config.json"))
            .expect("the embedded configuration should be JSON");
    let bonus = &mut config["config"]["balance"]["salvage"]["bonus_per_attempt"];
    *bonus = json!(
        bonus
            .as_u64()
            .expect("the practice bonus should be an integer")
            + 5
    );
    let adjusted = preview_brew_with_config(setup(), &config.to_string())
        .expect("the draft setup should resolve");
    assert!(original.salvage_signature.is_some());
    assert_eq!(adjusted.salvage_signature, original.salvage_signature);
    assert!(adjusted.quality > original.quality);
}

#[test]
fn quality_labels_rank_from_crude_through_masterwork() {
    use alchemy_tower::quality_band_rank;
    let labels = ["Crude", "Serviceable", "Fine", "Excellent", "Masterwork"];
    for (rank, label) in labels.into_iter().enumerate() {
        assert_eq!(usize::from(quality_band_rank(label)), rank);
    }
    assert_eq!(quality_band_rank("Masterwork "), quality_band_rank("Crude"));
}
