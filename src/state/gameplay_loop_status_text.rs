//! Formats feedback from exploration controls.

use crate::content::ui_text;

pub(super) fn open_journal() -> String {
    ui_text().statuses.open_journal.clone()
}
