//! Checks journal identity and narrative gates against authored content.

use std::collections::HashSet;

use crate::data::GameData;

use super::narrative_text::NarrativeText;

pub(crate) fn validate_narrative(data: &GameData, narrative: &NarrativeText) -> Result<(), String> {
    let mut milestones = HashSet::new();
    for (id, title, text) in authored_milestones(data, narrative) {
        if id.trim().is_empty() || title.trim().is_empty() || text.trim().is_empty() {
            return Err(format!("journal milestone {id:?} has incomplete content"));
        }
        if !milestones.insert(id) {
            return Err(format!("duplicate journal milestone {id}"));
        }
    }

    let gates = data
        .stations
        .iter()
        .map(|station| (station.id.as_str(), &station.required_journal_milestone))
        .chain(data.areas.iter().flat_map(|area| {
            area.warps
                .iter()
                .map(|warp| (warp.id.as_str(), &warp.required_journal_milestone))
                .chain(
                    area.gather_nodes
                        .iter()
                        .map(|node| (node.id.as_str(), &node.required_journal_milestone)),
                )
                .chain(area.flourishes.iter().flat_map(|flourish| {
                    flourish
                        .after_any_journal_milestone
                        .iter()
                        .map(|gate| (flourish.id.as_str(), gate))
                }))
        }))
        .chain(
            data.quests
                .iter()
                .map(|quest| (quest.id.as_str(), &quest.required_journal_milestone)),
        )
        .chain(
            data.config
                .archive_required_journal_milestones
                .iter()
                .map(|gate| ("archive ending", gate)),
        );
    for (owner, gate) in gates {
        if !gate.is_empty() && !milestones.contains(gate.as_str()) {
            return Err(format!("{owner} waits on unknown journal milestone {gate}"));
        }
    }
    for flourish in data.areas.iter().flat_map(|area| &area.flourishes) {
        for quest in &flourish.after_any_completed_quest {
            if data
                .quest(quest)
                .is_none_or(|definition| definition.repeatable)
            {
                return Err(format!(
                    "flourish {} waits on an unrecordable quest completion {quest}",
                    flourish.id
                ));
            }
        }
    }

    let mut spoken_keys = HashSet::new();
    let mut speakers = HashSet::new();
    let mut remarked_milestones = HashSet::new();
    for reaction in &narrative.reactions {
        let speaker = &reaction.npc_id;
        if data.npc(speaker).is_none() {
            return Err(format!(
                "narrative reaction names unknown speaker {speaker}"
            ));
        }
        let quest = &reaction.after_quest;
        if !quest.is_empty() && data.quest(quest).is_none() {
            return Err(format!(
                "reaction by {speaker} waits on unknown quest {quest}"
            ));
        }
        let milestone = reaction.after_milestone.as_str();
        if !milestone.is_empty() && !milestones.contains(milestone) {
            return Err(format!(
                "reaction by {speaker} waits on unknown milestone {milestone}"
            ));
        }
        if !spoken_keys.insert(reaction.spoken_key()) {
            return Err(format!(
                "reaction by {speaker} at order {} shares a save key",
                reaction.order
            ));
        }
        speakers.insert(speaker.as_str());
        remarked_milestones.insert(milestone);
    }
    for npc in &data.npcs {
        if !speakers.contains(npc.id.as_str()) {
            return Err(format!("{} has no registered narrative reactions", npc.id));
        }
    }
    // New games already have the entry lab milestone. Intro dialogue covers it.
    let starting_milestone = narrative.milestones.entry_lab_recovered.id.as_str();
    for (id, _, _) in authored_milestones(data, narrative) {
        if id != starting_milestone && !remarked_milestones.contains(id) {
            return Err(format!("journal milestone {id} has no narrative reaction"));
        }
    }
    for beat in &narrative.epilogue_beats {
        for milestone in &beat.after_milestones {
            if !milestones.contains(milestone.as_str()) {
                return Err(format!("epilogue waits on unknown milestone {milestone}"));
            }
        }
    }
    Ok(())
}

fn authored_milestones<'a>(
    data: &'a GameData,
    narrative: &'a NarrativeText,
) -> impl Iterator<Item = (&'a str, &'a str, &'a str)> {
    let runtime_entries = data
        .quests
        .iter()
        .flat_map(|quest| &quest.completion_milestones)
        .chain(
            data.recipes
                .iter()
                .flat_map(|recipe| &recipe.discovery_milestones),
        )
        .chain(
            data.areas
                .iter()
                .flat_map(|area| &area.warps)
                .flat_map(|warp| &warp.unlock_milestones),
        )
        .chain(
            data.areas
                .iter()
                .flat_map(|area| &area.apply_targets)
                .flat_map(|target| &target.completion_milestones),
        );
    narrative
        .milestones
        .all()
        .into_iter()
        .map(|entry| (entry.id.as_str(), entry.title.as_str(), entry.text.as_str()))
        .chain(
            runtime_entries
                .map(|entry| (entry.id.as_str(), entry.title.as_str(), entry.text.as_str())),
        )
}
