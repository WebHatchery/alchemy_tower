//! Preference behavior on top of the shared toolkit settings.
use alchemy_tower::settings;
use macroquad_toolkit::settings::GameSettings;
use std::sync::Mutex;

// Applying settings changes process-wide toolkit state.
static SETTINGS_TEST: Mutex<()> = Mutex::new(());

#[test]
fn quiet_hud_comes_from_the_shared_settings_flag() {
    let _serial = SETTINGS_TEST.lock().expect("settings test poisoned");
    let mut value = GameSettings::default();
    settings::apply(value.clone());
    assert!(!settings::current().quiet_hud);
    value.set_flag("quiet_hud", true);
    settings::apply(value);
    assert!(settings::current().quiet_hud);
    settings::apply(GameSettings::default());
}

#[test]
fn reduced_motion_overrides_shake_and_freezes_only_cosmetic_time() {
    let _serial = SETTINGS_TEST.lock().expect("settings test poisoned");
    settings::apply(GameSettings {
        reduced_motion: true,
        ..Default::default()
    });
    assert!(!macroquad_toolkit::settings::screen_shake_enabled());
    assert_eq!(settings::effect_time(12.0), 0.0);
    settings::apply(GameSettings::default());
    assert_eq!(settings::effect_time(12.0), 12.0);
    assert!(macroquad_toolkit::settings::screen_shake_enabled());
}
