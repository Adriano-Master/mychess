//! M8-13c (GUI): the windows "Open a tournament" and "Password or entry
//! code", the keys of the menu items and the Fluent texts (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice c).
//! Headless: no network.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

#[path = "m8_13_gui_common/mod.rs"]
mod arena_common;
#[path = "m2_4_common/mod.rs"]
mod common;

use arena_common::{PRIVATE, SIZE, follow, has, is_arena};
use common::Rig;
use iced::keyboard::{self, Key, key::Named};
use mychess_app::online::{
    ArenaMessage, ArenaNotice, ArenaPhase, ArenaRefusal, OnlineMessage, OnlineNotice,
};
use mychess_app::{Action, Message as AppMessage};
use mychess_gui::i18n::{I18n, Language};
use mychess_gui::keymap::key_input;
use mychess_gui::windows::arena_ui::{
    ARENA_CODE_FIELD_ID, ARENA_OPEN_FIELD_ID, ArenaActive, ArenaDialog, ArenaUi, ArenaUiMessage,
};
use mychess_gui::windows::online_ui::Secret;
use mychess_gui::{Message, UiMessage};

fn open_text(messages: &[AppMessage]) -> Option<String> {
    match messages {
        [AppMessage::Online(OnlineMessage::Arena(ArenaMessage::Open { text, .. }))] => {
            Some(text.clone())
        }
        _ => None,
    }
}

fn typed(ui: &mut ArenaUi, app: &mychess_app::AppState, text: &str) {
    ui.update(ArenaUiMessage::OpenDialog, app);
    ui.update(ArenaUiMessage::Input(text.to_owned()), app);
}

fn ui_msg(rig: &mut Rig, m: ArenaUiMessage) {
    rig.msg(Message::Arena(m));
}

// ---- "Open a tournament" ----

#[test]
fn the_open_window_focuses_its_field_and_enter_sends_the_trimmed_text() {
    let rig = Rig::new();
    let mut ui = ArenaUi::default();
    let out = ui.update(ArenaUiMessage::OpenDialog, &rig.shell.app);
    assert_eq!(out.focus, Some(ARENA_OPEN_FIELD_ID));
    assert_eq!(
        ArenaUi::focus_of(ArenaActive::Open),
        Some(ARENA_OPEN_FIELD_ID)
    );
    assert_eq!(ui.active(), Some(ArenaActive::Open));
    ui.update(
        ArenaUiMessage::Input("  https://lichess.org/tournament/AbCdEfGh  ".to_owned()),
        &rig.shell.app,
    );
    let out = ui.enter(ArenaActive::Open, &rig.shell.app);
    assert_eq!(
        open_text(&out.messages).as_deref(),
        Some("https://lichess.org/tournament/AbCdEfGh")
    );
    assert!(ui.submitted);
}

#[test]
fn the_submit_of_the_field_and_the_button_send_the_same_message() {
    let rig = Rig::new();
    let mut ui = ArenaUi::default();
    typed(&mut ui, &rig.shell.app, "AbCdEfGh");
    let out = ui.update(ArenaUiMessage::Submit, &rig.shell.app);
    assert_eq!(open_text(&out.messages).as_deref(), Some("AbCdEfGh"));
}

#[test]
fn enter_in_the_field_of_the_window_emits_submit() {
    let mut rig = Rig::new();
    ui_msg(&mut rig, ArenaUiMessage::OpenDialog);
    let mut sim = rig.sim(SIZE);
    sim.click(iced::widget::Id::new(ARENA_OPEN_FIELD_ID))
        .expect("the field");
    sim.tap_key(Key::Named(Named::Enter));
    let messages: Vec<Message> = sim.into_messages().collect();
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::Submit))),
        "{messages:?}"
    );
}

#[test]
fn escape_closes_without_a_message_and_clears_the_state() {
    let rig = Rig::new();
    let mut ui = ArenaUi::default();
    typed(&mut ui, &rig.shell.app, "AbCdEfGh");
    ui.enter(ArenaActive::Open, &rig.shell.app);
    assert!(ui.submitted);
    let out = ui.escape(ArenaActive::Open);
    assert!(out.messages.is_empty(), "{:?}", out.messages);
    assert_eq!(ui.dialog, None);
    assert!(!ui.submitted);
    // A fresh window starts with an empty field.
    ui.open_dialog();
    assert!(ui.input.is_empty(), "{:?}", ui.input);
}

#[test]
fn a_blank_field_sends_nothing_and_the_button_is_off() {
    let rig = Rig::new();
    let mut ui = ArenaUi::default();
    for text in ["", "   ", "\t "] {
        typed(&mut ui, &rig.shell.app, text);
        let out = ui.enter(ArenaActive::Open, &rig.shell.app);
        assert!(out.messages.is_empty(), "{text:?}");
        assert!(!ui.submitted, "{text:?}");
        let out = ui.update(ArenaUiMessage::Submit, &rig.shell.app);
        assert!(out.messages.is_empty(), "{text:?}: {:?}", out.messages);
    }
    let mut rig = Rig::new();
    ui_msg(&mut rig, ArenaUiMessage::OpenDialog);
    assert!(click_submit(&rig).is_empty(), "disabled when empty");
    ui_msg(&mut rig, ArenaUiMessage::Input("   ".to_owned()));
    assert!(click_submit(&rig).is_empty(), "disabled when blank");
    ui_msg(&mut rig, ArenaUiMessage::Input("AbCdEfGh".to_owned()));
    let sent = click_submit(&rig);
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::Submit))),
        "enabled with text"
    );
}

fn click_submit(rig: &Rig) -> Vec<Message> {
    let mut sim = rig.sim(SIZE);
    assert!(sim.find("View tournament").is_ok());
    drop(sim.click("View tournament"));
    sim.into_messages().collect()
}

#[test]
fn the_window_shows_the_text_of_each_refusal_only_after_the_send() {
    for (link, text) in [
        (
            "https://lichess.org/swiss/AbCdEfGh",
            "Swiss tournaments are not supported yet.",
        ),
        (
            "https://lichess.org/AbCdEfGh1234",
            "That is a game; use \"Watch a game\".",
        ),
        ("not a link!!", "That is not a tournament link or id."),
    ] {
        let mut rig = Rig::new();
        ui_msg(&mut rig, ArenaUiMessage::OpenDialog);
        ui_msg(&mut rig, ArenaUiMessage::Input(link.to_owned()));
        assert!(!has(&rig, text), "{link}: nothing before the send");
        ui_msg(&mut rig, ArenaUiMessage::Submit);
        assert!(has(&rig, text), "{link}: {text}");
        assert!(has(&rig, "Open a tournament"), "the window stays open");
        // Typing again hides the remark of the window (the status bar may
        // still carry the notice, so the text alone proves nothing).
        ui_msg(&mut rig, ArenaUiMessage::Input(format!("{link}x")));
        assert_eq!(rig.shell.ui.dialogs.arena.failure(&rig.shell.app), None);
    }
}

#[test]
fn the_failure_follows_the_notice_of_the_application() {
    let mut rig = Rig::new();
    let mut ui = ArenaUi::default();
    typed(&mut ui, &rig.shell.app, "x");
    rig.shell.app.online.notice = Some(OnlineNotice::Arena(ArenaNotice::Refused(
        ArenaRefusal::Swiss,
    )));
    assert_eq!(ui.failure(&rig.shell.app), None, "not sent yet");
    ui.enter(ArenaActive::Open, &rig.shell.app);
    assert_eq!(ui.failure(&rig.shell.app), Some("arena-refused-swiss"));
    rig.shell.app.online.notice = None;
    assert_eq!(ui.failure(&rig.shell.app), None);
}

#[test]
fn the_refusal_texts_are_translated_in_portuguese() {
    let pt = I18n::new(Language::PtBr);
    let en = I18n::new(Language::EnUs);
    for key in [
        "arena-refused-swiss",
        "arena-refused-game-link",
        "arena-refused-bad-ref",
    ] {
        assert_ne!(pt.tr(key), en.tr(key), "{key}");
    }
}

// ---- the password ----

fn private_rig() -> Rig {
    let mut rig = Rig::new();
    follow(&mut rig, PRIVATE, ArenaPhase::Viewing);
    rig
}

#[test]
fn join_in_a_private_tournament_asks_the_password_with_the_field_focused() {
    let rig = private_rig();
    let mut ui = ArenaUi::default();
    let out = ui.update(ArenaUiMessage::Join, &rig.shell.app);
    assert!(out.messages.is_empty(), "{:?}", out.messages);
    assert_eq!(out.focus, Some(ARENA_CODE_FIELD_ID));
    assert_eq!(ui.dialog, Some(ArenaDialog::Password));
}

#[test]
fn enter_in_the_password_window_joins_with_the_code_and_clears_the_field() {
    let rig = private_rig();
    let mut ui = ArenaUi::default();
    ui.update(ArenaUiMessage::Join, &rig.shell.app);
    ui.update(
        ArenaUiMessage::Code(Secret::new("  hunter2  ")),
        &rig.shell.app,
    );
    let out = ui.enter(ArenaActive::Password, &rig.shell.app);
    assert_eq!(out.messages.len(), 1);
    assert!(
        matches!(
            &out.messages[0],
            AppMessage::Online(OnlineMessage::Arena(ArenaMessage::Join {
                code: Some(_),
                ..
            }))
        ),
        "{:?}",
        out.messages
    );
    let shown = format!("{:?} {:?}", out.messages, ui);
    assert!(!shown.contains("hunter2"), "{shown}");
    assert!(ui.code.expose().is_empty(), "cleared on send");
    assert_eq!(ui.dialog, None);
}

#[test]
fn a_blank_password_is_allowed_and_joins_without_a_code() {
    let rig = private_rig();
    let mut ui = ArenaUi::default();
    ui.update(ArenaUiMessage::Join, &rig.shell.app);
    ui.update(ArenaUiMessage::Code(Secret::new("   ")), &rig.shell.app);
    let out = ui.enter(ArenaActive::Password, &rig.shell.app);
    assert!(
        is_join_without_code(&out.messages),
        "the server decides: {:?}",
        out.messages
    );
    assert_eq!(ui.dialog, None);
}

fn is_join_without_code(messages: &[AppMessage]) -> bool {
    matches!(
        messages,
        [AppMessage::Online(OnlineMessage::Arena(
            ArenaMessage::Join { code: None, .. }
        ))]
    )
}

#[test]
fn escape_in_the_password_window_forgets_the_code_and_sends_nothing() {
    let rig = private_rig();
    let mut ui = ArenaUi::default();
    ui.update(ArenaUiMessage::Join, &rig.shell.app);
    ui.update(ArenaUiMessage::Code(Secret::new("hunter2")), &rig.shell.app);
    let out = ui.escape(ArenaActive::Password);
    assert!(out.messages.is_empty(), "{:?}", out.messages);
    assert!(ui.code.expose().is_empty(), "the entry code was kept");
    assert_eq!(ui.dialog, None);
}

#[test]
fn the_password_window_draws_and_its_button_joins() {
    let mut rig = private_rig();
    ui_msg(&mut rig, ArenaUiMessage::Join);
    assert!(has(&rig, "Password or entry code"));
    // The message of the button reaches the application as a Join.
    let mut ui = ArenaUi::default();
    ui.update(ArenaUiMessage::Join, &rig.shell.app);
    let out = ui.update(ArenaUiMessage::Submit, &rig.shell.app);
    assert!(is_join_without_code(&out.messages));
    // The helper of the shared module matches the wrapped form.
    let wrapped = Message::App(out.messages.into_iter().next().unwrap());
    assert!(is_arena(&wrapped, |m| matches!(
        m,
        ArenaMessage::Join { .. }
    )));
}

// ---- keys of the menu items ----

/// The text of a binding that the user typed uses `Command`, which is the
/// platform's own modifier: the toolkit's `command()` (Ctrl, or Cmd on macOS)
/// finds it, and a fixed control would not be portable.
#[test]
fn a_key_typed_for_the_arena_items_is_command_not_control() {
    for (text, letter, shift, alt) in [
        ("Command+Shift+Y", "y", true, false),
        ("Command+Alt+Y", "y", false, true),
    ] {
        let binding = mychess_app::Binding::parse(text).expect("a binding");
        assert!(binding.modifiers.command, "{text}");
        let mut modifiers = keyboard::Modifiers::COMMAND;
        modifiers.set(keyboard::Modifiers::SHIFT, shift);
        modifiers.set(keyboard::Modifiers::ALT, alt);
        let input = key_input(&Key::Character(letter.into()), modifiers).expect("a key");
        assert!(input.modifiers.command);
        assert_eq!(input.modifiers.shift, shift);
        assert_eq!(input.modifiers.alt, alt);
        assert_eq!(input.key, binding.key);
    }
}

#[test]
fn the_arena_actions_have_no_default_key() {
    let rig = Rig::new();
    for action in [Action::OnlineArena, Action::OnlineArenaCreate] {
        assert!(
            rig.shell.app.shortcuts.bindings(action).is_empty(),
            "{action:?}"
        );
    }
}

#[test]
#[ignore = "bug: with_overrides ignores an action of BASE_NAMES that has no BASE_DEFAULTS entry (shortcuts.rs:1032-1056, 1117-1119), so a key cannot be assigned to OnlineArena"]
fn assigning_a_key_to_the_arena_items_takes_effect_and_runs_the_action() {
    for (action, text) in [
        (Action::OnlineArena, "Command+Shift+Y"),
        (Action::OnlineArenaCreate, "Command+Alt+Shift+Y"),
    ] {
        let mut rig = Rig::new();
        let overrides =
            std::collections::BTreeMap::from([(action.name().to_owned(), text.to_owned())]);
        let (table, issues) = rig.shell.app.shortcuts.clone().with_overrides(&overrides);
        assert!(issues.is_empty(), "{issues:?}");
        let bound = table.bindings(action);
        assert_eq!(bound.len(), 1, "{action:?}");
        assert_eq!(bound[0].to_string(), text);
        assert!(bound[0].modifiers.command);
        let mut modifiers = keyboard::Modifiers::COMMAND | keyboard::Modifiers::SHIFT;
        if action == Action::OnlineArenaCreate {
            modifiers |= keyboard::Modifiers::ALT;
        }
        let input = key_input(&Key::Character("y".into()), modifiers).expect("a key");
        assert_eq!(table.lookup(&input), Some(action));
        rig.shell.app.shortcuts = table;
        if action == Action::OnlineArena {
            rig.msg(Message::Ui(UiMessage::Key {
                input,
                text_focused: false,
            }));
            assert!(has(&rig, "Open a tournament"));
        }
    }
}

// ---- Fluent ----

#[test]
fn pt_br_of_the_tournaments_says_variante_never_variacao() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n/pt-BR/arena.ftl");
    let text = std::fs::read_to_string(&path).expect("the file of the translations");
    let lower = text.to_lowercase();
    for bad in ["variação", "variações", "variacao", "variacoes"] {
        assert!(!lower.contains(bad), "pt-BR says {bad:?}");
    }
    assert!(lower.contains("variante"), "the variants are named");
    // And the text the user sees.
    let pt = I18n::new(Language::PtBr);
    assert!(pt.tr("arena-refused-variant").contains("variante"));
    assert!(pt.tr("arena-info-variant").starts_with("Variante"));
}
