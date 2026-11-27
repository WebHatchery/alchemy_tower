//! Formats feedback from journal controls.

use crate::content::ui_text;

pub(super) fn closed_journal() -> String {
    ui_text().statuses.closed_journal.clone()
}
