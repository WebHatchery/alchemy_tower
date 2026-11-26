pub(crate) struct ShopOverlayView {
    pub(crate) station_name: String,
    pub(crate) balance: String,
    pub(crate) buy_tab_label: String,
    pub(crate) sell_tab_label: String,
    pub(crate) buy_tab_active: bool,
    pub(crate) sort_text: Option<String>,
    pub(crate) range_text: Option<String>,
    pub(crate) empty_text: String,
    pub(crate) selected_note: Option<String>,
    pub(crate) action_label: String,
    pub(crate) previous_label: &'static str,
    pub(crate) next_label: &'static str,
    pub(crate) entries: Vec<ShopOverlayEntry>,
}

pub(crate) struct ShopOverlayEntry {
    pub(crate) item_id: String,
    pub(crate) title: String,
    pub(crate) detail: String,
    pub(crate) meta: String,
    pub(crate) enabled: bool,
    pub(crate) selected: bool,
}
