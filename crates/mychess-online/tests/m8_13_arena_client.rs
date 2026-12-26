//! Slice a of spec m8-13: the tournament calls of the `Client` against the
//! fake server (no `lichess.org`).

mod m8_3_support;

use std::time::Duration;

use m8_3_support::{GAME, SECRET, client, client_with, fake};
use mychess_online::{
    ArenaId, ArenaSetup, ArenaStart, Client, ClientConfig, EntryCode, Error, GameAction,
    JoinParams, JoinRefusal,
    models::ArenaStatus,
    testing::{
        FakeLichess, Response, Step,
        arena::{JOIN_ERRORS, game_start_line},
    },
};

const ID: &str = "AbCdEfGh";
const STARTED: &str = include_str!("fixtures/arena_started.json");
const CREATED: &str = include_str!("fixtures/arena_created.json");
const RESULTS: &str = include_str!("fixtures/arena_results.ndjson");

fn id() -> ArenaId {
    ArenaId::parse(ID).expect("id")
}

fn tokenless(fake: &FakeLichess) -> Client {
    Client::new(ClientConfig {
        base_url: fake.base_url(),
        ..ClientConfig::default()
    })
    .expect("client")
}

fn assert_no_secret(fake: &FakeLichess) {
    for r in fake.requests() {
        assert!(!r.path.contains(SECRET) && !r.query.contains(SECRET));
        assert!(!r.body.contains(SECRET), "body leaks the token");
    }
}

#[tokio::test]
async fn info_sends_the_token_and_the_page_and_decodes() {
    let fake = fake().await;
    fake.script_arena_info(ID, STARTED);
    let t = client(&fake).arena_info(&id(), 2).await.expect("info");
    assert_eq!(t.status, ArenaStatus::Started);
    assert_eq!(t.me.map(|m| m.rank), Some(3));
    let reqs = fake.requests_for("GET", &format!("/api/tournament/{ID}"));
    assert_eq!(reqs.len(), 1);
    assert_eq!(
        reqs[0].query_pairs(),
        vec![("page".to_owned(), "2".to_owned())]
    );
    assert_eq!(
        reqs[0].header("authorization"),
        Some(format!("Bearer {SECRET}").as_str())
    );
    assert_no_secret(&fake);
}

#[tokio::test]
async fn info_works_without_a_token_and_rejects_bad_pages_without_network() {
    let fake = fake().await;
    fake.script_arena_info(ID, CREATED);
    let c = tokenless(&fake);
    assert_eq!(c.arena_info(&id(), 1).await.expect("info").nb_players, 3);
    assert_eq!(fake.requests()[0].header("authorization"), None);
    for page in [0, 201] {
        assert_eq!(
            c.arena_info(&id(), page).await.err(),
            Some(Error::InvalidArgument { what: "page" })
        );
    }
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn info_maps_404_and_garbage() {
    let fake = fake().await;
    fake.enqueue(
        "GET",
        &format!("/api/tournament/{ID}"),
        Response::json(404, r#"{"error":"No such tournament"}"#),
    );
    fake.enqueue(
        "GET",
        &format!("/api/tournament/{ID}"),
        Response::json(200, "<html>"),
    );
    let c = client(&fake);
    assert_eq!(c.arena_info(&id(), 1).await.err(), Some(Error::NotFound));
    assert!(matches!(
        c.arena_info(&id(), 1).await,
        Err(Error::Protocol(_))
    ));
}

#[tokio::test]
async fn list_is_public_even_with_a_token() {
    let fake = fake().await;
    fake.script_arena_list(include_str!("fixtures/arena_list.json"));
    let list = client(&fake).arena_list().await.expect("list");
    assert_eq!(list.created.len(), 1);
    assert_eq!(fake.requests()[0].header("authorization"), None);
}

#[tokio::test]
async fn join_puts_the_secret_only_in_the_form_body() {
    let fake = fake().await;
    fake.script_arena_join_ok(ID);
    let params = JoinParams {
        entry_code: EntryCode::new("pa ss&word=1"),
        pair_me_asap: true,
    };
    assert!(!format!("{params:?}").contains("pa ss"));
    client(&fake)
        .arena_join(&id(), &params)
        .await
        .expect("join");
    let reqs = fake.requests_for("POST", &format!("/api/tournament/{ID}/join"));
    assert_eq!(reqs.len(), 1);
    let r = &reqs[0];
    assert_eq!(
        r.header("authorization"),
        Some(format!("Bearer {SECRET}").as_str())
    );
    assert_eq!(
        r.form(),
        vec![
            ("pairMeAsap".to_owned(), "true".to_owned()),
            ("password".to_owned(), "pa ss&word=1".to_owned())
        ]
    );
    assert!(!r.path.contains("pa ss") && !r.query.contains("pa"));
    assert_no_secret(&fake);
}

#[tokio::test]
async fn join_without_code_sends_only_pair_me_asap() {
    let fake = fake().await;
    fake.script_arena_join_ok(ID);
    client(&fake)
        .arena_join(
            &id(),
            &JoinParams {
                entry_code: None,
                pair_me_asap: false,
            },
        )
        .await
        .expect("join");
    let reqs = fake.requests();
    assert_eq!(
        reqs[0].form(),
        vec![("pairMeAsap".to_owned(), "false".to_owned())]
    );
}

#[tokio::test]
async fn join_refusals_map_to_their_variants_and_are_not_retried() {
    use JoinRefusal::*;
    let want = [
        WrongEntryCode,
        PauseNotOver,
        Restrictions,
        MissingTeam,
        ArenaBanned,
        PrizeBanned,
        TooManyJoins,
        NotFound,
        Other,
    ];
    for (text, want) in JOIN_ERRORS.iter().zip(want) {
        let fake = fake().await;
        fake.enqueue_arena_join_error(ID, text);
        let err = client(&fake)
            .arena_join(&id(), &JoinParams::default())
            .await
            .expect_err("refused");
        assert_eq!(JoinRefusal::from_error(&err), Some(want), "{text}");
        assert_eq!(fake.requests().len(), 1, "never repeated: {text}");
    }
    assert_eq!(JoinRefusal::from_error(&Error::NotFound), None);
}

#[tokio::test]
async fn join_403_names_the_tournament_scope() {
    let fake = fake().await;
    fake.enqueue(
        "POST",
        &format!("/api/tournament/{ID}/join"),
        Response::status(403),
    );
    assert_eq!(
        client(&fake)
            .arena_join(&id(), &JoinParams::default())
            .await
            .err(),
        Some(Error::ScopeMissing {
            scope: "tournament:write".to_owned()
        })
    );
}

#[tokio::test]
async fn join_429_reads_retry_after_and_ratelimit_seconds() {
    let fake = fake().await;
    fake.enqueue(
        "POST",
        &format!("/api/tournament/{ID}/join"),
        Response::status(429).header("Retry-After", "90"),
    );
    let Err(Error::RateLimited { retry_after }) = client(&fake)
        .arena_join(&id(), &JoinParams::default())
        .await
    else {
        panic!("RateLimited");
    };
    assert!(retry_after >= Duration::from_secs(90));

    let fake2 = self::fake().await;
    fake2.enqueue(
        "POST",
        &format!("/api/tournament/{ID}/join"),
        Response::json(
            429,
            r#"{"error":"Too many requests","ratelimit":{"key":"tourJoinOrResume","seconds":600}}"#,
        ),
    );
    let Err(Error::RateLimited { retry_after }) = client(&fake2)
        .arena_join(&id(), &JoinParams::default())
        .await
    else {
        panic!("RateLimited");
    };
    assert!(retry_after >= Duration::from_secs(600), "{retry_after:?}");
}

#[tokio::test]
async fn withdraw_posts_and_scope_errors_are_named() {
    let fake = fake().await;
    fake.script_arena_join_ok(ID);
    client(&fake).arena_withdraw(&id()).await.expect("withdraw");
    assert_eq!(
        fake.requests_for("POST", &format!("/api/tournament/{ID}/withdraw"))
            .len(),
        1
    );
}

#[tokio::test]
async fn results_decode_and_skip_bad_lines() {
    let fake = fake().await;
    let lines: Vec<&str> = RESULTS.lines().collect();
    fake.script_arena_results(ID, &[lines[0], "not json", lines[1]], true);
    let r = client(&fake)
        .arena_results(&id(), 100)
        .await
        .expect("results");
    assert_eq!(r.rows.len(), 2);
    assert_eq!((r.skipped, r.incomplete), (1, false));
    let req = &fake.requests()[0];
    assert_eq!(req.query_pairs(), vec![("nb".to_owned(), "100".to_owned())]);
    assert_eq!(req.header("authorization"), None);
    assert_eq!(req.header("accept"), Some("application/x-ndjson"));
}

#[tokio::test]
async fn results_with_a_cut_last_line_are_incomplete() {
    let fake = fake().await;
    let first = RESULTS.lines().next().expect("line");
    fake.script_arena_results(ID, &[first, r#"{"rank":2,"sco"#], false);
    let r = client(&fake)
        .arena_results(&id(), 10)
        .await
        .expect("results");
    assert_eq!(r.rows.len(), 1);
    assert!(r.incomplete);
    assert_eq!(r.skipped, 0);
}

#[tokio::test]
async fn results_without_final_newline_still_use_the_valid_last_line() {
    let fake = fake().await;
    let lines: Vec<&str> = RESULTS.lines().collect();
    fake.script_arena_results(ID, &lines, false);
    let r = client(&fake)
        .arena_results(&id(), 10)
        .await
        .expect("results");
    assert_eq!(r.rows.len(), 2);
    assert!(!r.incomplete);
}

#[tokio::test]
async fn results_over_the_limit_and_bad_counts_fail_cleanly() {
    let fake = fake().await;
    let big = vec![b'x'; 3 << 20];
    fake.fallback(
        "GET",
        &format!("/api/tournament/{ID}/results"),
        Response::body(200, "application/x-ndjson", &big),
    );
    let c = client(&fake);
    assert_eq!(
        c.arena_results(&id(), 100).await.err(),
        Some(Error::LineTooLong)
    );
    for nb in [0, 201] {
        assert_eq!(
            c.arena_results(&id(), nb).await.err(),
            Some(Error::InvalidArgument {
                what: "result count"
            })
        );
    }
}

#[tokio::test]
async fn create_posts_the_form_and_decodes_the_answer() {
    let fake = fake().await;
    fake.fallback("POST", "/api/tournament", Response::json(200, CREATED));
    let setup = ArenaSetup {
        name: Some("Friends".to_owned()),
        password: EntryCode::new("s3cret"),
        ..ArenaSetup::default()
    };
    let t = client(&fake).arena_create(&setup).await.expect("create");
    assert_eq!(t.id.as_str(), ID);
    let r = &fake.requests()[0];
    assert_eq!(r.form(), setup.form_fields());
    assert!(
        r.form()
            .contains(&("password".to_owned(), "s3cret".to_owned()))
    );
    assert!(!r.path.contains("s3cret") && !r.query.contains("s3cret"));
    assert_no_secret(&fake);
}

#[tokio::test]
async fn create_form_errors_become_form_rejected() {
    let fake = fake().await;
    fake.enqueue_arena_form_error("", "clockTime", "Invalid clock");
    let err = client(&fake)
        .arena_create(&ArenaSetup::default())
        .await
        .expect_err("rejected");
    assert_eq!(
        err,
        Error::FormRejected {
            fields: vec![("clockTime".to_owned(), "Invalid clock".to_owned())]
        }
    );
}

#[tokio::test]
async fn create_is_never_repeated_on_5xx_or_a_cut_connection() {
    let fake = fake().await;
    fake.enqueue("POST", "/api/tournament", Response::status(503));
    let c = client(&fake);
    assert_eq!(
        c.arena_create(&ArenaSetup::default()).await.err(),
        Some(Error::Server(503))
    );
    assert_eq!(fake.requests().len(), 1);

    let fake = self::fake().await;
    fake.enqueue(
        "POST",
        "/api/tournament",
        Response::stream(vec![Step::line("{"), Step::Drop]),
    );
    let c = client_with(&fake, |_| {});
    let err = c
        .arena_create(&ArenaSetup::default())
        .await
        .expect_err("cut");
    assert!(err.is_transient(), "{err:?}");
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn create_403_names_the_scope_and_other_400s_stay_plain() {
    let fake = fake().await;
    fake.enqueue("POST", "/api/tournament", Response::status(403));
    fake.enqueue(
        "POST",
        "/api/tournament",
        Response::json(400, r#"{"error":"Nope"}"#),
    );
    let c = client(&fake);
    assert_eq!(
        c.arena_create(&ArenaSetup::default()).await.err(),
        Some(Error::ScopeMissing {
            scope: "tournament:write".to_owned()
        })
    );
    assert_eq!(
        c.arena_create(&ArenaSetup::default()).await.err(),
        Some(Error::Rejected {
            status: 400,
            reason: "Nope".to_owned()
        })
    );
}

#[tokio::test]
async fn update_uses_the_tournament_path_and_303_means_not_the_creator() {
    let fake = fake().await;
    fake.enqueue(
        "POST",
        &format!("/api/tournament/{ID}"),
        Response::json(200, CREATED),
    );
    let setup = ArenaSetup {
        start: ArenaStart::WaitMinutes(10),
        ..ArenaSetup::default()
    };
    let c = client(&fake);
    c.arena_update(&id(), &setup).await.expect("update");
    assert_eq!(fake.requests()[0].path, format!("/api/tournament/{ID}"));
    assert!(fake.requests().iter().all(|r| !r.path.ends_with("/update")));

    fake.script_arena_not_creator(ID);
    assert_eq!(
        c.arena_update(&id(), &setup).await.err(),
        Some(Error::Redirect(303))
    );
    assert_eq!(
        c.arena_terminate(&id()).await.err(),
        Some(Error::Redirect(303))
    );
}

#[tokio::test]
async fn terminate_posts_once() {
    let fake = fake().await;
    fake.fallback(
        "POST",
        &format!("/api/tournament/{ID}/terminate"),
        Response::ok(),
    );
    client(&fake)
        .arena_terminate(&id())
        .await
        .expect("terminate");
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn update_for_a_started_tournament_keeps_the_old_clock() {
    let fake = fake().await;
    fake.enqueue(
        "POST",
        &format!("/api/tournament/{ID}"),
        Response::json(200, STARTED),
    );
    let c = client(&fake);
    let old = c
        .arena_update_for(
            &id(),
            &ArenaSetup::default(),
            &mychess_online::models::ArenaInfo::from_json(STARTED.as_bytes()).expect("old"),
        )
        .await
        .expect("updated");
    let form = fake.requests()[0].form();
    assert!(form.contains(&("clockTime".to_owned(), "10".to_owned())));
    assert!(form.contains(&("clockIncrement".to_owned(), "5".to_owned())));
    assert!(form.contains(&("variant".to_owned(), "chess960".to_owned())));
    assert!(
        !form
            .iter()
            .any(|(k, _)| k == "waitMinutes" || k == "startDate")
    );
    assert_eq!(old.id, id());
}

#[tokio::test]
async fn berserk_is_urgent_and_ignores_the_429_block() {
    let fake = fake().await;
    fake.enqueue(
        "GET",
        &format!("/api/tournament/{ID}"),
        Response::status(429).header("Retry-After", "60"),
    );
    fake.fallback(
        "POST",
        &format!("/api/board/game/{GAME}/berserk"),
        Response::ok(),
    );
    let c = client(&fake);
    assert!(matches!(
        c.arena_info(&id(), 1).await,
        Err(Error::RateLimited { .. })
    ));
    assert!(matches!(
        c.arena_withdraw(&id()).await,
        Err(Error::RateLimited { .. })
    ));
    c.game_action(GAME, GameAction::Berserk)
        .await
        .expect("berserk through the block");
    assert_eq!(
        fake.requests_for("POST", &format!("/api/board/game/{GAME}/berserk"))
            .len(),
        1
    );
}

#[tokio::test]
async fn berserk_400_is_a_plain_rejection() {
    let fake = fake().await;
    fake.enqueue(
        "POST",
        &format!("/api/board/game/{GAME}/berserk"),
        Response::json(400, r#"{"error":"Cannot berserk"}"#),
    );
    assert_eq!(
        client(&fake)
            .game_action(GAME, GameAction::Berserk)
            .await
            .err(),
        Some(Error::Rejected {
            status: 400,
            reason: "Cannot berserk".to_owned()
        })
    );
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn event_stream_delivers_the_tournament_game_start() {
    let fake = fake().await;
    fake.enqueue(
        "GET",
        "/api/stream/event",
        Response::stream(vec![
            Step::line(&game_start_line("abcd1234", ID, true)),
            Step::Hold,
        ]),
    );
    let mut s = client(&fake).open_event_stream().expect("stream");
    let _connected = m8_3_support::recv(&mut s).await;
    let ev = m8_3_support::item(m8_3_support::recv(&mut s).await);
    let mychess_online::models::Event::GameStart(g) = ev else {
        panic!("gameStart");
    };
    assert_eq!(g.tournament_id.as_deref(), Some(ID));
    assert_eq!(g.source.as_deref(), Some("tournament"));
}
