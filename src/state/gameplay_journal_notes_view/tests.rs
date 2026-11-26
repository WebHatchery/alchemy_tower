use super::{GameplayState, VISIBLE_NOTE_ROWS};

/// Seed a state with every beat the game can record, which is what a
/// finished campaign's journal holds.
fn full_record(data: &crate::data::GameData) -> GameplayState {
    let mut state = GameplayState::new(data);
    for quest in &data.quests {
        for milestone in &quest.completion_milestones {
            state.push_journal_milestone(&milestone.id, &milestone.title, &milestone.text);
        }
    }
    for recipe in &data.recipes {
        for milestone in &recipe.discovery_milestones {
            state.push_journal_milestone(&milestone.id, &milestone.title, &milestone.text);
        }
    }
    for area in &data.areas {
        for target in &area.apply_targets {
            for milestone in &target.completion_milestones {
                state.push_journal_milestone(&milestone.id, &milestone.title, &milestone.text);
            }
        }
    }
    state
}

/// The finding this pass exists for. The notes tab drew the **last five**
/// recorded beats and nothing else, and the archive's timeline the last
/// seven — so of the fifty-odd beats the game authors, averaging about 240
/// characters each, everything but the tail was written into the player's
/// own journal and then permanently out of reach.
#[test]
fn every_recorded_note_can_be_read_again() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = full_record(&data);
    let total = state.progression.journal_milestones.len();
    assert!(
        total > VISIBLE_NOTE_ROWS * 3,
        "this only proves anything with a record several pages long, got {total}"
    );

    let mut seen = std::collections::HashSet::new();
    for index in 0..total {
        state.ui.journal_index = index;
        let view = state.journal_notes_tab_view(&data);
        assert!(
            view.note_rows.len() <= VISIBLE_NOTE_ROWS,
            "{} rows drawn at index {index}",
            view.note_rows.len()
        );
        assert!(
            view.note_rows.iter().any(|row| row.selected),
            "nothing selected at index {index}"
        );
        assert!(
            view.note_detail.is_some_and(|text| !text.is_empty()),
            "the selected note at {index} has no words behind it"
        );
        let selected_title = view
            .note_rows
            .into_iter()
            .find(|row| row.selected)
            .map(|row| row.title)
            .expect("something is selected");
        seen.insert(selected_title);
    }

    let titles = state
        .progression
        .journal_milestones
        .iter()
        .map(|milestone| milestone.title.clone())
        .collect::<std::collections::HashSet<_>>();
    let unreachable = titles.difference(&seen).cloned().collect::<Vec<_>>();
    assert!(
        unreachable.is_empty(),
        "recorded beats the journal can never show again: {unreachable:#?}"
    );
}

/// The section only says how much is out of sight when something is.
#[test]
fn the_count_appears_only_when_the_record_is_longer_than_the_box() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let full = full_record(&data);
    assert!(
        full.journal_notes_tab_view(&data).note_range_text.is_some(),
        "a full record needs a count"
    );

    let fresh = GameplayState::new(&data);
    assert!(
        fresh.progression.journal_milestones.len() <= VISIBLE_NOTE_ROWS,
        "a new game starts with a short record, or this proves nothing"
    );
    assert!(
        fresh
            .journal_notes_tab_view(&data)
            .note_range_text
            .is_none(),
        "a short record should not claim anything is hidden"
    );
}
