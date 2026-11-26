mod hud;
mod hud_density;
pub(crate) use hud_density::set_quiet_hud;
mod menu_background;
mod menu_screen;
mod overlay_alchemy_actions;
mod overlay_alchemy_effects;
mod overlay_alchemy_formulae;
mod overlay_alchemy_preview;
mod overlay_alchemy_sections;
mod overlay_alchemy_slots;
mod overlay_archive_chrome;
mod overlay_archive_disassembly;
mod overlay_archive_duplication;
mod overlay_archive_experiment_detail;
mod overlay_archive_experiments;
mod overlay_archive_mastery;
mod overlay_archive_morphs;
mod overlay_archive_timeline;
mod overlay_chrome;
mod overlay_dialogue;
mod overlay_dialogue_layout;
mod overlay_ending;
mod overlay_exports;
mod overlay_inventory;
mod overlay_journal_brews;
mod overlay_journal_chrome;
mod overlay_journal_greenhouse;
mod overlay_journal_notes;
mod overlay_journal_rapport;
mod overlay_journal_routes;
mod overlay_layout;
mod overlay_list_detail_layout;
mod overlay_pause;
mod overlay_quest_board;
mod overlay_rune;
mod overlay_shop;
mod overlay_shop_layout;
mod overlay_sleep_flash;
mod panels;
mod prompts;
mod text;
mod touch_controls;
mod widgets;
mod world_entity_markers;
mod world_exports;
mod world_marker_plates;
mod world_markers;
mod world_scene;

pub(crate) use crate::archive_layout::{archive_next_rect, archive_previous_rect};
pub(crate) use hud::{draw_hud_view, hud_potion_slot_rect};
pub(crate) use menu_screen::draw_menu_screen;
pub(crate) use overlay_dialogue_layout::DialogueLayout;
pub(crate) use overlay_exports::{
    draw_alchemy_action_buttons, draw_alchemy_formulae_panel_view,
    draw_alchemy_materials_panel_view, draw_alchemy_preview_panel_view,
    draw_alchemy_slots_panel_view, draw_archive_disassembly_section_view,
    draw_archive_duplication_section_view, draw_archive_experiments_section_view,
    draw_archive_mastery_section_view, draw_archive_morphs_section_view, draw_archive_tabs,
    draw_archive_timeline_section_view, draw_brew_bubble_effect, draw_dialogue_overlay_view,
    draw_ending_overlay_view, draw_inventory_overlay_view, draw_journal_brews_tab_view,
    draw_journal_detail_box, draw_journal_footer, draw_journal_greenhouse_tab_view,
    draw_journal_notes_tab_view, draw_journal_rapport_tab_view, draw_journal_routes_tab_view,
    draw_journal_row, draw_journal_section_box, draw_journal_section_title, draw_journal_tabs,
    draw_overlay_section_box, draw_overlay_section_title, draw_overlay_tab, draw_pause_overlay,
    draw_quest_board_overlay_view, draw_rune_overlay_view, draw_selected_experiment_record_view,
    draw_shop_overlay_view, draw_sleep_flash_overlay_view,
};
/// The herb-detail and recorded-note layout numbers, for the guards that keep
/// those blocks inside their boxes. Only the tests need them; the renderers
/// have them in scope already.
#[cfg(test)]
pub(crate) use overlay_exports::{
    note_detail_top, HERB_DETAIL_BLOCK_GAP, HERB_DETAIL_LINE_HEIGHT, HERB_DETAIL_TOP_GAP,
    HERB_LINE_STEP, HERB_ROW_STEP, NOTES_BOTTOM_MARGIN, NOTE_DETAIL_LINE_HEIGHT,
};
use overlay_layout::standard_overlay_panel_rect;
pub(crate) use overlay_layout::{
    archive_filter_rect, archive_list_entry_rect, overlay_close_rect, overlay_primary_action_rect,
    standard_overlay_entry_rect,
};
pub(crate) use overlay_list_detail_layout::ListDetailLayout;
pub(crate) use overlay_shop_layout::ShopLayout;
pub(crate) use panels::{
    draw_overlay_backdrop, draw_overlay_close_control, draw_overlay_footer,
    draw_overlay_primary_action, draw_overlay_subtitle, draw_panel, draw_panel_frame,
};
pub(crate) use prompts::{draw_interaction_prompt, interaction_prompt_rect};
pub(crate) use text::draw_missing_area_message;
use text::{draw_wrapped_text, truncate_text_to_width};
pub(crate) use touch_controls::{
    draw_touch_controls, touch_inventory_rect, touch_journal_rect, touch_move_down_rect,
    touch_move_left_rect, touch_move_right_rect, touch_move_up_rect, touch_pause_rect,
};
pub(crate) use widgets::draw_action_button;
use widgets::{draw_item_selection_card, draw_selection_card, draw_state_banner};
pub(crate) use world_exports::{
    draw_area_background, draw_area_blockers, draw_environment_overlay_view,
    draw_gather_node_world_marker, draw_npc_world_marker, draw_phase1_story_flourishes_view,
    draw_player_world_marker, draw_station_world_marker, draw_warp_marker,
};
