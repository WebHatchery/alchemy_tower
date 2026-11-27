//! Finds routes between areas for scheduled NPC travel.

use super::GameplayState;
use crate::data::GameData;
use std::collections::BTreeMap;

impl GameplayState {
    pub(super) fn area_path(
        &self,
        data: &GameData,
        start_area_id: &str,
        target_area_id: &str,
    ) -> Option<Vec<String>> {
        let mut frontier = vec![start_area_id.to_owned()];
        let mut came_from = BTreeMap::<String, (String, String)>::new();
        let mut index = 0;

        while index < frontier.len() {
            let area_id = frontier[index].clone();
            index += 1;
            if area_id == target_area_id {
                break;
            }
            let area = data.area(&area_id)?;
            for warp in &area.warps {
                if !came_from.contains_key(&warp.target_area) && warp.target_area != start_area_id {
                    came_from.insert(warp.target_area.clone(), (area_id.clone(), warp.id.clone()));
                    frontier.push(warp.target_area.clone());
                }
            }
        }

        if start_area_id != target_area_id && !came_from.contains_key(target_area_id) {
            return None;
        }

        let mut path = Vec::<String>::new();
        let mut current = target_area_id.to_owned();
        while current != start_area_id {
            let (previous_area, warp_id) = came_from.get(&current)?.clone();
            path.push(warp_id);
            current = previous_area;
        }
        path.reverse();
        Some(path)
    }
}

/// Check that scheduled stops are linked by paths the NPC travel system can use.
pub(super) fn validate_npc_area_paths(data: &GameData) -> Result<(), String> {
    let state = GameplayState::new(data);
    for npc in &data.npcs {
        let mut stops = npc.schedule.iter().collect::<Vec<_>>();
        stops.sort_by(|left, right| {
            super::gameplay_npc_pathing::schedule_start_minutes(&left.time_window).total_cmp(
                &super::gameplay_npc_pathing::schedule_start_minutes(&right.time_window),
            )
        });
        for (from, to) in stops.iter().zip(stops.iter().cycle().skip(1)) {
            if state.area_path(data, &from.area_id, &to.area_id).is_none() {
                return Err(format!(
                    "{} has no scheduled path from {} to {}",
                    npc.id, from.area_id, to.area_id
                ));
            }
        }
    }
    for (destination, expected) in [
        ("tower_entry", ["town_to_plains", "plains_to_entry"]),
        ("moonlit_forest", ["town_to_plains", "plains_to_forest"]),
    ] {
        let path = state
            .area_path(data, "town_square", destination)
            .ok_or_else(|| format!("town has no path to {destination}"))?;
        if !path.iter().map(String::as_str).eq(expected) {
            return Err(format!(
                "the path from town to {destination} should lead through the plains"
            ));
        }
    }
    Ok(())
}
