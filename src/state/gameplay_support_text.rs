//! Resolves gameplay labels and the bottle-quality ordering.

use crate::content::{ui_copy, QUALITY_BAND_KEYS};

pub(super) fn quality_band_rank(band: &str) -> u8 {
    QUALITY_BAND_KEYS
        .iter()
        .position(|key| band == ui_copy(key))
        .unwrap_or_default() as u8
}

pub(super) fn planter_stage_label(growth_days: u32, total_days: u32) -> &'static str {
    if growth_days == 0 {
        ui_copy("planter_stage_seeded")
    } else if growth_days >= total_days {
        ui_copy("planter_stage_ripe")
    } else if growth_days * 2 >= total_days {
        ui_copy("planter_stage_budding")
    } else {
        ui_copy("planter_stage_sprouting")
    }
}
