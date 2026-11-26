use super::{GameplayState, VISIBLE_HERB_ROWS, VISIBLE_ROUTE_ROWS};

fn seeded_state(data: &crate::data::GameData) -> GameplayState {
    let mut state = GameplayState::new(data);
    state.open_journal_sample(data);
    state
}

/// Both columns draw into fixed boxes with no scrollbar. Emitting more rows
/// than fit is how this tab came to be hiding ten routes and twenty-odd
/// herbs without saying so.
#[test]
fn neither_column_emits_more_rows_than_its_box_holds() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = seeded_state(&data);

    for index in 0..40 {
        state.ui.journal_route_index = index;
        state.ui.journal_herb_index = index;
        let view = state.journal_routes_tab_view(&data);
        assert!(
            view.route_rows.len() <= VISIBLE_ROUTE_ROWS,
            "{} route rows at index {index}",
            view.route_rows.len()
        );
        assert!(
            view.herb_memories.rows.len() <= VISIBLE_HERB_ROWS,
            "{} herb rows at index {index}",
            view.herb_memories.rows.len()
        );
    }
}

/// Walking the list must actually reach the far end of it, and must always
/// show the thing it says is selected.
#[test]
fn walking_the_list_keeps_the_selection_visible_and_reaches_the_end() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = seeded_state(&data);
    let herb_total = state.herb_memories(&data).len();
    assert!(
        herb_total > VISIBLE_HERB_ROWS,
        "this only proves anything with more herbs than fit"
    );

    let mut last_row_seen = String::new();
    for index in 0..herb_total {
        state.ui.journal_route_index = 0;
        state.ui.journal_herb_index = index;
        let view = state.journal_routes_tab_view(&data);
        assert!(
            view.herb_memories.rows.iter().any(|row| row.selected),
            "nothing selected at index {index}"
        );
        assert!(
            view.route_rows.iter().any(|row| row.selected),
            "no route selected at index {index}"
        );
        assert!(view.herb_memories.detail.is_some(), "no detail at {index}");
        if let Some(row) = view.herb_memories.rows.last() {
            last_row_seen = row.title.clone();
        }
    }

    state.ui.journal_herb_index = 0;
    let first = state.journal_routes_tab_view(&data);
    let first_page_last = first
        .herb_memories
        .rows
        .last()
        .map(|row| row.title.clone())
        .unwrap_or_default();
    assert_ne!(
        last_row_seen, first_page_last,
        "walking to the end never moved past the first page"
    );
}

#[test]
fn route_and_herb_columns_keep_independent_selection() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = seeded_state(&data);
    let herb_total = state.herb_memories(&data).len();
    let last_herb_id = state
        .herb_memories(&data)
        .last()
        .expect("seeded shelf should have a last herb")
        .item_id
        .clone();
    assert!(!data.gathering_routes.is_empty());
    assert!(herb_total > 0);

    state.ui.journal_route_index = 0;
    state.ui.journal_herb_index = herb_total - 1;
    let view = state.journal_routes_tab_view(&data);

    assert!(view.route_rows.first().is_some_and(|row| row.selected));
    assert!(view
        .herb_memories
        .rows
        .last()
        .is_some_and(|row| row.selected));
    assert_eq!(
        view.route_detail.as_deref(),
        data.gathering_routes
            .first()
            .map(|route| route.description.as_str())
    );
    assert_eq!(
        view.herb_memories
            .detail
            .as_ref()
            .map(|entry| entry.title.as_str()),
        Some(data.item_name(&last_herb_id))
    );
}

#[test]
fn route_progress_lists_every_locked_destination() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let mut state = seeded_state(&data);
    let mut remaining = state
        .locked_warps(&data)
        .into_iter()
        .map(|warp| warp.id.as_str())
        .collect::<std::collections::HashSet<_>>();
    for route_index in 0..data.gathering_routes.len() {
        state.ui.journal_route_index = route_index;
        state.ui.journal_access_page = 0;
        let page_count = state
            .journal_route_access_warps(&data)
            .len()
            .div_ceil(super::VISIBLE_ACCESS_ROWS);
        for page in 0..page_count {
            state.ui.journal_access_page = page;
            let local = state.journal_route_access_warps(&data);
            for warp in local {
                remaining.remove(warp.id.as_str());
            }
        }
    }
    assert!(
        remaining.is_empty(),
        "unreachable locked routes: {remaining:?}"
    );
}

#[test]
fn the_counts_appear_only_when_something_is_out_of_sight() {
    let data = crate::data::load_embedded().expect("embedded game data should load");
    let seeded = seeded_state(&data);
    let view = seeded.journal_routes_tab_view(&data);
    assert!(view.route_range_text.is_some(), "17 routes need a count");
    assert!(
        view.herb_memories.range_text.is_some(),
        "a full shelf needs a count"
    );

    let empty = GameplayState::new(&data);
    assert!(
        empty
            .journal_routes_tab_view(&data)
            .herb_memories
            .range_text
            .is_none(),
        "an empty shelf should not claim to be hiding anything"
    );
}
