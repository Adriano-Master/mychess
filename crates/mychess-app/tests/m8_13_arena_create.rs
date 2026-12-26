//! M8-13d contract tests: creating, editing and ending an Arena tournament
//! (spec `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice d).
//!
//! Everything runs against the fake Lichess; no test waits for real time and
//! the clock of the form is always injected (D3943).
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
    ArenaCode, ArenaDraft, ArenaField, ArenaFormIssue, ArenaMessage, ArenaNotice, ArenaRefusal,
    DraftStart, OnlineNotice,
};
use mychess_online::testing::Response;
use std::time::Instant;

/// The scopes of a token that may create tournaments (D3901).
const WITH_SCOPE: &str = "board:play, challenge:write, tournament:write";
/// 2026-10-29 21:25:00 UTC.
const NOW_MS: u64 = 1_793_309_100_000;

fn notice(state: &mychess_app::AppState) -> Option<ArenaNotice> {
    match state.notice.as_ref() {
        Some(AppNotice::Online(OnlineNotice::Arena(notice))) => Some(notice.clone()),
        _ => None,
    }
}

async fn connected() -> Rig {
    let mut rig = Rig::build(Opts {
        games: 1,
        scopes: WITH_SCOPE,
        ..Opts::default()
    })
    .await;
    rig.connect().await;
    rig
}

/// A rig whose `POST /api/tournament` answers with the tournament `body`.
async fn creating(body: &str) -> Rig {
    let rig = connected().await;
    rig.arena_routes(body);
    rig.fake
        .fallback("POST", "/api/tournament", Response::json(200, body));
    rig
}

fn draft(join_on_create: bool) -> Box<ArenaDraft> {
    Box::new(ArenaDraft {
        name: "Friends Rapid Arena".to_owned(),
        join_on_create,
        ..ArenaDraft::default()
    })
}

async fn create(rig: &mut Rig, draft: Box<ArenaDraft>) {
    rig.arena(ArenaMessage::Create {
        draft,
        now_ms: NOW_MS,
        at: Instant::now(),
    })
    .await;
}

fn creates(rig: &Rig) -> usize {
    rig.posts("/api/tournament")
}

// ---------------------------------------------------------------------------
// Creating (spec 3.10, D3940, D3946, D3947)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_created_tournament_shows_its_link_and_is_followed() {
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    create(&mut rig, draft(false)).await;
    let created = rig
        .state
        .arena()
        .created
        .clone()
        .expect("the tournament that was created");
    assert_eq!(created.id, ARENA);
    assert_eq!(
        created.link,
        format!("https://lichess.org/tournament/{ARENA}")
    );
    assert_eq!(created.name, "Friends Rapid Arena");
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Created));
    // The panel follows it without asking the server again for what the
    // answer of the creation already brought.
    assert!(rig.state.arena().phase.is_following());
    assert_eq!(rig.state.arena().arena_id(), Some(ARENA));
    assert!(!rig.state.arena().busy_form);
    assert!(rig.state.arena().form_issues.is_empty());
}

#[tokio::test]
async fn joining_on_create_registers_the_organizer() {
    // Lichess does not put the creator in the tournament when the creation
    // comes from OAuth: the box asks for it (D3946).
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    create(&mut rig, draft(true)).await;
    assert_eq!(rig.arena_joins(), 1);
}

#[tokio::test]
async fn a_creation_without_the_box_does_not_register_anybody() {
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    create(&mut rig, draft(false)).await;
    assert_eq!(rig.arena_joins(), 0);
}

#[tokio::test]
async fn the_password_of_the_creation_is_sent_and_then_forgotten() {
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    let mut form = draft(false);
    form.password = ArenaCode::new("letmein");
    create(&mut rig, form).await;
    let bodies = rig.fake.requests_for("POST", "/api/tournament");
    assert_eq!(bodies.len(), 1);
    assert!(
        bodies[0].body.contains("password=letmein"),
        "{:?}",
        bodies[0].body
    );
    // Nothing of the tournament keeps it afterwards.
    let state = format!("{:?}", rig.state.arena());
    assert!(!state.contains("letmein"), "{state}");
    assert!(!format!("{:?}", rig.state.prefs.online).contains("letmein"));
}

#[tokio::test]
async fn a_field_the_server_refuses_comes_back_on_that_field() {
    let mut rig = connected().await;
    rig.fake
        .enqueue_arena_form_error("", "clockTime", "Invalid value");
    create(&mut rig, draft(false)).await;
    assert_eq!(
        notice(&rig.state),
        Some(ArenaNotice::Refused(ArenaRefusal::Form))
    );
    let issues = &rig.state.arena().form_issues;
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].field(), ArenaField::Clock);
    assert_eq!(issues[0].server_message(), Some("Invalid value"));
    assert!(rig.state.arena().created.is_none());
    assert!(!rig.state.arena().busy_form);
}

#[tokio::test]
async fn an_answer_that_could_not_be_read_is_never_sent_again() {
    // "The answer did not arrive": the user checks at lichess.org, because a
    // second attempt could create a second tournament (D3947).
    let mut rig = connected().await;
    rig.fake
        .fallback("POST", "/api/tournament", Response::json(200, "{not json"));
    create(&mut rig, draft(false)).await;
    assert_eq!(notice(&rig.state), Some(ArenaNotice::CreateUncertain));
    assert_eq!(creates(&rig), 1, "the creation is never repeated");
    assert!(rig.state.arena().created.is_none());
}

#[tokio::test]
async fn a_creation_in_flight_takes_no_second_click() {
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    rig.state.online.arena.busy_form = true;
    create(&mut rig, draft(false)).await;
    assert_eq!(creates(&rig), 0);
}

// ---------------------------------------------------------------------------
// Editing and ending (spec 3.10(6) and (7), D3948, D3949)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn saving_the_form_of_a_tournament_sends_it_and_says_so() {
    let mut rig = creating(&arena_json(10, (600, 0), "")).await;
    rig.arena_open().await;
    rig.fake.fallback(
        "POST",
        &format!("/api/tournament/{ARENA}"),
        Response::json(200, &arena_json(10, (600, 0), "")),
    );
    let mut form = rig
        .state
        .arena()
        .edit_draft()
        .expect("the form of the tournament being followed");
    form.description = "A friendly arena".to_owned();
    rig.arena(ArenaMessage::Save {
        draft: Box::new(form),
        // The tournament has not started: its own start is still ahead.
        now_ms: NOW_MS - 600_000,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.posts(&format!("/api/tournament/{ARENA}")), 1);
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Saved));
    assert!(!rig.state.arena().busy_form);
}

#[tokio::test]
async fn the_form_of_an_edit_starts_from_the_tournament_without_its_password() {
    let mut rig = creating(&arena_json(20, (600, 0), "")).await;
    rig.arena_open().await;
    let form = rig.state.arena().edit_draft().expect("a form");
    assert_eq!(form.name, "Friends Rapid Arena");
    assert_eq!(form.clock_secs, 600);
    assert_eq!(form.minutes, 60);
    assert!(form.password.is_none(), "the server never sends it back");
    assert!(!form.join_on_create, "an edit does not join anybody");
    assert!(matches!(form.start, DraftStart::At { .. }));
}

#[tokio::test]
async fn a_tournament_that_began_is_saved_without_its_frozen_fields() {
    // Regression: the form of a running tournament starts with the start it
    // already has, which is in the past. Validating that would refuse every
    // save, and sending it would be refused by Lichess (spec 2.3, D3948).
    let mut rig = creating(&arena_json(20, (600, 0), "")).await;
    rig.arena_open().await;
    rig.fake.fallback(
        "POST",
        &format!("/api/tournament/{ARENA}"),
        Response::json(200, &arena_json(20, (600, 0), "")),
    );
    let mut form = rig.state.arena().edit_draft().expect("a form");
    form.description = "Running already".to_owned();
    // A clock the user tried to change is put back: it is frozen too.
    form.clock_secs = 300;
    rig.arena(ArenaMessage::Save {
        draft: Box::new(form),
        now_ms: NOW_MS,
        at: Instant::now(),
    })
    .await;
    let sent = rig
        .fake
        .requests_for("POST", &format!("/api/tournament/{ARENA}"));
    assert_eq!(
        sent.len(),
        1,
        "the save was refused: {:?}",
        rig.state.arena().form_issues
    );
    assert!(!sent[0].body.contains("startDate"), "{:?}", sent[0].body);
    assert!(!sent[0].body.contains("waitMinutes"), "{:?}", sent[0].body);
    assert!(sent[0].body.contains("clockTime=10"), "{:?}", sent[0].body);
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Saved));
}

#[tokio::test]
async fn ending_a_tournament_only_calls_after_the_answer_is_yes() {
    let mut rig = creating(&arena_json(20, (600, 0), "")).await;
    rig.arena_open().await;
    let terminate = format!("/api/tournament/{ARENA}/terminate");
    rig.arena(ArenaMessage::Terminate {
        confirmed: false,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.posts(&terminate), 0, "the question comes first");
    rig.arena(ArenaMessage::Terminate {
        confirmed: true,
        at: Instant::now(),
    })
    .await;
    assert_eq!(rig.posts(&terminate), 1);
    assert_eq!(notice(&rig.state), Some(ArenaNotice::Terminated));
}

// ---------------------------------------------------------------------------
// The form itself (pure: no rig)
// ---------------------------------------------------------------------------

#[test]
fn the_preview_crosses_midnight_a_month_and_a_leap_day() {
    let at = |text: &str, minutes: u16| ArenaDraft {
        minutes,
        start: DraftStart::At {
            text: text.to_owned(),
        },
        ..ArenaDraft::default()
    };
    // Midnight: a tournament that starts at 23:30 ends on the next day.
    let preview = at("2026-10-29 23:30", 60)
        .preview(NOW_MS)
        .expect("a preview");
    assert_eq!(preview.start_utc, "2026-10-29 23:30");
    assert_eq!(preview.end_utc, "2026-10-30 00:30");
    // The turn of a month.
    let preview = at("2026-10-31 23:30", 60)
        .preview(NOW_MS)
        .expect("a preview");
    assert_eq!(preview.end_utc, "2026-11-01 00:30");
    // The turn of a year.
    let preview = at("2026-12-31 23:30", 60)
        .preview(NOW_MS)
        .expect("a preview");
    assert_eq!(preview.end_utc, "2027-01-01 00:30");
    // A leap day: 2028-02-28 23:30 plus one hour is the 29th.
    let preview = at("2028-02-28 23:30", 60)
        .preview(NOW_MS)
        .expect("a preview");
    assert_eq!(preview.end_utc, "2028-02-29 00:30");
    // And the day after the leap day is the 1st of March.
    let preview = at("2028-02-29 23:30", 60)
        .preview(NOW_MS)
        .expect("a preview");
    assert_eq!(preview.end_utc, "2028-03-01 00:30");
    // A start that cannot be read has no preview at all.
    assert!(at("tomorrow", 60).preview(NOW_MS).is_none());
}

#[test]
fn the_preview_of_a_wait_counts_from_the_clock_that_is_given() {
    let draft = ArenaDraft {
        start: DraftStart::In { minutes: 5 },
        ..ArenaDraft::default()
    };
    let preview = draft.preview(NOW_MS).expect("a preview");
    assert_eq!(preview.start_utc, "2026-10-29 21:30");
    // The same form an hour later starts an hour later: nothing here reads
    // the clock of the machine (D3943).
    let later = draft.preview(NOW_MS + 3_600_000).expect("a preview");
    assert_eq!(later.start_utc, "2026-10-29 22:30");
}

#[test]
fn every_problem_of_the_form_knows_its_field_and_what_to_say() {
    let draft = ArenaDraft {
        name: "L".to_owned(),
        clock_secs: 1800,
        increment_secs: 0,
        minutes: 20,
        allow_list: "ana\nnot_a_name!".to_owned(),
        ..ArenaDraft::default()
    };
    let issues = draft.to_setup(NOW_MS).expect_err("several problems");
    let fields: Vec<ArenaField> = issues.iter().map(ArenaFormIssue::field).collect();
    assert!(fields.contains(&ArenaField::Name), "{fields:?}");
    assert!(fields.contains(&ArenaField::Minutes), "{fields:?}");
    assert!(fields.contains(&ArenaField::AllowList), "{fields:?}");
    // Every one of them has a text, and the one of the allow list says
    // which line is wrong (counted from 1, as the user sees it).
    for issue in &issues {
        assert!(issue.message_key().is_some(), "{issue:?}");
        assert!(issue.server_message().is_none(), "{issue:?}");
    }
    let allow = issues
        .iter()
        .find(|i| i.field() == ArenaField::AllowList)
        .expect("the problem of the allow list");
    assert_eq!(allow.line(), Some(2));
}

#[test]
fn a_problem_of_the_server_keeps_its_own_text_and_finds_its_field() {
    for (field, wanted) in [
        ("clockTime", ArenaField::Clock),
        ("clockIncrement", ArenaField::Increment),
        ("minutes", ArenaField::Minutes),
        ("startDate", ArenaField::Start),
        ("conditions.minRating.rating", ArenaField::MinRating),
        ("conditions.allowList", ArenaField::AllowList),
        // Whatever the API adds, and `global`, belong to the form as a
        // whole: they are shown, never dropped.
        ("global", ArenaField::Other),
        ("somethingNew", ArenaField::Other),
    ] {
        let issue = ArenaFormIssue::Server {
            field: field.to_owned(),
            message: "Invalid value".to_owned(),
        };
        assert_eq!(issue.field(), wanted, "{field}");
        assert_eq!(issue.server_message(), Some("Invalid value"));
        assert!(issue.message_key().is_none(), "{field}");
    }
}
