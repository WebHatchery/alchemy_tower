//! Alchemy-specific helpers for recipe matching and brewing outcomes.

mod brewing;
mod fallback;
mod matching;
mod morphs;
mod quality;
mod traits;
mod volatility;

pub(crate) use brewing::{resolve_brew, BrewResolution};
pub(crate) use fallback::SALVAGE_OUTPUT_ITEM_IDS;
pub(crate) use fallback::{salvage_signature, validate_salvage_outputs};
pub(crate) use matching::match_recipe;
pub(crate) use matching::validate_recipe_sequences;
pub(crate) use morphs::validate_bench_requirements;
pub(crate) const SLOT_COUNT: usize = 3;
pub(crate) use quality::{mastery_stage, mastery_threshold, quality_band};
pub(crate) use traits::inherited_traits;

pub use quality::quality_band_rank;
