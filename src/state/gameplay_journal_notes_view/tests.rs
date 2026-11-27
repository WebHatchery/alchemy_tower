use super::GameplayState;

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
    for index in 0..state.progression.journal_milestones.len() {
        state.ui.journal_index = index;
        let expected = &state.progression.journal_milestones
            [state.progression.journal_milestones.len() - 1 - index];
        let view = state.journal_notes_tab_view(&data);
        let selected = view
            .note_rows
            .iter()
            .find(|row| row.selected)
            .expect("each recorded milestone should be selectable");
        assert_eq!(
            selected.title, expected.title,
            "selected milestone at {index}"
        );
        assert_eq!(
            view.note_detail.as_deref(),
            Some(expected.text.as_str()),
            "recorded text at {index}"
        );
    }
}
