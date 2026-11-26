//! Checks authored placement against the game's movement and interaction rules.

use crate::data::{AreaDefinition, GameData};

use super::gameplay_world_types::PLAYER_RADIUS;

pub(crate) fn validate_world_placement(data: &GameData) -> Result<(), String> {
    for area in &data.areas {
        for node in &area.gather_nodes {
            check_interaction_reach(
                area,
                &node.id,
                node.position,
                node.radius + data.config.interaction_range,
            )?;
        }
    }
    for station in &data.stations {
        let area = data.area(&station.area_id).ok_or_else(|| {
            format!(
                "station {} belongs to an unknown area {}",
                station.id, station.area_id
            )
        })?;
        check_interaction_reach(
            area,
            &station.id,
            station.position,
            station.interaction_radius,
        )?;
    }
    for npc in &data.npcs {
        for window in ["morning", "day", "evening", "night"] {
            if !npc.schedule.iter().any(|entry| entry.time_window == window) {
                return Err(format!("{} has no schedule entry for {window}", npc.id));
            }
        }
        for entry in &npc.schedule {
            let area = data.area(&entry.area_id).ok_or_else(|| {
                format!(
                    "{} has a schedule entry in unknown area {}",
                    npc.id, entry.area_id
                )
            })?;
            let [x, y] = entry.position;
            if !(0.0..=area.size[0]).contains(&x) || !(0.0..=area.size[1]).contains(&y) {
                return Err(format!(
                    "{} has a schedule entry outside {}",
                    npc.id, area.id
                ));
            }
        }
    }
    Ok(())
}

/// A single blocker can prove an interaction unreachable. The check leaves
/// clearance for props such as planters whose interaction radius clears the bed.
fn check_interaction_reach(
    area: &AreaDefinition,
    id: &str,
    [x, y]: [f32; 2],
    reach: f32,
) -> Result<(), String> {
    for blocker in &area.blockers {
        let depth = (x - blocker.x)
            .min(blocker.x + blocker.w - x)
            .min(y - blocker.y)
            .min(blocker.y + blocker.h - y);
        if depth >= 0.0 && depth + PLAYER_RADIUS > reach {
            return Err(format!(
                "{id} in {} is buried beyond its interaction reach",
                area.id
            ));
        }
    }
    Ok(())
}
