//! Builds a paged list and inspector for the selected archive tab.

use super::gameplay_overlay_window::paged_window;
use super::GameplayState;
use crate::content::{ui_copy, ui_format};
use crate::data::GameData;
use crate::view_models::archive::{ArchiveListRow, ArchiveOverlayView, ArchiveSection};

impl GameplayState {
    pub(super) fn archive_overlay_view(&self, data: &GameData, rows: usize) -> ArchiveOverlayView {
        let mut action = self.archive_action_label(data).map(str::to_owned);
        let section = match self.archive_tab_id() {
            "timeline" => self.archive_timeline_pane(data, rows),
            "experiments" => {
                let records = self.archive_experiments_section_view(data, rows);
                action = Some(records.filter_text.clone());
                experiment_pane(records)
            }
            "mastery" => self.archive_mastery_pane(data, rows),
            "morphs" => self.archive_morphs_pane(data, rows),
            "disassembly" => self.archive_disassembly_pane(data, rows),
            _ => self.archive_duplication_pane(data, rows),
        };
        ArchiveOverlayView {
            title: ui_copy("overlay_archive_title"),
            tabs: self
                .archive_tabs()
                .iter()
                .map(|tab| archive_tab_label(tab))
                .collect(),
            selected_tab: self.ui.archive_tab,
            section,
            action,
        }
    }

    fn archive_timeline_pane(&self, data: &GameData, rows: usize) -> ArchiveSection {
        let view = self.archive_timeline_section_view(data);
        let total = view.recent_milestones.len() + 1;
        let selected = self.archive_selected_index(total);
        let (start, page_text) = paged_window(selected, total, rows);
        let row_titles = std::iter::once(view.status_title.clone()).chain(
            view.recent_milestones
                .iter()
                .map(|milestone| milestone.title.clone()),
        );
        let (detail_title, notes) = match selected {
            0 => (view.status_title, view.status_lines),
            index => {
                let milestone = &view.recent_milestones[index - 1];
                (milestone.title.clone(), vec![milestone.text.clone()])
            }
        };
        ArchiveSection {
            title: view.title,
            page_text,
            rows: row_titles
                .enumerate()
                .skip(start)
                .take(rows)
                .map(|(index, title)| row(title, index == selected, true))
                .collect(),
            detail_title,
            facts: vec![view.reconstruction_text],
            notes,
        }
    }

    fn archive_disassembly_pane(&self, data: &GameData, rows: usize) -> ArchiveSection {
        let view = self.archive_disassembly_section_view(data, rows);
        let Some(selected) = view.entries.iter().find(|entry| entry.selected) else {
            return empty_pane(view.title, view.empty_text);
        };
        let details = [selected.detail.clone(), view.selected_inputs_title]
            .into_iter()
            .chain(view.selected_inputs)
            .chain(std::iter::once(view.help_text))
            .collect();
        ArchiveSection {
            title: view.title,
            page_text: view.page_text,
            detail_title: selected.title.clone(),
            facts: vec![ui_format(
                "overlay_archive_disassembly_bottle",
                &[("item", &selected.title), ("count", &selected.meta)],
            )],
            notes: details,
            rows: view
                .entries
                .into_iter()
                .map(|entry| row(entry.title, entry.selected, true))
                .collect(),
        }
    }

    fn archive_duplication_pane(&self, data: &GameData, rows: usize) -> ArchiveSection {
        let view = self.archive_duplication_section_view(data, rows);
        let Some(cost) = view.detail else {
            return empty_pane(view.title, view.empty_text);
        };
        let mut notes: Vec<String> = view
            .entries
            .iter()
            .find(|entry| entry.selected)
            .map(|entry| vec![entry.meta.clone(), entry.detail.clone()])
            .unwrap_or_default();
        notes.push(view.help_text);
        ArchiveSection {
            title: view.title,
            page_text: view.page_text,
            detail_title: cost.target_text,
            facts: vec![
                cost.coin_text,
                cost.catalyst_text,
                ui_format(
                    "overlay_archive_balance",
                    &[("coins", &self.coins.to_string())],
                ),
            ],
            notes,
            rows: view
                .entries
                .into_iter()
                .map(|entry| row(entry.title, entry.selected, entry.enabled))
                .collect(),
        }
    }

    fn archive_mastery_pane(&self, data: &GameData, rows: usize) -> ArchiveSection {
        let view = self.archive_mastery_section_view(data, rows);
        let Some(detail) = view.detail else {
            return empty_pane(view.title, view.empty_text);
        };
        let selected = view.entries.iter().find(|entry| entry.selected);
        let notes = selected
            .into_iter()
            .flat_map(|entry| [entry.detail.clone(), entry.meta.clone()])
            .chain(detail.last_attempt_text)
            .chain(detail.traits_text)
            .chain(std::iter::once(detail.lore_note))
            .collect();
        ArchiveSection {
            title: view.title,
            page_text: view.page_text,
            detail_title: detail.title,
            facts: std::iter::once(detail.stage_text)
                .chain(detail.best_result_text)
                .collect(),
            notes,
            rows: view
                .entries
                .into_iter()
                .map(|entry| row(entry.title, entry.selected, true))
                .collect(),
        }
    }

    fn archive_morphs_pane(&self, data: &GameData, rows: usize) -> ArchiveSection {
        let view = self.archive_morphs_section_view(data, rows);
        let Some(detail) = view.detail else {
            return empty_pane(view.title, view.empty_text);
        };
        let Some(selected) = view.entries.iter().find(|entry| entry.selected) else {
            return empty_pane(view.title, view.empty_text);
        };
        let notes = detail
            .targets
            .into_iter()
            .flat_map(|target| [target.title, target.conditions])
            .chain(std::iter::once(selected.detail.clone()))
            .collect();
        ArchiveSection {
            title: view.title,
            page_text: view.page_text,
            detail_title: selected.title.clone(),
            facts: std::iter::once(selected.meta.clone())
                .chain(detail.last_morph_text)
                .collect(),
            notes,
            rows: view
                .entries
                .into_iter()
                .map(|entry| row(entry.title, entry.selected, true))
                .collect(),
        }
    }
}

fn experiment_pane(
    view: crate::view_models::archive::ArchiveExperimentsSectionView,
) -> ArchiveSection {
    let Some(record) = view.selected_record else {
        return empty_pane(view.title, view.empty_text);
    };
    let mut notes = vec![record.catalyst_text, record.morph_text];
    if let Some(entry) = view.entries.iter().find(|entry| entry.selected) {
        notes.extend([entry.detail.clone(), entry.meta.clone()]);
    }
    if let Some(memory) = record.recipe_memory {
        notes.extend([memory.mastery_text, memory.memory_text, memory.detail_text]);
    }
    ArchiveSection {
        title: view.title,
        page_text: view.page_text,
        detail_title: record.output_text,
        facts: vec![record.quality_text, record.result_text],
        notes,
        rows: view
            .entries
            .into_iter()
            .map(|entry| row(entry.title, entry.selected, true))
            .collect(),
    }
}

fn empty_pane(title: String, message: String) -> ArchiveSection {
    ArchiveSection {
        title,
        notes: vec![message],
        ..ArchiveSection::default()
    }
}

fn row(title: String, selected: bool, enabled: bool) -> ArchiveListRow {
    ArchiveListRow {
        title,
        selected,
        enabled,
    }
}

fn archive_tab_label(tab: &str) -> &'static str {
    ui_copy(match tab {
        "timeline" => "overlay_archive_tab_timeline",
        "experiments" => "overlay_archive_tab_experiments",
        "mastery" => "overlay_archive_tab_mastery",
        "morphs" => "overlay_archive_tab_morphs",
        "disassembly" => "overlay_archive_tab_disassembly",
        _ => "overlay_archive_tab_duplication",
    })
}
