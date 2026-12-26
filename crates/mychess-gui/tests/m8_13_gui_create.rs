//! M8-13d (GUI): the windows "Create an Arena tournament", "Edit the
//! tournament" and "Tournament created" (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice d).
//! Headless: no network, and the clock of the form is always injected.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

#[path = "m8_13_gui_common/mod.rs"]
mod arena_common;
#[path = "m2_4_common/mod.rs"]
mod common;
#[path = "m8_3_gui_common/mod.rs"]
mod online_common;

use arena_common::{ARENA, STARTED, click, click_opt, follow, has};
use common::Rig;
use mychess_app::online::{
    ArenaFormIssue, ArenaMessage, ArenaPhase, CreatedArena, DraftStart, OnlineMessage,
};
use mychess_app::{Action, Message as AppMessage};
use mychess_gui::windows::arena_ui::{
    ARENA_NAME_FIELD_ID, ArenaActive, ArenaDialog, ArenaFormMessage, ArenaUi, ArenaUiMessage,
};
use mychess_gui::windows::online_ui::Secret;
use mychess_gui::{Message, UiMessage};

/// 2026-10-29 21:25:00 UTC.
const NOW_MS: u64 = 1_793_309_100_000;

fn connected() -> Rig {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    rig
}

/// The creation form open, with the clock of the test.
fn with_form(rig: &mut Rig) {
    rig.msg(Message::Arena(ArenaUiMessage::CreateDialog {
        now_ms: NOW_MS,
    }));
    rig.shell.ui.dialogs.arena.now_ms = NOW_MS;
    rig.sync();
}

fn field(rig: &mut Rig, message: ArenaFormMessage) {
    rig.msg(Message::Arena(ArenaUiMessage::Form(message)));
    rig.sync();
}

// ---- opening the form ----

#[test]
fn the_menu_item_opens_the_form_with_the_name_field_focused() {
    let mut rig = connected();
    rig.msg(Message::Ui(UiMessage::Action(Action::OnlineArenaCreate)));
    rig.sync();
    let ui = &rig.shell.ui.dialogs.arena;
    assert_eq!(ui.dialog, Some(ArenaDialog::Create));
    assert!(!ui.editing);
    assert_eq!(
        ArenaUi::focus_of(ArenaActive::Create),
        Some(ARENA_NAME_FIELD_ID)
    );
    assert!(has(&rig, "Create an Arena tournament"));
    // The shell put the clock of the machine in: the preview can be drawn.
    assert!(ui.now_ms > 0, "the clock of the form was not filled");
}

#[test]
fn the_form_starts_from_the_preferences_of_the_user() {
    let mut rig = connected();
    let mut prefs = rig.shell.app.prefs.online.as_ref().clone();
    prefs.arena_time_secs = 300;
    prefs.arena_increment_secs = 5;
    prefs.arena_minutes = 90;
    prefs.arena_rated = true;
    rig.shell.app.prefs.online = prefs.into();
    with_form(&mut rig);
    let draft = &rig.shell.ui.dialogs.arena.draft;
    assert_eq!(draft.clock_secs, 300);
    assert_eq!(draft.increment_secs, 5);
    assert_eq!(draft.minutes, 90);
    assert!(draft.rated);
    assert!(draft.join_on_create, "the box is on by default (D3946)");
}

#[test]
fn the_preview_and_the_verdict_of_the_pace_are_shown() {
    let mut rig = connected();
    with_form(&mut rig);
    // 10+0 for 60 minutes, starting in 5: about four games each.
    assert!(has(
        &rig,
        "You will be able to play this tournament in MyChess."
    ));
    assert!(
        has(
            &rig,
            "Starts at 2026-10-29 21:30 UTC; ends at 2026-10-29 22:30 UTC. Each player can play about 4 games."
        ),
        "the preview is missing"
    );
    // A pace the Board API does not play warns and still allows creating.
    field(&mut rig, ArenaFormMessage::Clock(60));
    field(&mut rig, ArenaFormMessage::Minutes(20));
    assert!(has(
        &rig,
        "MyChess does not play this pace (under 8 minutes of estimated duration). Others will be able to play; you will only follow it."
    ));
    assert!(!click_opt(&rig, "Create tournament").is_empty());
}

// ---- sending it ----

#[test]
fn the_button_is_off_while_a_field_is_wrong_and_sends_the_form_when_it_is_right() {
    let mut rig = connected();
    with_form(&mut rig);
    // A name of one character is refused by the server: the window says so
    // and the button does nothing.
    field(&mut rig, ArenaFormMessage::Name("L".to_owned()));
    assert!(has(&rig, "The name must have 2 to 30 characters."));
    assert!(
        click_opt(&rig, "Create tournament").is_empty(),
        "a wrong form must not be sent"
    );
    field(&mut rig, ArenaFormMessage::Name("Friends".to_owned()));
    assert!(!has(&rig, "The name must have 2 to 30 characters."));
    let sent = click(&rig, "Create tournament");
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::FormSubmit { .. }))),
        "{sent:?}"
    );
}

#[test]
fn a_duration_that_does_not_fit_the_clock_says_what_to_change() {
    let mut rig = connected();
    with_form(&mut rig);
    field(&mut rig, ArenaFormMessage::Clock(1800));
    field(&mut rig, ArenaFormMessage::Minutes(20));
    assert!(has(
        &rig,
        "Too short for this clock: raise the duration or lower the clock."
    ));
    assert!(click_opt(&rig, "Create tournament").is_empty());
}

#[test]
fn an_absolute_start_in_the_past_is_refused_with_its_own_message() {
    let mut rig = connected();
    with_form(&mut rig);
    field(&mut rig, ArenaFormMessage::StartAt(true));
    field(
        &mut rig,
        ArenaFormMessage::StartText("2020-01-01 00:00".to_owned()),
    );
    assert!(has(&rig, "The start must be in the future."));
    assert!(click_opt(&rig, "Create tournament").is_empty());
}

#[test]
fn the_form_in_flight_says_so_and_takes_no_second_click() {
    let mut rig = connected();
    with_form(&mut rig);
    rig.shell.app.online.arena.busy_form = true;
    rig.sync();
    assert!(has(&rig, "Creating..."));
    assert!(
        click_opt(&rig, "Creating...").is_empty(),
        "a creation in flight is never sent twice (D3947)"
    );
}

#[test]
fn the_form_submit_carries_the_draft_to_the_application() {
    let mut rig = connected();
    with_form(&mut rig);
    field(&mut rig, ArenaFormMessage::JoinOnCreate(false));
    let mut ui = ArenaUi::default();
    ui.open_create(&rig.shell.app, NOW_MS);
    ui.update(
        ArenaUiMessage::Form(ArenaFormMessage::JoinOnCreate(false)),
        &rig.shell.app,
    );
    let out = ui.update(
        ArenaUiMessage::FormSubmit { now_ms: NOW_MS },
        &rig.shell.app,
    );
    match out.messages.as_slice() {
        [
            AppMessage::Online(OnlineMessage::Arena(ArenaMessage::Create {
                draft, now_ms, ..
            })),
        ] => {
            assert!(!draft.join_on_create);
            assert_eq!(*now_ms, NOW_MS);
        }
        other => panic!("not a creation: {other:?}"),
    }
}

#[test]
fn a_form_without_a_connection_explains_itself_and_sends_nothing() {
    let mut rig = Rig::new();
    with_form(&mut rig);
    assert!(has(&rig, "Connect to Lichess to create a tournament."));
    assert!(click_opt(&rig, "Create tournament").is_empty());
}

#[test]
fn a_token_without_the_scope_asks_for_a_new_authorization() {
    let mut rig = connected();
    let mut account = online_common::account();
    account.can_tournament = false;
    rig.shell.app.online.account = Some(account);
    with_form(&mut rig);
    assert!(has(
        &rig,
        "This token cannot create tournaments. Use \"Authorize tournaments...\" first."
    ));
    assert!(click_opt(&rig, "Create tournament").is_empty());
}

#[test]
fn a_field_the_server_refused_is_shown_in_the_form() {
    let mut rig = connected();
    with_form(&mut rig);
    rig.shell.app.online.arena.form_issues = vec![ArenaFormIssue::Server {
        field: "clockTime".to_owned(),
        message: "Invalid value".to_owned(),
    }];
    rig.sync();
    assert!(has(&rig, "Invalid value"), "the server's own text (D3907)");
}

// ---- the password ----

#[test]
fn the_password_of_the_form_is_never_shown_and_is_forgotten_on_close() {
    let mut rig = connected();
    with_form(&mut rig);
    field(&mut rig, ArenaFormMessage::Password(Secret::new("letmein")));
    let ui = &rig.shell.ui.dialogs.arena;
    assert!(ui.draft.password.is_some());
    assert!(!format!("{ui:?}").contains("letmein"), "{ui:?}");
    rig.msg(Message::Arena(ArenaUiMessage::Close));
    rig.sync();
    let ui = &rig.shell.ui.dialogs.arena;
    assert_eq!(ui.dialog, None);
    assert!(ui.draft.password.is_none(), "the password was kept");
    assert!(
        ui.create_code.expose().is_empty(),
        "the entry code was kept"
    );
}

#[test]
fn escape_closes_the_form_and_forgets_the_password() {
    let rig = connected();
    let mut ui = ArenaUi::default();
    ui.open_create(&rig.shell.app, NOW_MS);
    ui.update(
        ArenaUiMessage::Form(ArenaFormMessage::Password(Secret::new("letmein"))),
        &rig.shell.app,
    );
    let out = ui.escape(ArenaActive::Create);
    assert!(out.messages.is_empty(), "{:?}", out.messages);
    assert_eq!(ui.dialog, None);
    assert!(ui.draft.password.is_none());
}

// ---- "Tournament created" ----

fn created(rig: &mut Rig) {
    rig.shell.app.online.arena.created = Some(CreatedArena {
        id: ARENA.to_owned(),
        name: "Friends Rapid Arena".to_owned(),
        link: format!("https://lichess.org/tournament/{ARENA}"),
        starts_at_ms: Some(NOW_MS),
    });
    rig.sync();
}

#[test]
fn the_answer_of_the_creation_replaces_the_form_with_the_link() {
    let mut rig = connected();
    with_form(&mut rig);
    created(&mut rig);
    assert_eq!(
        rig.shell.ui.dialogs.arena.dialog,
        Some(ArenaDialog::Created)
    );
    assert!(has(&rig, "Tournament created"));
    assert!(has(&rig, "Friends Rapid Arena"));
    assert!(has(
        &rig,
        &format!("https://lichess.org/tournament/{ARENA}")
    ));
    assert!(has(&rig, "Starts at 2026-10-29 21:25 UTC."));
    assert!(has(&rig, "Copy link"));
}

#[test]
fn closing_the_box_tells_the_application_to_forget_it() {
    let mut rig = connected();
    with_form(&mut rig);
    created(&mut rig);
    let sent = click(&rig, "Close");
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::DismissCreated))),
        "{sent:?}"
    );
    // The application clearing it closes the box.
    rig.shell.app.online.arena.created = None;
    rig.sync();
    assert_eq!(rig.shell.ui.dialogs.arena.dialog, None);
}

#[test]
fn opening_the_new_tournament_shows_the_panel() {
    let mut rig = connected();
    with_form(&mut rig);
    created(&mut rig);
    let sent = click(&rig, "Open in the panel");
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::ShowCreated))),
        "{sent:?}"
    );
    rig.feed(sent);
    rig.sync();
    assert!(
        rig.shell
            .ui
            .is_open(mychess_gui::windows::layout::PaneKind::Arena)
    );
    assert_eq!(rig.shell.ui.dialogs.arena.dialog, None);
}

// ---- editing ----

#[test]
fn the_panel_of_the_creator_offers_the_edit_button_and_it_fills_the_form() {
    let mut rig = connected();
    // The fixture was created by `organizer`; the account is that user.
    let mut account = online_common::account();
    account.login = "organizer".to_owned();
    rig.shell.app.online.account = Some(account);
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    let sent = click(&rig, "Edit tournament");
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::EditDialog { .. }))),
        "{sent:?}"
    );
    rig.feed(sent);
    rig.sync();
    let ui = &rig.shell.ui.dialogs.arena;
    assert_eq!(ui.dialog, Some(ArenaDialog::Create));
    assert!(ui.editing);
    assert_eq!(ui.draft.name, "Friends Rapid Arena");
    assert!(has(&rig, "Edit the tournament"));
    assert!(has(&rig, "Save"));
}

#[test]
fn a_tournament_that_began_shows_its_frozen_fields_as_text_and_still_saves() {
    let mut rig = connected();
    let mut account = online_common::account();
    account.login = "organizer".to_owned();
    rig.shell.app.online.account = Some(account);
    // The fixture is a running tournament with players in it.
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    rig.msg(Message::Arena(ArenaUiMessage::EditDialog {
        now_ms: NOW_MS,
    }));
    rig.shell.ui.dialogs.arena.now_ms = NOW_MS;
    rig.sync();
    assert!(has(&rig, "Lichess does not allow this change now."));
    // The start of the form is the one the tournament has, in the past; the
    // server is not sent it, so it is not a problem of the user's (D3948).
    assert!(matches!(
        rig.shell.ui.dialogs.arena.draft.start,
        DraftStart::At { .. }
    ));
    assert!(!has(&rig, "The start must be in the future."));
    // This fixture is a 10+5 of 60 minutes, which is under the three games
    // the server asks for: the duration is editable, and the message says
    // exactly that.
    assert!(has(
        &rig,
        "Too short for this clock: raise the duration or lower the clock."
    ));
    field(&mut rig, ArenaFormMessage::Minutes(70));
    assert!(
        rig.shell.ui.dialogs.arena.form_is_valid(&rig.shell.app),
        "{:?}",
        rig.shell.ui.dialogs.arena.form_issues(&rig.shell.app),
    );
    let sent = click(&rig, "Save");
    assert!(
        sent.iter()
            .any(|m| matches!(m, Message::Arena(ArenaUiMessage::FormSubmit { .. }))),
        "{sent:?}"
    );
}

#[test]
fn a_tournament_of_somebody_else_offers_no_edit_button() {
    let mut rig = connected();
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    assert!(!has(&rig, "Edit tournament"));
}

// ---- texts ----

#[test]
fn the_form_in_portuguese_says_variante_and_never_variacao() {
    let mut rig = Rig::with_language(mychess_app::LanguagePref::PtBr);
    online_common::connect(&mut rig);
    with_form(&mut rig);
    assert!(has(&rig, "Criar torneio Arena"));
    assert!(has(&rig, "Variante"));
    assert!(!has(&rig, "Variação"));
    assert!(has(&rig, "Entrar no torneio ao criar"));
}
