pub(crate) struct QuestBoardOverlayView {
    pub(crate) title: &'static str,
    pub(crate) tabs: [(&'static str, bool); 3],
    pub(crate) empty_text: &'static str,
    pub(crate) range_text: Option<String>,
    pub(crate) rows: Vec<QuestBoardOverlayEntry>,
    pub(crate) selected: Option<QuestBoardDetail>,
}

pub(crate) struct QuestBoardOverlayEntry {
    pub(crate) title: String,
    pub(crate) ready_to_deliver: bool,
    pub(crate) selected: bool,
}

pub(crate) struct QuestBoardDetail {
    pub(crate) title: String,
    pub(crate) terms: Vec<String>,
    pub(crate) description: String,
    pub(crate) action: Option<&'static str>,
}
