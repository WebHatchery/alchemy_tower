//! Derives archive restoration requirements and timeline progress.

use super::GameplayState;
use crate::data::GameData;

pub(super) const ARCHIVE_RECENT_MILESTONES: usize = 7;

pub(super) struct ArchiveTimelineSummary {
    pub(super) recent_milestones: Vec<ArchiveTimelineMilestone>,
    pub(super) total_brews: u32,
    pub(super) known_recipe_count: usize,
    pub(super) experiment_count: usize,
    pub(super) unlocked_route_count: usize,
    pub(super) reconstruction_ready: bool,
}

pub(super) struct ArchiveTimelineMilestone {
    pub(super) title: String,
    pub(super) text: String,
}

impl GameplayState {
    pub(super) fn can_reconstruct_archive(&self, data: &GameData) -> bool {
        data.config
            .archive_required_completed_quests
            .iter()
            .all(|quest_id| self.progression.completed_quests.contains(quest_id))
            && data
                .config
                .archive_required_journal_milestones
                .iter()
                .all(|milestone_id| self.has_journal_milestone(milestone_id))
    }

    pub(super) fn archive_timeline_summary(&self, data: &GameData) -> ArchiveTimelineSummary {
        ArchiveTimelineSummary {
            recent_milestones: self
                .progression
                .journal_milestones
                .iter()
                .rev()
                .take(ARCHIVE_RECENT_MILESTONES)
                .map(|milestone| ArchiveTimelineMilestone {
                    title: milestone.title.clone(),
                    text: milestone.text.clone(),
                })
                .collect(),
            total_brews: self.progression.total_brews,
            known_recipe_count: self.progression.known_recipes.len(),
            experiment_count: self.progression.experiment_log.len(),
            unlocked_route_count: self.progression.unlocked_warps.len(),
            reconstruction_ready: self.can_reconstruct_archive(data),
        }
    }
}

/// Verify the archive requires Ione's delivery and each recovered record.
pub(super) fn validate_archive_record(data: &GameData) -> Result<(), String> {
    const QUEST: &str = "restored_record_for_ione";
    const RECORDS: [&str; 3] = [
        "record_reconciled",
        "eleven_months_restored",
        "the_previous_hand",
    ];
    let mut state = GameplayState::new(data);
    state.progression.completed_quests.extend(
        data.config
            .archive_required_completed_quests
            .iter()
            .filter(|id| id.as_str() != QUEST)
            .cloned(),
    );
    for id in &data.config.archive_required_journal_milestones {
        if !RECORDS.contains(&id.as_str()) {
            state.push_journal_milestone(id, "", "");
        }
    }
    for missing in RECORDS {
        for id in RECORDS {
            if id != missing {
                state.push_journal_milestone(id, "", "");
            }
        }
        state.progression.completed_quests.insert(QUEST.to_owned());
        if state.can_reconstruct_archive(data) {
            return Err(format!(
                "the archive opens without recovered record {missing}"
            ));
        }
        state
            .progression
            .journal_milestones
            .retain(|entry| !RECORDS.contains(&entry.id.as_str()));
    }
    for id in RECORDS {
        state.push_journal_milestone(id, "", "");
    }
    state.progression.completed_quests.remove(QUEST);
    if state.can_reconstruct_archive(data) {
        return Err(format!("the archive opens before {QUEST}"));
    }
    state.progression.completed_quests.insert(QUEST.to_owned());
    if !state.can_reconstruct_archive(data) {
        return Err("the archive stays closed with its complete recovered record".to_owned());
    }
    Ok(())
}
