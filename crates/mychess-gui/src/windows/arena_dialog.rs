//! The small windows of the Arena tournaments: the link, the password and
//! the confirmations (spec m8-13, phase c, D3966, D3976).

use iced::Element;
use iced::widget::{button, column, text, text_input};
use mychess_app::AppState;

use super::arena_ui::{
    ARENA_CODE_FIELD_ID, ARENA_OPEN_FIELD_ID, ArenaConfirm, ArenaUi, ArenaUiMessage,
};
use crate::i18n::I18n;
use crate::shell::Message;
use crate::theme;
use crate::widgets::modal::{Card, modal};

/// Id of the window of the link.
pub const ARENA_OPEN_BOX_ID: &str = "arena-open-box";
/// Id of the window of the password.
pub const ARENA_PASSWORD_BOX_ID: &str = "arena-password-box";
/// Id of the confirmation.
pub const ARENA_CONFIRM_BOX_ID: &str = "arena-confirm-box";

fn send(message: ArenaUiMessage) -> Message {
    Message::Arena(message)
}

fn cancel_button<'a>(i18n: &I18n) -> Element<'a, Message> {
    button(text(i18n.tr("dialog-cancel")))
        .style(button::secondary)
        .on_press(send(ArenaUiMessage::Close))
        .into()
}

/// "Open a tournament": a link or an id.
pub fn open<'a>(app: &AppState, ui: &'a ArenaUi, i18n: &I18n) -> Element<'a, Message> {
    let input = text_input(&i18n.tr("arena-open-field"), &ui.input)
        .id(ARENA_OPEN_FIELD_ID)
        .on_input(|t| send(ArenaUiMessage::Input(t)))
        .on_submit(send(ArenaUiMessage::Submit))
        .padding(5);
    let mut body = column![text(i18n.tr("arena-open-field")).size(13), input].spacing(8);
    if let Some(key) = ui.failure(app) {
        body = body.push(text(i18n.tr(key)).size(13).style(text::danger));
    }
    modal(Card {
        id: ARENA_OPEN_BOX_ID,
        title: i18n.tr("arena-open-title"),
        body: body.into(),
        buttons: vec![
            cancel_button(i18n),
            button(text(i18n.tr("arena-open-button")))
                .on_press_maybe(
                    (!ui.input.trim().is_empty()).then_some(send(ArenaUiMessage::Submit)),
                )
                .into(),
        ],
        width: 480.0,
    })
}

/// "Password or entry code": blank is allowed (the server decides, 3.4).
pub fn password<'a>(app: &AppState, ui: &'a ArenaUi, i18n: &I18n) -> Element<'a, Message> {
    let input = text_input(&i18n.tr("arena-password-field"), ui.code.expose())
        .id(ARENA_CODE_FIELD_ID)
        .secure(true)
        .on_input(|t| {
            send(ArenaUiMessage::Code(
                crate::windows::online_ui::Secret::new(t),
            ))
        })
        .on_submit(send(ArenaUiMessage::Submit))
        .padding(5);
    let mut body = column![text(i18n.tr("arena-password-hint")).size(13), input].spacing(8);
    if let Some(key) = ui.failure(app) {
        body = body.push(text(i18n.tr(key)).size(13).style(text::danger));
    }
    modal(Card {
        id: ARENA_PASSWORD_BOX_ID,
        title: i18n.tr("arena-password-title"),
        body: body.into(),
        buttons: vec![
            cancel_button(i18n),
            button(text(i18n.tr("arena-join")))
                .on_press(send(ArenaUiMessage::Submit))
                .into(),
        ],
        width: 480.0,
    })
}

/// A question; Esc and Enter answer "No" (D1478).
pub fn confirm<'a>(kind: ArenaConfirm, i18n: &I18n) -> Element<'a, Message> {
    let mut body = column![].spacing(8);
    match kind {
        ArenaConfirm::Terminate => {
            body = body.push(text(i18n.tr("arena-terminate-confirm")).size(14));
        }
        ArenaConfirm::Quit => {
            body = body.push(text(i18n.tr("arena-quit-confirm")).size(14));
            body = body.push(
                text(i18n.tr("arena-quit-warning"))
                    .size(13)
                    .style(theme::muted_text),
            );
        }
    }
    modal(Card {
        id: ARENA_CONFIRM_BOX_ID,
        title: i18n.tr("arena-confirm-title"),
        body: body.into(),
        buttons: vec![
            button(text(i18n.tr("arena-confirm-no")))
                .style(button::primary)
                .on_press(send(ArenaUiMessage::Confirm(false)))
                .into(),
            button(text(i18n.tr("arena-confirm-yes")))
                .style(button::danger)
                .on_press(send(ArenaUiMessage::Confirm(true)))
                .into(),
        ],
        width: 440.0,
    })
}
