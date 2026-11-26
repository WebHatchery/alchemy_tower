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

#[derive(Debug)]
pub struct BrewPreview {
    pub item_id: String,
    pub amount: u32,
    pub quality: u32,
    pub mastery_stage: &'static str,
    pub stable: bool,
    pub instability: u32,
    pub destabilized: bool,
}

/// Resolve a setup using embedded base item definitions and brewing rules.
pub fn preview_brew(setup: BrewSetup<'_>) -> Result<BrewPreview, String> {
    let data = data::load_embedded()?;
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
    let ingredients = selected
        .iter()
        .map(|id| {
            data.item(id)
                .cloned()
                .ok_or_else(|| format!("unknown reagent {id}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(id) = setup.catalyst {
        if data.item(id).is_none() {
            return Err(format!("unknown catalyst {id}"));
        }
    }
    let resolution = alchemy::resolve_brew(
        &data,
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
    })
}
