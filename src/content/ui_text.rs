//! Loads and formats the authored interface copy.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use serde::Deserialize;

use macroquad_toolkit::data_loader::load_embedded_json_labeled;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UiText {
    pub(crate) statuses: StatusText,
    pub(crate) prompts: PromptText,
    pub(crate) overlays: OverlayText,
    pub(crate) touch_controls: TouchControlText,
    #[serde(default)]
    pub(crate) copy: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StatusText {
    pub(crate) closed_alchemy: String,
    pub(crate) closed_shop: String,
    pub(crate) closed_rune: String,
    pub(crate) closed_archive: String,
    pub(crate) closed_journal: String,
    pub(crate) closed_quest_board: String,
    pub(crate) closed_inventory: String,
    pub(crate) open_journal: String,
    pub(crate) open_alchemy: String,
    pub(crate) reading_quest_board: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PromptText {
    pub(crate) open_alchemy: String,
    pub(crate) sleep_in_bed: String,
    pub(crate) browse_shop: String,
    pub(crate) open_rune_workshop: String,
    pub(crate) reconstruct_archives: String,
    pub(crate) focus_observatory: String,
    pub(crate) read_request_board: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OverlayText {
    pub(crate) alchemy_subtitle: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TouchControlText {
    pub(crate) up: String,
    pub(crate) left: String,
    pub(crate) right: String,
    pub(crate) down: String,
    pub(crate) inventory: String,
    pub(crate) journal: String,
    pub(crate) pause: String,
}

impl UiText {
    fn fallback() -> Self {
        Self {
            statuses: StatusText {
                closed_alchemy: "[missing ui_text.statuses.closed_alchemy]".to_owned(),
                closed_shop: "[missing ui_text.statuses.closed_shop]".to_owned(),
                closed_rune: "[missing ui_text.statuses.closed_rune]".to_owned(),
                closed_archive: "[missing ui_text.statuses.closed_archive]".to_owned(),
                closed_journal: "[missing ui_text.statuses.closed_journal]".to_owned(),
                closed_quest_board: "[missing ui_text.statuses.closed_quest_board]".to_owned(),
                closed_inventory: "[missing ui_text.statuses.closed_inventory]".to_owned(),
                open_journal: "[missing ui_text.statuses.open_journal]".to_owned(),
                open_alchemy: "[missing ui_text.statuses.open_alchemy]".to_owned(),
                reading_quest_board: "[missing ui_text.statuses.reading_quest_board]".to_owned(),
            },
            prompts: PromptText {
                open_alchemy: "[missing ui_text.prompts.open_alchemy]".to_owned(),
                sleep_in_bed: "[missing ui_text.prompts.sleep_in_bed]".to_owned(),
                browse_shop: "[missing ui_text.prompts.browse_shop]".to_owned(),
                open_rune_workshop: "[missing ui_text.prompts.open_rune_workshop]".to_owned(),
                reconstruct_archives: "[missing ui_text.prompts.reconstruct_archives]".to_owned(),
                focus_observatory: "[missing ui_text.prompts.focus_observatory]".to_owned(),
                read_request_board: "[missing ui_text.prompts.read_request_board]".to_owned(),
            },
            overlays: OverlayText {
                alchemy_subtitle: "[missing ui_text.overlays.alchemy_subtitle]".to_owned(),
            },
            touch_controls: TouchControlText {
                up: "[missing ui_text.touch_controls.up]".to_owned(),
                left: "[missing ui_text.touch_controls.left]".to_owned(),
                right: "[missing ui_text.touch_controls.right]".to_owned(),
                down: "[missing ui_text.touch_controls.down]".to_owned(),
                inventory: "[missing ui_text.touch_controls.inventory]".to_owned(),
                journal: "[missing ui_text.touch_controls.journal]".to_owned(),
                pause: "[missing ui_text.touch_controls.pause]".to_owned(),
            },
            copy: HashMap::new(),
        }
    }
}

pub(crate) fn ui_text() -> &'static UiText {
    static TEXT: OnceLock<UiText> = OnceLock::new();
    TEXT.get_or_init(|| {
        load_ui_text().unwrap_or_else(|error| {
            eprintln!("Failed to load embedded ui_text.json: {error}");
            UiText::fallback()
        })
    })
}

pub(super) fn load_ui_text() -> Result<UiText, String> {
    load_embedded_json_labeled(
        "ui_text.json",
        macroquad_toolkit::include_json_str!("../../assets/data/ui_text.json"),
    )
}

pub(crate) fn ui_copy(key: &str) -> &'static str {
    static MISSING_COPY: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    ui_text()
        .copy
        .get(key)
        .map(String::as_str)
        .unwrap_or_else(|| {
            let cache = MISSING_COPY.get_or_init(|| Mutex::new(HashMap::new()));
            let Ok(mut missing_copy) = cache.lock() else {
                return missing_ui_copy(key);
            };
            *missing_copy
                .entry(key.to_owned())
                .or_insert_with(|| missing_ui_copy(key))
        })
}

pub(crate) fn ui_copy_optional(key: &str) -> Option<&'static str> {
    ui_text().copy.get(key).map(String::as_str)
}

pub(crate) fn ui_format(key: &str, replacements: &[(&str, &str)]) -> String {
    let mut text = ui_copy(key).to_owned();
    for (name, value) in replacements {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

fn missing_ui_copy(key: &str) -> &'static str {
    Box::leak(format!("[missing ui copy: {key}]").into_boxed_str())
}

/// Browser prompts must name an on-screen action, not a keyboard binding that
/// a touch-only player cannot produce. Keep this to the instructional copy
/// families so story prose remains free to use ordinary words like "enter".
pub(super) fn validate_touch_prompts(ui: &UiText) -> Result<(), String> {
    let keyboard_placeholders = [
        "{interact}",
        "{alchemy}",
        "{journal}",
        "{save}",
        "{load}",
        "{quick_potions}",
        "{confirm}",
        "{cancel}",
        "{select}",
        "{switch}",
        "{sort}",
        "{filter}",
        "{close}",
    ];
    let keyboard_copy = ui
        .copy
        .iter()
        .filter(|(key, _)| {
            key.starts_with("tutorial_")
                || key.starts_with("world_prompt_")
                || key.starts_with("overlay_")
                || key.starts_with("quests_dialogue_footer_")
                || key.as_str() == "pause_resume_hint"
        })
        .filter(|(_, text)| {
            keyboard_placeholders
                .iter()
                .any(|placeholder| text.contains(placeholder))
        })
        .map(|(key, text)| format!("{key}: {text}"))
        .collect::<Vec<_>>();

    if keyboard_copy.is_empty() {
        return Ok(());
    }
    Err(format!(
        "touch prompts use keyboard bindings: {}",
        keyboard_copy.join(", ")
    ))
}
