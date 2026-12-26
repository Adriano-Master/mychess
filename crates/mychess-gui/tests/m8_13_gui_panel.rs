//! M8-13c (GUI): the panel "Lichess tournament", the menu, the bar of a
//! tournament game and the window "Connect". Headless: no network, the
//! effects of the application are never run (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice c).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

#[path = "m8_13_gui_common/mod.rs"]
mod arena_common;
#[path = "m2_4_common/mod.rs"]
mod common;
#[path = "m8_3_gui_common/mod.rs"]
mod online_common;

use std::time::{Duration, Instant};

use arena_common::{ARENA, FINISHED, PRIVATE, STARTED, click, click_opt, follow, has};
use common::Rig;
use mychess_app::Action;
use mychess_app::online::{ArenaActivity, ArenaPhase};
use mychess_gui::Message;
use mychess_gui::ViewOptions;
use mychess_gui::windows::arena_ui::{ArenaTab, ArenaUiMessage};
use mychess_gui::windows::layout::{LayoutNode, PaneKind};
use mychess_gui::windows::menu_bar::{Label, MenuEntry, menu_specs};
use mychess_gui::windows::pane_tabs::label_key;

fn is_ui(message: &Message, wanted: impl Fn(&ArenaUiMessage) -> bool) -> bool {
    matches!(message, Message::Arena(m) if wanted(m))
}

// ---- the panel ----

#[test]
fn the_tab_of_the_panel_is_named_lichess_tournament() {
    assert_eq!(label_key(PaneKind::Arena), "pane-arena");
    let mut rig = Rig::new();
    rig.shell.ui.open_pane(PaneKind::Arena);
    rig.sync();
    assert!(has(&rig, "Lichess tournament"));
}

#[test]
fn a_layout_with_the_panel_loads_and_an_old_layout_without_it_loads_too() {
    let mut rig = Rig::new();
    assert!(!rig.shell.ui.is_open(PaneKind::Arena), "closed by default");
    let with = LayoutNode::default_layout().open(PaneKind::Arena);
    rig.shell.ui.set_layout(&with);
    assert!(rig.shell.ui.is_open(PaneKind::Arena));
    let old = LayoutNode::default_layout();
    rig.shell.ui.set_layout(&old);
    assert!(!rig.shell.ui.is_open(PaneKind::Arena));
    rig.sync();
}

#[test]
fn the_panel_does_not_open_by_itself_and_shows_the_empty_state() {
    let mut rig = Rig::new();
    rig.sync();
    assert!(!rig.shell.ui.is_open(PaneKind::Arena));
    rig.shell.ui.open_pane(PaneKind::Arena);
    rig.sync();
    assert!(has(&rig, "No tournament. Open one from the Online menu."));
}

#[test]
fn the_panel_shows_loading_then_the_tournament_with_a_join_button() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    rig.shell.ui.open_pane(PaneKind::Arena);
    rig.shell.app.online.arena.phase = ArenaPhase::Loading;
    rig.sync();
    assert!(has(&rig, "Loading..."));
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    assert!(has(&rig, "Friends Rapid Arena"));
    assert!(has(&rig, "In progress, 30:30 left"));
    let sent = click(&rig, "Join");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Join)))
    );
}

#[test]
fn a_pace_the_board_api_does_not_play_warns_and_disables_join() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    let blitz = STARTED.replace(
        r#""limit":600,"increment":5"#,
        r#""limit":300,"increment":0"#,
    );
    follow(&mut rig, &blitz, ArenaPhase::Viewing);
    assert!(has(
        &rig,
        "MyChess cannot play this pace (under 8 minutes of estimated duration). You can follow it, but not join. Playable paces: 8+0, 10+0, 6+3, 5+5, 15+10..."
    ));
    assert!(click_opt(&rig, "Join").is_empty(), "Join is disabled");
}

#[test]
fn a_variant_and_a_team_battle_are_only_followed() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    let atomic = STARTED.replace(r#""variant":"chess960""#, r#""variant":"atomic""#);
    follow(&mut rig, &atomic, ArenaPhase::Viewing);
    assert!(has(&rig, "This variant is not supported: follow only."));
    assert!(click_opt(&rig, "Join").is_empty());
    let team = STARTED.replace(
        r#""rated":true"#,
        r#""rated":true,"teamBattle":{"teams":{}}"#,
    );
    follow(&mut rig, &team, ArenaPhase::Viewing);
    assert!(has(&rig, "Team battles are not supported: follow only."));
}

#[test]
fn the_conditions_that_are_not_met_are_listed_with_the_server_text() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    assert!(has(
        &rig,
        "\"At least 20 rated games\": Only 12 rated games"
    ));
    assert!(!has(&rig, "\"Rated >= 1500 in Rapid\": ok"));
}

#[test]
fn the_standing_tab_shows_the_rank_the_rows_and_the_paging() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    rig.msg(Message::Arena(ArenaUiMessage::Tab(ArenaTab::Standing)));
    assert!(has(&rig, "Your rank: #3 of 12, 0 points"));
    assert!(has(&rig, "GM ana"));
    assert!(has(&rig, "Page 2 of 2"));
    let sent = click(&rig, "Previous");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Page(1))))
    );
    assert!(click_opt(&rig, "Next").is_empty(), "the last page");
}

#[test]
fn the_games_tab_lists_the_duels_and_watch_is_off_during_a_game() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    rig.msg(Message::Arena(ArenaUiMessage::Tab(ArenaTab::Games)));
    assert!(has(
        &rig,
        "Lichess only lists the games of the top players."
    ));
    assert!(has(&rig, "ana (2300) x beto (1745)"));
    let sent = click(&rig, "Watch");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Watch(_))))
    );
    online_common::start_game(&mut rig, "alice", "startpos", "", Instant::now());
    assert!(click_opt(&rig, "Watch").is_empty(), "no watching in a game");
}

#[test]
fn the_panel_follows_the_phase_of_the_user() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(
        &mut rig,
        STARTED,
        ArenaPhase::Active(ArenaActivity::Registered),
    );
    assert!(has(&rig, "You are in. Pairings start with the tournament."));
    assert!(has(&rig, "Pause"));
    let since = Instant::now()
        .checked_sub(Duration::from_secs(23))
        .expect("an instant 23 s ago");
    rig.shell.app.online.arena.phase = ArenaPhase::Active(ArenaActivity::Waiting { since });
    rig.sync();
    assert!(has(&rig, "Waiting for pairing... 0:23"));
    rig.shell.app.online.arena.phase = ArenaPhase::Paused;
    rig.sync();
    assert!(has(&rig, "You are paused; your points are kept."));
    let sent = click(&rig, "Resume");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Resume)))
    );
}

#[test]
fn a_finished_tournament_shows_the_final_result() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(&mut rig, FINISHED, ArenaPhase::Ended);
    assert!(has(&rig, "Finished"));
    assert!(has(&rig, "Final result"));
}

// ---- the menu ----

fn arena_items(rig: &Rig) -> Vec<(&'static str, bool, bool)> {
    let specs = menu_specs(&rig.shell.app, &rig.shell.ui, ViewOptions::default());
    let menu = specs
        .iter()
        .find(|s| s.label_key == "menu-online")
        .expect("the Online menu");
    menu.entries
        .iter()
        .filter_map(|e| match e {
            MenuEntry::Item {
                label: Label::Key(key),
                action,
                shortcut,
                ..
            } if key.starts_with("menu-online-arena") => {
                Some((*key, action.is_some(), shortcut.is_some()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_menu_items_follow_the_phase_and_have_no_default_shortcut() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    let items = arena_items(&rig);
    let keys: Vec<_> = items.iter().map(|i| i.0).collect();
    assert_eq!(
        keys,
        [
            "menu-online-arena",
            "menu-online-arena-create",
            "menu-online-arena-leave"
        ]
    );
    assert!(items[0].1, "open is always possible");
    assert!(!items[2].1, "nothing to leave");
    assert!(items.iter().all(|i| !i.2), "no default shortcut");
    follow(
        &mut rig,
        STARTED,
        ArenaPhase::Active(ArenaActivity::Registered),
    );
    assert!(arena_items(&rig)[2].1, "an entered user may leave");
    rig.shell.app.online.arena.phase = ArenaPhase::Viewing;
    rig.sync();
    assert!(!arena_items(&rig)[2].1);
}

#[test]
fn the_ribbon_inherits_the_items_because_they_come_from_the_same_spec() {
    let rig = Rig::new();
    let specs = menu_specs(&rig.shell.app, &rig.shell.ui, ViewOptions::default());
    let online = specs.iter().find(|s| s.label_key == "menu-online").unwrap();
    let has_arena = online.entries.iter().any(|e| {
        matches!(
            e,
            MenuEntry::Item {
                label: Label::Key("menu-online-arena"),
                icon: Some(_),
                ..
            }
        )
    });
    assert!(has_arena, "the item has an icon, which the ribbon draws");
}

#[test]
fn the_action_opens_the_window_of_the_link() {
    let mut rig = Rig::new();
    rig.msg(Message::Ui(mychess_gui::UiMessage::Action(
        Action::OnlineArena,
    )));
    assert!(has(&rig, "Open a tournament"));
}

// ---- the bar of a tournament game ----

fn tournament_game(rig: &mut Rig, moves: &str) {
    online_common::connect(rig);
    online_common::start_game(rig, "alice", "startpos", moves, Instant::now());
    online_common::game_mut(rig).tournament = Some(ARENA.to_owned());
    follow(
        rig,
        STARTED,
        ArenaPhase::Active(ArenaActivity::InGame {
            game_id: online_common::GAME_ID.to_owned(),
        }),
    );
}

#[test]
fn the_bar_of_a_tournament_game_names_the_tournament_and_offers_berserk() {
    let mut rig = Rig::new();
    tournament_game(&mut rig, "");
    assert!(has(&rig, "Friends Rapid Arena, #3"));
    assert!(has(&rig, "Berserk"));
    assert!(has(&rig, "Resign"));
    for gone in ["Abort", "Propose takeback", "Rematch"] {
        assert!(!has(&rig, gone), "{gone} must not be on the bar");
    }
    let sent = click(&rig, "Berserk");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Berserk)))
    );
}

#[test]
fn berserk_goes_away_after_two_plies_and_after_it_was_used() {
    let mut rig = Rig::new();
    tournament_game(&mut rig, "e2e4 e7e5");
    assert!(!has(&rig, "Berserk"));
    let mut rig = Rig::new();
    tournament_game(&mut rig, "");
    rig.shell.app.online.arena.berserk_used = true;
    rig.sync();
    assert!(!has(&rig, "Berserk"));
}

#[test]
fn the_first_move_countdown_shows_on_the_bar() {
    let mut rig = Rig::new();
    tournament_game(&mut rig, "");
    rig.shell
        .app
        .online
        .set_first_move(Instant::now(), Duration::from_secs(25));
    rig.sync();
    assert!(has(
        &rig,
        "Make your first move in 25 s or you leave the tournament."
    ));
}

#[test]
fn a_game_that_is_not_a_tournament_keeps_its_buttons() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    online_common::start_game(&mut rig, "alice", "startpos", "", Instant::now());
    assert!(has(&rig, "Abort"));
    assert!(!has(&rig, "Berserk"));
}

// ---- the attention ----

static ATTENTION: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn count_attention() -> iced::Task<Message> {
    ATTENTION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    iced::Task::none()
}

#[test]
fn a_tournament_game_calls_the_attention_once_and_a_plain_game_does_not() {
    let mut rig = Rig::new();
    rig.shell.attention = count_attention;
    online_common::connect(&mut rig);
    online_common::start_game(&mut rig, "alice", "startpos", "", Instant::now());
    let before = ATTENTION.load(std::sync::atomic::Ordering::SeqCst);
    rig.shell.app.online_entries += 1;
    rig.msg(Message::Ui(mychess_gui::UiMessage::ShowAbout(false)));
    assert_eq!(ATTENTION.load(std::sync::atomic::Ordering::SeqCst), before);
    online_common::game_mut(&mut rig).tournament = Some(ARENA.to_owned());
    rig.shell.app.online_entries += 1;
    rig.msg(Message::Ui(mychess_gui::UiMessage::ShowAbout(false)));
    assert_eq!(
        ATTENTION.load(std::sync::atomic::Ordering::SeqCst),
        before + 1
    );
}

// ---- the window "Connect" ----

#[test]
fn the_connect_window_has_the_scope_box_and_the_link_follows_it() {
    use mychess_gui::windows::online_ui::{OnlineDialog, OnlineUiMessage, token_page};
    let mut rig = Rig::new();
    rig.msg(Message::Online(OnlineUiMessage::Open(
        OnlineDialog::Connect,
    )));
    assert!(has(
        &rig,
        "Also allow joining and creating Arena tournaments"
    ));
    assert!(has(
        &rig,
        "Lets MyChess join tournaments and create them on your behalf. It cannot play moves."
    ));
    assert!(token_page(true).contains("scopes[]=tournament:write"));
    assert!(!token_page(false).contains("tournament:write"));
    assert!(
        rig.shell.app.prefs.online.arena_tournament_scope,
        "on by default"
    );
    rig.msg(Message::Arena(ArenaUiMessage::ScopeBox(false)));
    assert!(!rig.shell.app.prefs.online.arena_tournament_scope);
}

#[test]
fn a_token_without_the_scope_offers_the_authorize_button() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    rig.shell
        .app
        .online
        .account
        .as_mut()
        .unwrap()
        .can_tournament = false;
    follow(&mut rig, STARTED, ArenaPhase::Viewing);
    assert!(has(&rig, "This token cannot join or create tournaments."));
    let sent = click(&rig, "Authorize tournaments...");
    assert!(
        sent.iter()
            .any(|m| is_ui(m, |m| matches!(m, ArenaUiMessage::Reauthorize)))
    );
    assert!(click_opt(&rig, "Join").is_empty());
}

#[test]
fn a_private_tournament_is_known_by_its_header() {
    let mut rig = Rig::new();
    online_common::connect(&mut rig);
    follow(&mut rig, PRIVATE, ArenaPhase::Viewing);
    assert!(has(&rig, "Needs a password or code"));
}
