//! Tower preferences: the shared toolkit settings plus the Quiet HUD flag,
//! edited on the shared settings page (macroquad_toolkit::menu).
use macroquad_toolkit::settings::{GameSettings, SettingsFeatures, SettingsToggle};
use std::cell::RefCell;

const GAME: &str = "alchemy_tower";
const QUIET_HUD: SettingsToggle = SettingsToggle {
    key: "quiet_hud",
    label: "Quiet HUD",
    default: false,
};

#[derive(Clone, Debug, Default)]
pub struct Preferences {
    pub common: GameSettings,
    pub quiet_hud: bool,
}

thread_local! {
    static CURRENT: RefCell<Preferences> = RefCell::new(Preferences::default());
}
pub fn current() -> Preferences {
    CURRENT.with(|value| value.borrow().clone())
}

/// Adopt settings saved by the shared settings page.
pub fn apply(common: GameSettings) {
    common.apply_effects();
    let quiet_hud = common.flag(QUIET_HUD.key, QUIET_HUD.default);
    crate::ui::set_quiet_hud(quiet_hud);
    CURRENT.with(|current| *current.borrow_mut() = Preferences { common, quiet_hud });
}

/// Install the shared menu with this game's settings rows and apply them.
pub fn install() {
    let common = macroquad_toolkit::menu::install(
        GAME,
        SettingsFeatures {
            fullscreen: true,
            effects: true,
            show_fps: true,
            ..Default::default()
        },
    );
    macroquad_toolkit::menu::set_toggles(&[QUIET_HUD]);
    apply(common);
}

/// Freeze cosmetic animation while simulation and status changes continue.
pub fn effect_time(time: f32) -> f32 {
    if macroquad_toolkit::settings::reduced_motion_enabled() {
        0.0
    } else {
        time
    }
}
