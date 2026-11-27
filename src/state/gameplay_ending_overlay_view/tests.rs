use super::GameplayState;
use crate::content::narrative_text;

#[test]
fn epilogue_pages_include_each_earned_beat_once_in_stable_order() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let beats = &narrative_text().epilogue_beats;
    let mut forward = GameplayState::new(&data);
    let mut reverse = GameplayState::new(&data);

    for id in beats.iter().flat_map(|beat| &beat.after_milestones) {
        forward.push_journal_milestone(id, "", "");
    }
    for id in beats
        .iter()
        .rev()
        .flat_map(|beat| beat.after_milestones.iter().rev())
    {
        reverse.push_journal_milestone(id, "", "");
    }

    let pages = forward.epilogue_page_count();
    assert_eq!(pages, reverse.epilogue_page_count());
    let mut seen = Vec::new();
    for page in 0..pages {
        let (shown, _) = forward.epilogue_page(page);
        let (reversed, _) = reverse.epilogue_page(page);
        assert!(shown
            .iter()
            .zip(&reversed)
            .all(|(left, right)| std::ptr::eq(*left, *right)));
        assert_eq!(shown.len(), reversed.len());
        seen.extend(shown);
    }

    assert_eq!(seen.len(), beats.len());
    for beat in beats {
        assert_eq!(
            seen.iter()
                .filter(|entry| std::ptr::eq(**entry, beat))
                .count(),
            1
        );
    }
}
