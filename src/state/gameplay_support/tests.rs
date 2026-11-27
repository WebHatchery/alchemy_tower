use super::GameplayState;
use crate::data::GameData;

fn first_gather_node_id(data: &GameData) -> String {
    data.areas
        .iter()
        .flat_map(|area| area.gather_nodes.iter())
        .map(|node| node.id.clone())
        .next()
        .expect("fallback data should include at least one gather node")
}

/// The top band is now something a request can ask for, and the whole
/// point of asking is that very good work will not do. Every band must
/// therefore rank strictly above the one below it, and — the part that can
/// fail quietly — an unrecognised string must not outrank anything, since
/// `quality_band_rank` answers 0 for anything it does not know.
#[test]
fn sleeping_after_midnight_does_not_refresh_same_day_nodes() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    let node_id = first_gather_node_id(&data);

    state.world.day_index = 3;
    state.set_clock_minutes(30.0);
    state.world.gathered_nodes.insert(node_id.clone());
    state.refresh_available_nodes(&data);

    state.sleep_until(&data, 7.0 * 60.0, false);

    assert_eq!(state.world.day_index, 3);
    assert!((state.current_clock_minutes() - 420.0).abs() < 0.01);
    assert!(state.world.gathered_nodes.contains(&node_id));
}

#[test]
fn sleeping_late_advances_day_and_clears_gathered_nodes() {
    let data = GameData::fallback();
    let mut state = GameplayState::new(&data);
    let node_id = first_gather_node_id(&data);

    state.world.day_index = 3;
    state.set_clock_minutes(22.0 * 60.0);
    state.world.gathered_nodes.insert(node_id);

    state.sleep_until(&data, 7.0 * 60.0, false);

    assert_eq!(state.world.day_index, 4);
    assert!((state.current_clock_minutes() - 420.0).abs() < 0.01);
    assert!(state.world.gathered_nodes.is_empty());
}
