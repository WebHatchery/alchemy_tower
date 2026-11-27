//! Formats feedback from rune overlay controls.

use crate::content::ui_text;

pub(super) fn closed() -> String {
    ui_text().statuses.closed_rune.clone()
}
