//! Passes the active archive page and inspector to the renderer.

use super::GameplayState;
use crate::data::GameData;
use crate::ui::ListDetailLayout;

impl GameplayState {
    pub(super) fn draw_archive_overlay(&self, data: &GameData) {
        let rows = ListDetailLayout::with_tabs().visible_rows();
        let view = self.archive_overlay_view(data, rows);
        crate::ui::draw_archive_overlay_view(&view, self.ui.archive_detail_page);
    }
}
