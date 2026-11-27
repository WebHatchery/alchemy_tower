//! Defines overlay interaction and selection state.

pub(super) const ARCHIVE_TABS: [&str; 6] = [
    "timeline",
    "experiments",
    "mastery",
    "morphs",
    "disassembly",
    "duplication",
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum JournalColumn {
    #[default]
    Route,
    Herb,
}

#[derive(Clone, Debug, Default)]
pub(super) struct OverlayState {
    pub(super) journal_tab: usize,
    /// The routes and herb shelves have independent selections. A single
    /// cursor made browsing one column silently move the other one too.
    pub(super) journal_route_index: usize,
    pub(super) journal_herb_index: usize,
    pub(super) journal_column: JournalColumn,
    pub(super) journal_access_page: usize,
    /// Selection for the journal tabs that have one shared list and detail.
    pub(super) journal_index: usize,
    pub(super) inventory_index: usize,
    pub(super) shop_buy_tab: bool,
    pub(super) shop_index: usize,
    pub(super) dialogue_page: usize,
    pub(super) board_tab: BoardTab,
    pub(super) board_index: usize,
    pub(super) rune_index: usize,
    pub(super) archive_tab: usize,
    pub(super) archive_index: usize,
    pub(super) archive_detail_page: usize,
    pub(super) archive_experiment_filter: ArchiveExperimentFilter,
    pub(super) current: Option<OverlayScreen>,
    pub(super) inventory_sort_mode: InventorySortMode,
    /// Which page of the epilogue the ending overlay is showing. The panel is a
    /// fixed box, so the beats a player earned are read a few at a time rather
    /// than the top three standing in for all twelve.
    pub(super) ending_page: usize,
}

impl OverlayState {
    pub(super) fn new_gameplay() -> Self {
        Self {
            shop_buy_tab: true,
            inventory_sort_mode: InventorySortMode::Priority,
            archive_experiment_filter: ArchiveExperimentFilter::All,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum OverlayScreen {
    Journal,
    QuestBoard,
    Shop,
    Rune,
    Archive,
    Ending,
    Dialogue(String),
    Alchemy,
    Inventory,
}

impl OverlayScreen {
    pub(super) fn uses_window_coordinates(&self) -> bool {
        matches!(
            self,
            Self::Shop | Self::Dialogue(_) | Self::Rune | Self::QuestBoard | Self::Archive
        )
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum BoardTab {
    #[default]
    Available,
    Active,
    Locked,
}

impl BoardTab {
    pub(super) const ALL: [Self; 3] = [Self::Available, Self::Active, Self::Locked];

    pub(super) fn label_key(self) -> &'static str {
        match self {
            Self::Available => "overlay_quest_available",
            Self::Active => "overlay_quest_active",
            Self::Locked => "overlay_quest_locked",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum InventorySortMode {
    #[default]
    Priority,
    Type,
    Name,
}

impl InventorySortMode {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Priority => Self::Type,
            Self::Type => Self::Name,
            Self::Name => Self::Priority,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Priority => "priority",
            Self::Type => "type",
            Self::Name => "name",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ArchiveExperimentFilter {
    #[default]
    All,
    Stable,
    Unstable,
}

impl ArchiveExperimentFilter {
    pub(super) fn next(self) -> Self {
        match self {
            Self::All => Self::Stable,
            Self::Stable => Self::Unstable,
            Self::Unstable => Self::All,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Stable => "stable",
            Self::Unstable => "unstable",
        }
    }
}
