//! Runs the game's brewing resolver on base reagents without a game session.

use crate::{alchemy, data};

/// Reagents are listed in slot order, including repeated units.
pub struct BrewSetup<'a> {
    pub station: &'a str,
    pub reagents: &'a [&'a str],
    pub catalyst: Option<&'a str>,
    pub heat: i32,
    pub stirs: u16,
    pub timing: &'a str,
    pub completed_brews: u32,
}

/// Effective quality and synthesis values for a reagent already in stock.
#[derive(Clone, Copy)]
pub struct ReagentQuality {
    pub quality: u8,
    pub weight: u16,
    pub synthesis_value: u16,
}

#[derive(Debug)]
pub struct BrewPreview {
    pub item_id: String,
    pub amount: u32,
    pub quality: u32,
    pub mastery_stage: &'static str,
    pub stable: bool,
    pub instability: u32,
    pub destabilized: bool,
    /// The discovery key used for tracking repeat attempts at an off-book brew.
    pub salvage_signature: Option<String>,
}

/// Resolve a setup using embedded base item definitions and brewing rules.
pub fn preview_brew(setup: BrewSetup<'_>) -> Result<BrewPreview, String> {
    preview_stock_brew(setup, &[])
}

/// Resolve a setup using measured reagent values in slot order. An empty
/// values slice uses the embedded values for every reagent.
pub fn preview_stock_brew(
    setup: BrewSetup<'_>,
    values: &[ReagentQuality],
) -> Result<BrewPreview, String> {
    preview_loaded_brew(&data::load_embedded()?, setup, values)
}

/// Preview a brew against a draft balance configuration and the embedded
/// content catalog. The draft is never written to disk.
pub fn preview_brew_with_config(
    setup: BrewSetup<'_>,
    config_json: &str,
) -> Result<BrewPreview, String> {
    let draft = data::load_content_replacement("game_data_config", config_json)?;
    preview_loaded_brew(&draft, setup, &[])
}

fn preview_loaded_brew(
    data: &data::GameData,
    setup: BrewSetup<'_>,
    values: &[ReagentQuality],
) -> Result<BrewPreview, String> {
    if setup.reagents.len() > alchemy::SLOT_COUNT {
        return Err("too many reagents for the brewing slots".to_owned());
    }
    if !values.is_empty() && values.len() != setup.reagents.len() {
        return Err("each reagent must have a stock value".to_owned());
    }
    let tuning = &data.config.balance.alchemy;
    if !(tuning.min_heat..=tuning.max_heat).contains(&setup.heat) {
        return Err(format!("heat {} is outside the brewing range", setup.heat));
    }
    if setup.completed_brews == u32::MAX {
        return Err("the brew count cannot be incremented".to_owned());
    }
    let station = data
        .stations
        .iter()
        .find(|station| station.id == setup.station)
        .ok_or_else(|| format!("unknown brewing station {}", setup.station))?;
    let selected = setup
        .reagents
        .iter()
        .map(|id| (*id).to_owned())
        .collect::<Vec<_>>();
    let mut ingredients = selected
        .iter()
        .map(|id| {
            data.item(id)
                .cloned()
                .ok_or_else(|| format!("unknown reagent {id}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    for (item, measured) in ingredients.iter_mut().zip(values) {
        if measured.quality > 100 || measured.weight == 0 {
            return Err(format!("invalid reagent quality or weight for {}", item.id));
        }
        item.quality = u32::from(measured.quality);
        item.synthesis_weight = u32::from(measured.weight);
        item.synthesis_value = u32::from(measured.synthesis_value);
    }
    if let Some(id) = setup.catalyst {
        if data.item(id).is_none() {
            return Err(format!("unknown catalyst {id}"));
        }
    }
    let resolution = alchemy::resolve_brew(
        data,
        station,
        &selected,
        &ingredients,
        setup.catalyst,
        setup.heat,
        u32::from(setup.stirs),
        setup.timing,
        setup.completed_brews,
    );
    let stable = resolution.is_stable();
    Ok(BrewPreview {
        item_id: resolution.output_item_id,
        amount: resolution.output_amount,
        quality: resolution.quality_score,
        mastery_stage: resolution.mastery_stage,
        stable,
        instability: resolution.instability,
        destabilized: resolution.destabilized,
        salvage_signature: resolution
            .recipe
            .is_none()
            .then(|| alchemy::salvage_signature(&station.id, &selected)),
    })
}
