//! M8-13b contract tests of the tournament game on the existing game machine
//! (spec `docs/specs/m8-13-lichess-torneios-arena.md`, section 3.6, 3.7, 4,
//! D3916-D3918, D3923, section 10, slice b): `gameStart`, the buttons of a
//! tournament game, berserk, the end of the game, the resume and the import.
//!
//! Everything runs against the fake Lichess; timers are fired by hand.
#![allow(
    clippy::large_futures,
    clippy::assert_is_empty,
    clippy::unwrap_used,
    clippy::expect_used
)]

mod m8_13_common;
mod m8_3_common;

use std::time::{Duration, Instant};

use m8_3_common::*;
use m8_13_common::*;
use mychess_app::online::{
    ArenaActivity, ArenaCommand, ArenaMessage, ArenaNotice, ArenaPhase, ArenaTimer, Link,
    OnlineCommand, OnlineMessage, OnlineNotice, OnlinePhase, RejectReason, marker_path,
};
use mychess_app::{AppNotice, Effect, GameMessage, Message};
use mychess_core::Color;
use mychess_online::testing::Response;

fn notice(rig: &Rig) -> Option<OnlineNotice> {
    match rig.notice() {
        Some(AppNotice::Online(n)) => Some(n.clone()),
        _ => None,
    }
}

fn goes_online(effects: &[Effect]) -> bool {
    effects.iter().any(|e| matches!(e, Effect::Online { .. }))
}

fn berserk_path() -> String {
    format!("/api/board/game/{ID}/berserk")
}

fn comments(game: &mychess_core::Game) -> Vec<Option<String>> {
    game.mainline()
        .filter(|id| *id != game.root())
        .map(|id| game.comment(id).expect("node").map(str::to_owned))
        .collect()
}

// ---------------------------------------------------------------------------
// gameStart (3.6 (1), D3916, D3921)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_tournament_game_start_opens_the_game_locks_and_writes_the_marker() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    assert!(rig.lock(), "the assistance is locked");
    assert!(
        marker_path(rig.dir.path()).exists(),
        "the marker is written"
    );
    let game = rig.state.online.game.as_ref().expect("game");
    assert_eq!(game.tournament.as_deref(), Some(ARENA));
    assert_eq!(game.clock, Some((600_000, 0)));
    let shown = rig.state.online.shown(Color::White, Instant::now());
    assert!(
        shown <= Duration::from_secs(598) && shown > Duration::from_secs(590),
        "{shown:?}"
    );
    assert_eq!(
        rig.state.arena().phase,
        ArenaPhase::Active(ArenaActivity::InGame {
            game_id: ID.to_owned()
        }),
        "arena.game_started was called"
    );
    assert!(rig.state.arena_engaged());
}

#[tokio::test]
async fn a_tournament_game_that_is_not_board_compatible_is_ignored() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    // Something on the editor that must not be parked.
    rig.send(Message::Game(GameMessage::PlaySquares {
        from: sq("e2"),
        to: sq("e4"),
        promotion: None,
        options: mychess_app::PlayOptions::default(),
    }))
    .await;
    assert_eq!(rig.mainline_count(), 1);
    rig.arena_game_start(false);
    rig.pump(250).await;
    assert_eq!(rig.state.online.phase, OnlinePhase::Idle);
    assert!(!rig.lock(), "no lock");
    assert!(!marker_path(rig.dir.path()).exists(), "no marker");
    assert_eq!(rig.gets(&format!("/api/board/game/stream/{ID}")), 0);
    assert_eq!(notice(&rig), Some(OnlineNotice::NotBoardCompatible));
    assert_eq!(rig.mainline_count(), 1, "the editor was not parked");
    assert!(
        matches!(
            rig.state.arena().phase,
            ArenaPhase::Active(ArenaActivity::Waiting { .. })
        ),
        "the user still waits: {:?}",
        rig.state.arena().phase
    );
}

#[tokio::test]
async fn a_plain_game_that_is_not_board_compatible_is_ignored_too() {
    let mut rig = Rig::new(1).await;
    rig.connect().await;
    rig.event_stream.line(
        r#"{"type":"gameStart","game":{"gameId":"abcd1234","fullId":"abcd1234wxyz","color":"white","compat":{"bot":false,"board":false}}}"#,
    );
    rig.pump(250).await;
    assert_eq!(rig.state.online.phase, OnlinePhase::Idle);
    assert!(!rig.lock());
    assert_eq!(rig.gets(&format!("/api/board/game/stream/{ID}")), 0);
    assert_eq!(notice(&rig), Some(OnlineNotice::NotBoardCompatible));
}

#[tokio::test]
async fn a_game_start_without_compat_counts_as_compatible() {
    let mut rig = Rig::new(1).await;
    rig.seek_and_start().await;
    assert!(rig.lock());
    assert_ne!(notice(&rig), Some(OnlineNotice::NotBoardCompatible));
}

#[tokio::test]
async fn a_second_game_start_while_a_game_is_alive_says_another_game() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    rig.event_stream
        .line(&mychess_online::testing::arena::game_start_line(
            "wxyz5678", ARENA, true,
        ));
    rig.pump(250).await;
    assert_eq!(notice(&rig), Some(OnlineNotice::AnotherGame));
    assert_eq!(
        rig.state.online.game.as_ref().map(|g| g.id.as_str()),
        Some(ID),
        "the first game is the one that stays"
    );
}

// ---------------------------------------------------------------------------
// The buttons of a tournament game (3.6 (3), D3917)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_tournament_game_has_no_abort_and_resign_works_from_move_zero() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    assert!(!rig.state.online.can_abort());
    assert!(rig.state.online.can_resign());
    let effects = rig.update_only(Message::Online(OnlineMessage::Abort));
    assert!(!goes_online(&effects));
    assert_eq!(
        notice(&rig),
        Some(OnlineNotice::Rejected(RejectReason::NotAvailable))
    );
    assert_eq!(rig.action_posts("abort"), 0);
    rig.online(OnlineMessage::Resign).await;
    assert!(
        rig.fake
            .wait_requests("POST", &format!("/api/board/game/{ID}/resign"), 1)
            .await
    );
}

#[tokio::test]
async fn an_ordinary_game_still_needs_two_plies_to_resign_and_can_abort() {
    let mut rig = Rig::new(1).await;
    rig.start_game().await;
    assert!(rig.state.online.can_abort());
    assert!(!rig.state.online.can_resign());
    let effects = rig.update_only(Message::Online(OnlineMessage::Resign));
    assert!(!goes_online(&effects));
    assert_eq!(rig.action_posts("resign"), 0);
}

#[tokio::test]
async fn a_tournament_game_refuses_every_takeback_message() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    // The user is White and moved; Black proposes a takeback.
    game_on(
        &mut rig,
        &Full::white(),
        &state_with("e2e4", 598_000, 600_000, "started", r#","btakeback":true"#),
    )
    .await;
    assert!(rig.state.online.takeback_proposed_to_me());
    assert!(!rig.state.online.can_propose_takeback());
    for message in [
        OnlineMessage::ProposeTakeback,
        OnlineMessage::AnswerTakeback(true),
        OnlineMessage::AnswerTakeback(false),
    ] {
        let effects = rig.update_only(Message::Online(message.clone()));
        assert!(!goes_online(&effects), "{message:?}");
        assert_eq!(
            notice(&rig),
            Some(OnlineNotice::Rejected(RejectReason::NotAvailable)),
            "{message:?}"
        );
    }
    assert_eq!(rig.action_posts("takeback/yes"), 0);
    assert_eq!(rig.action_posts("takeback/no"), 0);
}

#[tokio::test]
async fn a_finished_tournament_game_offers_no_rematch_but_an_ordinary_one_does() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    rig.games[0].line(&finished("e2e4 e7e5", "resign", Some("white")));
    rig.until("finished", is_finished).await;
    assert!(!rig.state.online.can_rematch());
    let effects = rig.update_only(Message::Online(OnlineMessage::Rematch));
    assert!(!goes_online(&effects));
    assert_eq!(rig.posts("/api/challenge/alice"), 0);

    // Control: the same ending in an ordinary game does offer it.
    let mut plain = Rig::build(Opts {
        games: 1,
        scopes: WITH_SCOPE,
        ..Opts::default()
    })
    .await;
    plain.start_with(&full(&Full::white(), &state(""))).await;
    plain.games[0].line(&finished("e2e4 e7e5", "resign", Some("white")));
    plain.until("finished", is_finished).await;
    assert!(plain.state.online.can_rematch());
}

#[tokio::test]
async fn draw_offers_and_claims_stay_available_in_a_tournament_game() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("e2e4 e7e5")).await;
    rig.online(OnlineMessage::OfferDraw).await;
    assert!(
        rig.fake
            .wait_requests("POST", &format!("/api/board/game/{ID}/draw/yes"), 1)
            .await
    );
}

// ---------------------------------------------------------------------------
// Berserk (D3918)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn berserk_is_sent_once_and_the_button_goes_away() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    assert!(rig.state.online.can_berserk());
    rig.arena(ArenaMessage::Berserk).await;
    rig.wait_post(&berserk_path(), 1).await;
    rig.until("berserk recorded", |s| s.online.arena.berserk_used)
        .await;
    assert!(!rig.state.online.can_berserk());
    let effects = rig.update_only(Message::Online(OnlineMessage::Arena(ArenaMessage::Berserk)));
    assert!(!goes_online(&effects), "no second berserk");
    assert_eq!(rig.posts(&berserk_path()), 1);
}

#[tokio::test]
async fn berserk_is_hidden_after_two_plies_and_refused() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("e2e4 e7e5")).await;
    assert!(!rig.state.online.can_berserk());
    let effects = rig.update_only(Message::Online(OnlineMessage::Arena(ArenaMessage::Berserk)));
    assert!(!goes_online(&effects));
    assert_eq!(
        notice(&rig),
        Some(OnlineNotice::Rejected(RejectReason::NotAvailable))
    );
    assert_eq!(rig.posts(&berserk_path()), 0);
}

#[tokio::test]
async fn berserk_is_hidden_in_a_tournament_that_does_not_allow_it() {
    let body =
        arena_json(20, (600, 0), ME_IN).replace(r#""berserkable":true"#, r#""berserkable":false"#);
    let mut rig = joined(1, &body).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    assert!(!rig.state.online.can_berserk());
}

#[tokio::test]
async fn a_refused_berserk_is_reported_and_hides_the_button() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    rig.fake.fallback(
        "POST",
        &berserk_path(),
        Response::json(400, r#"{"error":"Cannot berserk"}"#),
    );
    game_on(&mut rig, &Full::white(), &state("")).await;
    rig.arena(ArenaMessage::Berserk).await;
    rig.wait_post(&berserk_path(), 1).await;
    rig.until("answered", |s| !s.online.can_berserk()).await;
    assert!(
        matches!(notice(&rig), Some(OnlineNotice::Error(_))),
        "{:?}",
        notice(&rig)
    );
    assert!(is_live(&rig.state), "the game goes on");
    assert_eq!(rig.posts(&berserk_path()), 1);
}

#[tokio::test]
async fn berserk_is_never_offered_in_an_ordinary_game() {
    let mut rig = Rig::new(1).await;
    rig.start_game().await;
    assert!(!rig.state.online.can_berserk());
    let effects = rig.update_only(Message::Online(OnlineMessage::Arena(ArenaMessage::Berserk)));
    assert!(!goes_online(&effects));
}

// ---------------------------------------------------------------------------
// The end of the game (3.6 (5), 3.7, D3912, F6)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_end_of_a_tournament_game_goes_back_to_waiting_and_registers_the_pairing() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    rig.games[0].line(&finished("e2e4 e7e5", "resign", Some("white")));
    rig.until("finished", is_finished).await;
    assert!(
        matches!(
            rig.state.arena().phase,
            ArenaPhase::Active(ArenaActivity::Waiting { .. })
        ),
        "{:?}",
        rig.state.arena().phase
    );
    assert!(!rig.lock(), "the lock is freed");
    // A registration is scheduled 3 s after the end of the game.
    let delay = rig.seen.iter().rev().find_map(|e| match e {
        Effect::Online {
            command:
                OnlineCommand::Arena(ArenaCommand::Timer {
                    kind: ArenaTimer::Pair,
                    delay,
                    ..
                }),
            ..
        } => Some(*delay),
        _ => None,
    });
    assert_eq!(delay, Some(Duration::from_secs(3)));
    let before = rig.arena_joins();
    rig.fire_timer(ArenaTimer::Pair).await;
    assert_eq!(rig.arena_joins(), before + 1);
    assert!(
        rig.join_bodies()
            .last()
            .unwrap()
            .contains("pairMeAsap=true")
    );
}

#[tokio::test]
async fn a_game_that_never_started_pauses_the_user_with_the_no_move_notice() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    // The server withdraws the user who did not play.
    rig.arena_routes(&arena_json(20, (600, 0), ME_PAUSED));
    rig.games[0].line(&finished("", "noStart", None));
    rig.until("finished", is_finished).await;
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Paused);
    assert_eq!(
        notice(&rig),
        Some(OnlineNotice::Arena(ArenaNotice::WithdrawnNoMove))
    );
    assert!(!rig.state.arena_engaged());
}

// ---------------------------------------------------------------------------
// Reconnection and resume (D3923, D3977)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_resumed_tournament_game_makes_the_app_follow_the_tournament() {
    let mut rig = Rig::build(Opts {
        games: 1,
        scopes: WITH_SCOPE,
        ..Opts::default()
    })
    .await;
    rig.connect().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    assert_eq!(rig.state.arena().arena_id(), None);
    // The event stream hands the game in progress back.
    rig.game_start();
    rig.until("live", is_live).await;
    rig.games[0].line(&tournament_full(&Full::white(), &state("e2e4 e7e5")));
    rig.until("followed", |s| s.arena().arena_id() == Some(ARENA))
        .await;
    assert!(rig.arena_gets() >= 1);
    rig.until("settled", |s| s.arena().phase.is_active()).await;
    assert!(rig.state.arena_engaged());
}

#[tokio::test]
async fn a_hostile_tournament_id_in_the_game_is_not_followed() {
    let mut rig = Rig::new(1).await;
    rig.connect().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.game_start();
    rig.until("live", is_live).await;
    rig.games[0].line(&tournament_full_of("../etc/x", &Full::white(), &state("")));
    rig.until("described", |s| s.online.game.is_some()).await;
    rig.pump(150).await;
    assert_eq!(rig.state.arena().arena_id(), None);
    assert_eq!(rig.arena_gets(), 0);
    assert!(
        rig.state.online.game.as_ref().unwrap().tournament.is_none(),
        "not a tournament game for the machine either"
    );
}

#[tokio::test]
async fn the_poll_and_the_registration_wait_while_the_event_stream_reconnects() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    let (response, _second) = Response::live();
    rig.fake.enqueue("GET", "/api/stream/event", response);
    rig.event_stream.drop_connection();
    rig.until("reconnecting", |s| s.online.link == Link::Reconnecting)
        .await;
    let (gets, joins) = (rig.arena_gets(), rig.arena_joins());
    rig.fire_timer(ArenaTimer::Poll).await;
    rig.fire_timer(ArenaTimer::Pair).await;
    assert_eq!(rig.arena_gets(), gets, "no poll while reconnecting");
    assert_eq!(
        rig.arena_joins(),
        joins,
        "no registration while reconnecting"
    );
    // Back up: a cycle of each is armed again, once.
    let armed = rig.timers.len();
    rig.until("up", |s| s.online.link == Link::Up).await;
    rig.pump(100).await;
    assert!(
        rig.timers.len() > armed,
        "nothing re-arms the poll or the registration after the return: {:?}",
        rig.timers
    );
}

// ---------------------------------------------------------------------------
// Import (5.5)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_tournament_game_is_imported_with_the_tournament_event_and_the_clock() {
    let mut rig = joined(2, &arena_json(20, (600, 0), ME_IN)).await;
    let opts = Full {
        rated: true,
        ..Full::white()
    };
    game_on(&mut rig, &opts, &state("")).await;
    rig.games[0].line(&state_with("e2e4", 5_000, 600_000, "started", ""));
    rig.until("1", |s| s.session.game().mainline().count() == 1)
        .await;
    let end = state_with("e2e4 e7e5", 5_000, 61_000, "resign", r#","winner":"white""#);
    rig.games[0].line(&end);
    rig.until("finished", is_finished).await;
    assert_eq!(rig.clipbase_games(), 1);
    assert_eq!(
        rig.state.session.game().tags().event,
        format!("Rated rapid tournament https://lichess.org/tournament/{ARENA}")
    );
    assert_eq!(
        comments(rig.state.session.game()),
        vec![
            Some("[%clk 0:00:05]".to_owned()),
            Some("[%clk 0:01:01]".to_owned()),
        ]
    );
    // The same game again: stored once.
    rig.online(OnlineMessage::DismissResult).await;
    rig.arena_game_start(true);
    rig.until("reopened", is_live).await;
    rig.wait_game_streams(2).await;
    rig.games[1].line(&tournament_full(&opts, &end));
    rig.until("finished again", is_finished).await;
    assert_eq!(rig.clipbase_games(), 1, "idempotent by Site");
    assert_eq!(notice(&rig), Some(OnlineNotice::AlreadyImported));
}

#[tokio::test]
async fn a_casual_tournament_game_is_named_casual() {
    let mut rig = joined(1, &arena_json(20, (600, 0), ME_IN)).await;
    game_on(&mut rig, &Full::white(), &state("")).await;
    rig.games[0].line(&finished("e2e4 e7e5", "resign", Some("white")));
    rig.until("finished", is_finished).await;
    assert_eq!(
        rig.state.session.game().tags().event,
        format!("Casual rapid tournament https://lichess.org/tournament/{ARENA}")
    );
}
