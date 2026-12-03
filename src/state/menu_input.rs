use crate::data::PlayerGender;
use crate::input::{cancel_pressed, confirm_pressed, rect_clicked};
use crate::menu_layout::{gender_back_rect, gender_choice_rect, title_button_rect};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TitleAction {
    NewGame,
    LoadGame,
    Settings,
    Exit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum GenderAction {
    Back,
    Start(PlayerGender),
}

pub(super) fn selected_title_action() -> Option<TitleAction> {
    if confirm_pressed() || rect_clicked(title_button_rect(0)) {
        return Some(TitleAction::NewGame);
    }

    if rect_clicked(title_button_rect(1)) {
        return Some(TitleAction::LoadGame);
    }

    if rect_clicked(title_button_rect(2)) {
        return Some(TitleAction::Settings);
    }

    rect_clicked(title_button_rect(3)).then_some(TitleAction::Exit)
}

pub(super) fn selected_gender_action() -> Option<GenderAction> {
    if cancel_pressed() || rect_clicked(gender_back_rect()) {
        return Some(GenderAction::Back);
    }
    if confirm_pressed() || rect_clicked(gender_choice_rect(0)) {
        return Some(GenderAction::Start(PlayerGender::Female));
    }
    rect_clicked(gender_choice_rect(1)).then_some(GenderAction::Start(PlayerGender::Male))
}
