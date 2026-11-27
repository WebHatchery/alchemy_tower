//! Owns runtime sound loading and playback for game events.

use crate::data::AreaDefinition;
use macroquad::audio::Sound;

#[cfg(not(target_arch = "wasm32"))]
#[path = "audio_loading.rs"]
mod audio_loading;
#[path = "audio_playback.rs"]
mod audio_playback;

#[cfg(not(target_arch = "wasm32"))]
use self::audio_loading::{load_generated_asset_pack, load_variations};
use self::audio_playback::play_random;

#[path = "audio_manifest.rs"]
mod audio_manifest;

pub(crate) use self::audio_manifest::{validate_audio_files, validate_footstep_sets};

pub(crate) struct AudioAssets {
    footstep_stone: Vec<Sound>,
    footstep_dirt_path: Vec<Sound>,
    footstep_greenhouse: Vec<Sound>,
    footstep_sand: Vec<Sound>,
    footstep_shore: Vec<Sound>,
    footstep_gravel: Vec<Sound>,
    footstep_leaf: Vec<Sound>,
    gather_pickup: Vec<Sound>,
    alchemy_open: Vec<Sound>,
    alchemy_stir: Vec<Sound>,
    brew_success: Vec<Sound>,
    brew_collapse: Vec<Sound>,
    journal_note: Vec<Sound>,
    work_landed: Vec<Sound>,
    route_restored: Vec<Sound>,
    collapse_home: Vec<Sound>,
}

impl AudioAssets {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn without_sounds() -> Self {
        Self {
            footstep_stone: Vec::new(),
            footstep_dirt_path: Vec::new(),
            footstep_greenhouse: Vec::new(),
            footstep_sand: Vec::new(),
            footstep_shore: Vec::new(),
            footstep_gravel: Vec::new(),
            footstep_leaf: Vec::new(),
            gather_pickup: Vec::new(),
            alchemy_open: Vec::new(),
            alchemy_stir: Vec::new(),
            brew_success: Vec::new(),
            brew_collapse: Vec::new(),
            journal_note: Vec::new(),
            work_landed: Vec::new(),
            route_restored: Vec::new(),
            collapse_home: Vec::new(),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) async fn load() -> Result<Self, String> {
        let asset_pack = match load_generated_asset_pack().await {
            Ok(pack) => Some(pack),
            Err(error) => {
                eprintln!(
                    "Generated asset pack was not loaded for audio; using loose asset files instead: {error}"
                );
                None
            }
        };

        Ok(Self {
            footstep_stone: load_variations(audio_manifest::FOOTSTEP_STONE, asset_pack.as_ref())
                .await?,
            footstep_dirt_path: load_variations(
                audio_manifest::FOOTSTEP_DIRT_PATH,
                asset_pack.as_ref(),
            )
            .await?,
            footstep_sand: load_variations(audio_manifest::FOOTSTEP_SAND, asset_pack.as_ref())
                .await?,
            footstep_shore: load_variations(audio_manifest::FOOTSTEP_SHORE, asset_pack.as_ref())
                .await?,
            footstep_gravel: load_variations(audio_manifest::FOOTSTEP_GRAVEL, asset_pack.as_ref())
                .await?,
            footstep_leaf: load_variations(audio_manifest::FOOTSTEP_LEAF, asset_pack.as_ref())
                .await?,
            footstep_greenhouse: load_variations(
                audio_manifest::FOOTSTEP_GREENHOUSE,
                asset_pack.as_ref(),
            )
            .await?,
            gather_pickup: load_variations(audio_manifest::GATHER_HERB_PICKUP, asset_pack.as_ref())
                .await?,
            alchemy_open: load_variations(
                audio_manifest::ALCHEMY_STATION_OPEN,
                asset_pack.as_ref(),
            )
            .await?,
            alchemy_stir: load_variations(audio_manifest::ALCHEMY_STIR, asset_pack.as_ref())
                .await?,
            brew_success: load_variations(audio_manifest::BREW_SUCCESS, asset_pack.as_ref())
                .await?,
            brew_collapse: load_variations(audio_manifest::BREW_COLLAPSE, asset_pack.as_ref())
                .await?,
            journal_note: load_variations(audio_manifest::JOURNAL_NOTE, asset_pack.as_ref())
                .await?,
            work_landed: load_variations(audio_manifest::WORK_LANDED, asset_pack.as_ref()).await?,
            route_restored: load_variations(audio_manifest::ROUTE_RESTORED, asset_pack.as_ref())
                .await?,
            collapse_home: load_variations(audio_manifest::COLLAPSE_HOME, asset_pack.as_ref())
                .await?,
        })
    }

    pub(crate) fn play_footstep_for_area(&self, area: &AreaDefinition) {
        match area.footstep_sound_set.as_str() {
            "stone" => play_random(&self.footstep_stone, 0.34),
            "greenhouse" => play_random(&self.footstep_greenhouse, 0.30),
            "sand" => play_random(&self.footstep_sand, 0.28),
            "shore" => play_random(&self.footstep_shore, 0.32),
            "gravel" => play_random(&self.footstep_gravel, 0.34),
            "leaf" => play_random(&self.footstep_leaf, 0.30),
            // Field roads and the worn town square are what dirt_path is for,
            // and it stays the default for anything that names nothing.
            _ => play_random(&self.footstep_dirt_path, 0.32),
        }
    }

    pub(crate) fn play_gather_pickup(&self) {
        play_random(&self.gather_pickup, 0.42);
    }

    pub(crate) fn play_alchemy_open(&self) {
        play_random(&self.alchemy_open, 0.42);
    }

    pub(crate) fn play_alchemy_stir(&self) {
        play_random(&self.alchemy_stir, 0.38);
    }

    pub(crate) fn play_brew_result(&self, success: bool) {
        if success {
            play_random(&self.brew_success, 0.48);
        } else {
            play_random(&self.brew_collapse, 0.44);
        }
    }

    /// A beat going into the journal. Quiet on purpose — this fires for every
    /// recorded moment in the game, so it has to survive being heard hundreds
    /// of times.
    pub(crate) fn play_journal_note(&self) {
        play_random(&self.journal_note, 0.30);
    }

    /// Something the valley asked for, finished: a delivered request, a treated
    /// bank, a funded commission. The payoffs the game is arranged around were
    /// silent until now.
    pub(crate) fn play_work_landed(&self) {
        play_random(&self.work_landed, 0.46);
    }

    pub(crate) fn play_route_restored(&self) {
        play_random(&self.route_restored, 0.44);
    }

    /// Running out. Deliberately unresolved — waking at ten having lost the
    /// morning is not a success chime.
    pub(crate) fn play_collapse_home(&self) {
        play_random(&self.collapse_home, 0.42);
    }
}
