//! M8-13b contract tests: following an Arena tournament, joining it,
//! pausing, leaving, the pairing schedule and the final results (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice b).
//!
//! Everything runs against the fake Lichess; the timers are fired by hand,
//! so nothing waits for real time (D3962).
#![allow(
    clippy::large_futures,
    clippy::assert_is_empty,
    clippy::unwrap_used,
    clippy::expect_used
)]

mod m8_3_common;

use m8_3_common::*;
use mychess_app::AppNotice;
use mychess_app::online::{
    ArenaMessage, ArenaNotice, ArenaPhase, ArenaRefusal, ArenaTimer, OnlineMessage, OnlineNotice,
};
use mychess_online::testing::Response;
use std::time::Instant;

/// The scopes of a token that may join tournaments (D3901).
const WITH_SCOPE: &str = "board:play, challenge:write, tournament:write";
/// The scopes of an older token.
const WITHOUT_SCOPE: &str = "board:play, challenge:write";

fn notice(state: &mychess_app::AppState) -> Option<ArenaNotice> {
    match state.notice.as_ref() {
        Some(AppNotice::Online(OnlineNotice::Arena(notice))) => Some(notice.clone()),
        _ => None,
    }
}

async fn rig_with(scopes: &'static str) -> Rig {
    let mut rig = Rig::build(Opts {
        games: 1,
        scopes,
        ..Opts::default()
    })
    .await;
    rig.connect().await;
    rig
}

async fn connected() -> Rig {
    rig_with(WITH_SCOPE).await
}

// ---------------------------------------------------------------------------
// Opening a tournament (spec 3.2)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_bare_id_loads_the_tournament_and_the_panel_is_asked_for() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Viewing);
    assert_eq!(rig.state.arena().arena_id(), Some(ARENA));
    assert_eq!(rig.arena_gets(), 1);
    assert!(rig.state.take_arena_show(), "the panel must be shown");
    // Taken once: the front-end does not open it twice.
    assert!(!rig.state.take_arena_show());
    let view = rig.state.arena().view().expect("a view");
    assert_eq!(view.header.name, "Friends Rapid Arena");
    assert_eq!(view.header.clock, "10+0");
    assert_eq!(view.standing.len(), 2);
}

#[tokio::test]
async fn a_tournament_link_with_a_query_is_accepted_and_a_hostile_id_never_reaches_the_network() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena(ArenaMessage::Open {
        text: format!("  https://www.lichess.org/tournament/{ARENA}?page=2  "),
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.state.arena().arena_id(), Some(ARENA));
    let before = rig.arena_gets();
    for hostile in [
        "../AbCdEfGh",
        "https://evil.example/tournament/AbCdEfGh",
        "AbCdEfG",
        "AbCdEfGhi",
        "",
        "%2e%2e",
    ] {
        rig.arena(ArenaMessage::Open {
            text: hostile.to_owned(),
            at: Instant::now(),
        })
        .await;
        assert_eq!(
            notice(&rig.state),
            Some(ArenaNotice::Refused(ArenaRefusal::BadRef)),
            "{hostile}"
        );
    }
    assert_eq!(rig.arena_gets(), before, "no call was made");
}

#[tokio::test]
async fn a_swiss_link_and_a_game_link_are_told_apart() {
    let mut rig = connected().await;
    rig.arena(ArenaMessage::Open {
        text: format!("https://lichess.org/swiss/{ARENA}"),
        at: Instant::now(),
    })
    .await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::Swiss))
    );
    rig.arena(ArenaMessage::Open {
        text: format!("https://lichess.org/{ID}"),
        at: Instant::now(),
    })
    .await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::GameLink))
    );
    assert_eq!(rig.arena_gets(), 0);
}

#[tokio::test]
async fn a_tournament_that_is_over_loads_its_results_once() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(
        30,
        (600, 0),
        r#","podium":[{"name":"ana","rank":1,"rating":1810,"score":9,"performance":1900}]"#,
    ));
    rig.fake.script_arena_results(
        ARENA,
        &[
            r#"{"rank":1,"score":9,"rating":1810,"username":"ana","performance":1900}"#,
            r#"{"rank":2,"score":7,"rating":1500,"username":"Bob"}"#,
        ],
        true,
    );
    rig.arena_open().await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Ended);
    let results = format!("/api/tournament/{ARENA}/results");
    assert_eq!(rig.gets(&results), 1);
    let view = rig.state.arena().view().expect("a view");
    assert_eq!(view.results.len(), 2);
    assert!(view.results[1].is_me, "the line of the user is marked");
    assert_eq!(view.podium.len(), 1);
    // Asking again does not fetch the results a second time.
    rig.arena(ArenaMessage::Refresh { at: Instant::now() })
        .await;
    assert_eq!(rig.gets(&results), 1);
}

#[tokio::test]
async fn a_tournament_that_does_not_exist_says_so_and_is_not_followed() {
    let mut rig = connected().await;
    rig.fake.fallback(
        "GET",
        &format!("/api/tournament/{ARENA}"),
        Response::json(404, r#"{"error":"No such tournament"}"#),
    );
    rig.arena_open().await;
    assert_eq!(notice(&rig.state), Some(ArenaNotice::NotFound));
    assert_eq!(rig.state.arena().phase, ArenaPhase::Idle);
    assert_eq!(rig.state.arena().arena_id(), None);
}

// ---------------------------------------------------------------------------
// Joining (spec 3.4)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn joining_sends_pair_me_asap_and_the_password_only_in_the_body() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: mychess_app::online::ArenaCode::new("hunter2"),
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.arena_joins(), 1);
    let body = &rig.join_bodies()[0];
    assert!(body.contains("pairMeAsap=true"), "{body}");
    assert!(body.contains("password=hunter2"), "{body}");
    let urls: Vec<String> = rig
        .fake
        .requests_for("POST", &format!("/api/tournament/{ARENA}/join"))
        .into_iter()
        .map(|r| r.path)
        .collect();
    assert!(
        urls.iter().all(|u| !u.contains("hunter2")),
        "the code never reaches the URL: {urls:?}"
    );
    assert!(rig.state.arena().phase.is_active());
    assert!(rig.state.arena_engaged());
    // The log of `update` never shows the code (D3964).
    assert!(
        rig.log.iter().all(|line| !line.contains("hunter2")),
        "the code showed up in a message"
    );
}

#[tokio::test]
async fn a_wrong_entry_code_asks_for_it_again() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    rig.fake.enqueue_arena_join_error(ARENA, "Wrong entry code");
    rig.arena(ArenaMessage::Join {
        code: mychess_app::online::ArenaCode::new("nope"),
        at: Instant::now(),
    })
    .await;
    assert_eq!(notice(&rig.state), Some(ArenaNotice::WrongEntryCode));
    assert!(rig.state.take_arena_ask_code(), "the dialog opens again");
    assert_eq!(rig.state.arena().phase, ArenaPhase::Viewing);
    assert!(!rig.state.arena_engaged());
}

#[tokio::test]
async fn a_pause_that_is_not_over_schedules_exactly_one_more_try() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_PAUSED));
    rig.arena_open().await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Paused);
    rig.fake
        .enqueue_arena_join_error(ARENA, "Your pause is not over yet");
    rig.arena(ArenaMessage::Resume { at: Instant::now() }).await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::PauseNotOver { secs: Some(12) })
    );
    let armed = rig
        .timers
        .iter()
        .filter(|(kind, _)| *kind == ArenaTimer::PauseRetry)
        .count();
    assert_eq!(armed, 1, "one retry and only one (D3913)");
    // The retry goes out and is refused the same way: nothing more is armed,
    // so the app never ends up retrying forever (D3913).
    let joins = rig.arena_joins();
    rig.fake
        .enqueue_arena_join_error(ARENA, "Your pause is not over yet");
    rig.fire_timer(ArenaTimer::PauseRetry).await;
    assert_eq!(rig.arena_joins(), joins + 1);
    let armed = rig
        .timers
        .iter()
        .filter(|(kind, _)| *kind == ArenaTimer::PauseRetry)
        .count();
    assert_eq!(armed, 1, "the refused retry arms nothing more (D3913)");
    // Pressing "Resume" by hand and being refused again arms nothing either:
    // only a join that works entitles the user to another try.
    rig.fake
        .enqueue_arena_join_error(ARENA, "Your pause is not over yet");
    rig.arena(ArenaMessage::Resume { at: Instant::now() }).await;
    let armed = rig
        .timers
        .iter()
        .filter(|(kind, _)| *kind == ArenaTimer::PauseRetry)
        .count();
    assert_eq!(armed, 1);
}

#[tokio::test]
async fn restrictions_reload_the_tournament_and_show_the_verdicts() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(
        20,
        (600, 0),
        r#","verdicts":{"accepted":false,"list":[{"condition":"At least 20 rated games","verdict":"Only 12 rated games"}]}"#,
    ));
    rig.arena_open().await;
    let before = rig.arena_gets();
    rig.fake
        .enqueue_arena_join_error(ARENA, "Tournament restrictions");
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Restrictions));
    assert!(rig.arena_gets() > before, "the tournament was reloaded");
    let failed = rig.state.arena().failed_verdicts();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].verdict, "Only 12 rated games");
}

#[tokio::test]
async fn a_team_battle_and_an_unplayable_clock_are_refused_without_a_call() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), r#","teamBattle":{"teams":{}}"#));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::TeamBattle))
    );
    assert_eq!(rig.arena_joins(), 0);

    // 5+0 is below the 480 s the Board API needs (F1, D3902).
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (300, 0), ""));
    rig.arena_open().await;
    assert!(!rig.state.arena().board_compatible());
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::TimeControl))
    );
    assert_eq!(rig.arena_joins(), 0);
}

#[tokio::test]
async fn a_token_without_the_tournament_scope_cannot_join_but_still_follows() {
    let mut rig = rig_with(WITHOUT_SCOPE).await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Viewing);
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::ScopeMissing))
    );
    assert_eq!(rig.arena_joins(), 0);
}

// ---------------------------------------------------------------------------
// Pausing and leaving (spec 3.5)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn pausing_withdraws_and_keeps_following_while_leaving_drops_the_tournament() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert!(rig.state.arena_engaged());
    // The server keeps saying the user is in: `me.withdraw` decides.
    rig.arena_routes(&arena_json(20, (600, 0), ME_PAUSED));
    rig.arena(ArenaMessage::Pause { at: Instant::now() }).await;
    assert_eq!(rig.arena_withdraws(), 1);
    assert_eq!(rig.state.arena().phase, ArenaPhase::Paused);
    assert!(!rig.state.arena_engaged(), "a pause frees the other modes");

    rig.arena(ArenaMessage::Leave { at: Instant::now() }).await;
    assert_eq!(rig.arena_withdraws(), 2);
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Left));
    assert_eq!(rig.state.arena().phase, ArenaPhase::Idle);
    assert_eq!(rig.state.arena().arena_id(), None);
}

#[tokio::test]
async fn forgetting_an_active_tournament_withdraws_first() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    rig.arena(ArenaMessage::Forget { at: Instant::now() }).await;
    assert_eq!(rig.arena_withdraws(), 1, "nobody is watching (D3922)");
    assert_eq!(rig.state.arena().phase, ArenaPhase::Idle);
}

#[tokio::test]
async fn signing_out_withdraws_from_the_tournament() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    rig.online(OnlineMessage::Disconnect).await;
    assert_eq!(rig.arena_withdraws(), 1);
    assert_eq!(rig.state.arena().phase, ArenaPhase::Idle);
}

// ---------------------------------------------------------------------------
// The schedule (spec 3.7, D3912, D3930)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_pairing_timer_registers_again_and_an_old_generation_is_dropped() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    let joins = rig.arena_joins();
    rig.fire_timer(ArenaTimer::Pair).await;
    assert_eq!(rig.arena_joins(), joins + 1);
    // The body of a scheduled registration carries no password.
    let last = rig.join_bodies().pop().expect("a body");
    assert!(last.contains("pairMeAsap=true"), "{last}");
    assert!(!last.contains("password"), "{last}");
    // A timer of a generation that is gone changes nothing.
    let joins = rig.arena_joins();
    rig.arena(ArenaMessage::Timer {
        kind: ArenaTimer::Pair,
        generation: 0,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.arena_joins(), joins);
}

#[tokio::test]
async fn a_paused_user_and_closed_pairings_are_never_registered() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_PAUSED));
    rig.arena_open().await;
    assert_eq!(rig.state.arena().phase, ArenaPhase::Paused);
    assert!(
        !rig.timers.iter().any(|(kind, _)| *kind == ArenaTimer::Pair),
        "nothing is armed while paused (D3912(iv))"
    );

    let mut rig = connected().await;
    rig.arena_routes(&arena_json(
        20,
        (600, 0),
        &format!(r#","pairingsClosed":true{ME_IN}"#),
    ));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert!(
        !rig.timers.iter().any(|(kind, _)| *kind == ArenaTimer::Pair),
        "pairings are closed: nothing is armed"
    );
}

#[tokio::test]
async fn before_the_start_the_registration_waits_for_the_last_two_minutes() {
    let mut rig = connected().await;
    // 300 s to the start: too early to register (D3912(iii)).
    rig.arena_routes(&arena_json(10, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert!(
        !rig.timers.iter().any(|(kind, _)| *kind == ArenaTimer::Pair),
        "the start is still far: {:?}",
        rig.timers
    );
    // Within two minutes the schedule starts.
    rig.arena_routes(
        &arena_json(10, (600, 0), ME_IN)
            .replace(r#""secondsToStart":300"#, r#""secondsToStart":100"#),
    );
    rig.arena(ArenaMessage::Refresh { at: Instant::now() })
        .await;
    assert!(
        rig.timers.iter().any(|(kind, _)| *kind == ArenaTimer::Pair),
        "within two minutes the registration begins"
    );
}

#[tokio::test]
async fn three_failed_registrations_in_a_row_warn_once() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    for _ in 0..3 {
        rig.fake.enqueue(
            "POST",
            &format!("/api/tournament/{ARENA}/join"),
            Response::json(503, r#"{"error":"later"}"#),
        );
        rig.fire_timer(ArenaTimer::Pair).await;
    }
    assert_eq!(notice(&rig.state), Some(ArenaNotice::PairingStuck));
    assert!(
        rig.state.arena().phase.is_active(),
        "a failed registration does not throw the user out"
    );
}

#[tokio::test]
async fn the_poll_timer_asks_the_server_again_and_a_manual_refresh_is_rate_limited() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    // Only the panel keeps a tournament the user did not enter polled
    // (D3930).
    rig.arena_panel(true).await;
    let before = rig.arena_gets();
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(rig.arena_gets(), before + 1);
    // Two manual refreshes inside five seconds: only the first goes out.
    let at = Instant::now();
    rig.arena(ArenaMessage::Refresh { at }).await;
    let after_first = rig.arena_gets();
    rig.arena(ArenaMessage::Refresh { at }).await;
    assert_eq!(rig.arena_gets(), after_first, "D3930: one call per 5 s");
}

#[tokio::test]
async fn a_failed_poll_keeps_the_old_data_on_screen() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    // The user only watches: without the panel in the layout there is no
    // polling at all (D3930).
    rig.arena_panel(true).await;
    assert!(rig.state.arena().view().is_some());
    rig.fake.enqueue(
        "GET",
        &format!("/api/tournament/{ARENA}"),
        Response::json(500, r#"{"error":"oops"}"#),
    );
    rig.fire_timer(ArenaTimer::Poll).await;
    let view = rig.state.arena().view().expect("the old view stays");
    assert_eq!(view.header.name, "Friends Rapid Arena");
    assert_eq!(rig.state.arena().phase, ArenaPhase::Viewing);
}

#[tokio::test]
async fn changing_the_clock_to_one_mychess_cannot_play_pauses_the_user() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert!(rig.state.arena_engaged());
    let withdraws = rig.arena_withdraws();
    // The organizer drops it to 3+0 (D3902).
    rig.arena_routes(&arena_json(20, (180, 0), ME_IN));
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(
        rig.arena_withdraws(),
        withdraws + 1,
        "the user is pulled out of a clock MyChess cannot play"
    );
}

/// Regression: the server is under no obligation to describe the user as
/// withdrawn right after the `withdraw`. While it kept saying he was in, the
/// withdrawal was sent again on every description, and `update` and its
/// effects went in circles until the process ran the machine out of memory.
#[tokio::test]
async fn a_server_that_keeps_the_user_in_an_unplayable_clock_is_withdrawn_once() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena_panel(true).await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    let withdraws = rig.arena_withdraws();
    // 3+0 from now on, and `me` never shows the withdrawal.
    rig.arena_routes(&arena_json(20, (180, 0), ME_IN));
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(rig.arena_withdraws(), withdraws + 1);
    // `PausedUnplayable` explains it and the answer of the `withdraw` leaves
    // `Paused` as the last word.
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Paused));
    // Every later description of the same bad clock withdraws nothing more,
    // and the panel keeps saying "paused" even though `me` still shows the
    // user as entered: he must not be shown waiting for a pairing that
    // MyChess could not play (D3902).
    for _ in 0..3 {
        rig.fire_timer(ArenaTimer::Poll).await;
        assert_eq!(
            rig.state.arena().phase,
            ArenaPhase::Paused,
            "the server says he is in, but MyChess does not play this clock"
        );
        assert!(!rig.state.arena_engaged(), "nothing is risked on a pairing");
    }
    assert_eq!(
        rig.arena_withdraws(),
        withdraws + 1,
        "withdrawn once and only once (D3902)"
    );
    // The organizer puts a playable clock back: a later change may pull the
    // user out again.
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.fire_timer(ArenaTimer::Poll).await;
    rig.arena_routes(&arena_json(20, (180, 0), ME_IN));
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(
        rig.arena_withdraws(),
        withdraws + 2,
        "a fresh change is withdrawn again"
    );
}

/// Regression: the guard that stops the withdrawal from repeating must not
/// swallow a withdrawal that never got through. While the server still shows
/// the user as entered in a clock MyChess cannot play, he can be paired and
/// lose by `noStart`, so a refused `withdraw` is tried again (D3902).
#[tokio::test]
async fn a_withdrawal_the_server_refuses_is_tried_again_on_the_next_description() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ME_IN));
    rig.arena_open().await;
    rig.arena_panel(true).await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    let withdraws = rig.arena_withdraws();
    // The organizer drops it to 3+0 and the withdrawal fails.
    rig.arena_routes(&arena_json(20, (180, 0), ME_IN));
    rig.fake.enqueue(
        "POST",
        &format!("/api/tournament/{ARENA}/withdraw"),
        Response::json(503, r#"{"error":"later"}"#),
    );
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(rig.arena_withdraws(), withdraws + 1, "it was attempted");
    // Still entered: the next description tries once more, and that one works.
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(
        rig.arena_withdraws(),
        withdraws + 2,
        "a refused withdrawal is not given up on"
    );
    // Now that it went through, it is not repeated.
    rig.fire_timer(ArenaTimer::Poll).await;
    assert_eq!(
        rig.arena_withdraws(),
        withdraws + 2,
        "and only then it stops"
    );
}

// ---------------------------------------------------------------------------
// The standing (spec 3.8, D3931)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn the_page_of_the_standing_is_asked_for_and_clamped_to_five() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(20, (600, 0), ""));
    rig.arena_open().await;
    rig.arena(ArenaMessage::Page {
        page: 3,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.state.arena().page, 3);
    let asked = rig
        .fake
        .requests_for("GET", &format!("/api/tournament/{ARENA}"))
        .into_iter()
        .any(|r| r.query.contains("page=3"));
    assert!(asked, "the page is a query parameter");
    rig.arena(ArenaMessage::Page {
        page: 99,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.state.arena().page, 5, "D3931: five pages at most");
}

#[tokio::test]
async fn the_view_marks_the_line_of_the_user_and_lists_the_duels() {
    let mut rig = connected().await;
    rig.arena_routes(&arena_json(
        20,
        (600, 0),
        &format!(
            r#","duels":[{{"id":"game0001","p":[{{"n":"ana","r":1810}},{{"n":"beto","r":1745}}]}}]{ME_IN}"#
        ),
    ));
    rig.arena_open().await;
    let view = rig.state.arena().view().expect("a view");
    assert!(view.standing[1].is_me, "Bob is the user");
    assert!(!view.standing[0].is_me);
    assert_eq!(view.duels.len(), 1);
    assert_eq!(view.duels[0].game_id, "game0001");
    assert_eq!(view.me.expect("my standing").rank, 2);
}
