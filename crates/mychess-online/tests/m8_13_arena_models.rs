//! Slice a of spec m8-13: tolerant decoding of the tournament models, the
//! tournament reference parser, the `gameStart` additions and the scopes.
//! No network.

use mychess_online::{
    AccountInfo, ArenaId, ArenaRef, GameAction, JoinRefusal,
    models::{
        Account, ArenaClock, ArenaInfo, ArenaList, ArenaResult, ArenaStatus, Event,
        parse_iso8601_ms,
    },
    oauth::{SCOPES_ARENA, SCOPES_BASE, authorize_url_with_scopes},
    parse_arena_ref, parse_game_ref,
    testing::arena::{JOIN_ERRORS, game_start_line},
};
use proptest::prelude::*;

const CREATED: &str = include_str!("fixtures/arena_created.json");
const STARTED: &str = include_str!("fixtures/arena_started.json");
const FINISHED: &str = include_str!("fixtures/arena_finished.json");
const PRIVATE: &str = include_str!("fixtures/arena_private.json");
const TEAM: &str = include_str!("fixtures/arena_team_battle.json");
const LIST: &str = include_str!("fixtures/arena_list.json");

fn info(json: &str) -> ArenaInfo {
    ArenaInfo::from_json(json.as_bytes()).expect("fixture decodes")
}

#[test]
fn arena_ref_accepts_ids_and_links() {
    let want = ArenaRef::Arena(ArenaId::parse("AbCdEfGh").expect("id"));
    for input in [
        "AbCdEfGh",
        "https://lichess.org/tournament/AbCdEfGh",
        "https://www.lichess.org/tournament/AbCdEfGh?page=2",
        "lichess.org/tournament/AbCdEfGh/team/x",
    ] {
        assert_eq!(parse_arena_ref(input), want, "{input}");
    }
    assert_eq!(
        parse_arena_ref("https://lichess.org/swiss/AbCdEfGh"),
        ArenaRef::Swiss
    );
    assert_eq!(
        parse_arena_ref("https://lichess.org/abcd1234"),
        ArenaRef::Game
    );
}

#[test]
fn arena_ref_refuses_hostile_text() {
    for bad in [
        "",
        "https://evil.example/tournament/AbCdEfGh",
        "abcdefg",
        "abcdefghi",
        "abcdefghijkl",
        "torneiø1",
        "../../etc/pa",
        "https://lichess.org/tournament/../AbCdEfGh",
    ] {
        assert_eq!(parse_arena_ref(bad), ArenaRef::NotARef, "{bad}");
    }
    assert_eq!(parse_arena_ref(&"x".repeat(1 << 20)), ArenaRef::NotARef);
}

#[test]
fn game_ref_still_refuses_the_tournament_route() {
    assert_eq!(
        parse_game_ref("https://lichess.org/tournament/AbCdEfGh"),
        None
    );
}

proptest! {
    #[test]
    fn arena_ref_never_panics_and_only_yields_valid_ids(text in "\\PC{0,200}") {
        if let ArenaRef::Arena(id) = parse_arena_ref(&text) {
            prop_assert_eq!(id.as_str().len(), 8);
            prop_assert!(id.as_str().bytes().all(|b| b.is_ascii_alphanumeric()));
        }
    }

    #[test]
    fn iso_parser_never_panics(text in "\\PC{0,60}") {
        let _ = parse_iso8601_ms(&text);
    }

    #[test]
    fn iso_parser_agrees_with_integer_arithmetic(
        y in 1970_u32..2100, mo in 1_u32..=12, d in 1_u32..=28,
        h in 0_u32..24, mi in 0_u32..60, s in 0_u32..60,
    ) {
        let text = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
        let ms = parse_iso8601_ms(&text).expect("valid instant");
        prop_assert_eq!(ms % 1000, 0);
        let secs = ms / 1000;
        prop_assert_eq!(secs % 60, u64::from(s));
        prop_assert_eq!(secs / 60 % 60, u64::from(mi));
        prop_assert_eq!(secs / 3600 % 24, u64::from(h));
    }
}

#[test]
fn created_tournament_fixture_decodes() {
    let t = info(CREATED);
    assert_eq!(t.id.as_str(), "AbCdEfGh");
    assert_eq!(t.full_name, "Friends Rapid Arena");
    assert_eq!(t.status, ArenaStatus::Created);
    assert_eq!(t.seconds_to_start, Some(272));
    assert_eq!(t.starts_at_ms, Some(1_793_058_320_728));
    assert_eq!(t.clock.label(), "10+0");
    assert!(t.clock.board_compatible());
    assert_eq!(t.variant_key, "standard");
    assert_eq!(t.perf_key.as_deref(), Some("rapid"));
    assert!(t.me.is_none());
    assert!(t.verdicts.accepted);
    assert_eq!(t.standing.players.len(), 1);
    assert_eq!(t.standing.players[0].title.as_deref(), Some("NM"));
    assert_eq!(t.description.as_deref(), Some("Weekly friends cup"));
}

#[test]
fn started_tournament_fixture_decodes_me_standing_duels_and_verdicts() {
    let t = info(STARTED);
    assert_eq!(t.status, ArenaStatus::Started);
    assert_eq!(t.seconds_to_finish, Some(1830));
    assert_eq!(t.variant_key, "chess960");
    assert!(t.rated && t.no_streak && t.berserkable);
    let me = t.me.as_ref().expect("me");
    assert_eq!(me.rank, 3);
    assert_eq!(me.game_id.as_deref(), Some("zzzz9999"));
    assert_eq!(me.pause_delay_secs, Some(10));
    assert_eq!(t.standing.page, 2);
    let [ana, beto] = &t.standing.players[..] else {
        panic!("two rows");
    };
    assert!(ana.fire && !ana.withdraw);
    assert_eq!(ana.scores, "2 2 1 0");
    assert!(beto.withdraw);
    assert_eq!(beto.scores, "2 0");
    assert_eq!(t.duels.len(), 1, "the duel with one player is skipped");
    assert_eq!(t.duels[0].players[0].name, "ana");
    assert_eq!(t.duels[0].players[1].rank, 2);
    let featured = t.featured.as_ref().expect("featured");
    assert_eq!(featured.white.title.as_deref(), Some("GM"));
    assert!(!t.verdicts.accepted);
    assert_eq!(t.verdicts.list.len(), 2);
    assert!(t.verdicts.list[0].is_ok() && !t.verdicts.list[1].is_ok());
}

#[test]
fn finished_tournament_accepts_ms_start_and_variant_object() {
    let t = info(FINISHED);
    assert_eq!(t.status, ArenaStatus::Finished);
    assert_eq!(t.starts_at_ms, Some(1_793_058_320_000));
    assert_eq!(t.variant_key, "standard");
    assert_eq!(t.podium.len(), 2);
    assert_eq!(t.podium[0].performance, Some(2001));
}

#[test]
fn private_and_team_battle_flags() {
    let p = info(PRIVATE);
    assert!(p.private && !p.team_battle);
    assert!(p.clock.board_compatible(), "8+0 is playable");
    let t = info(TEAM);
    assert!(t.team_battle && t.private);
}

#[test]
fn list_fixture_skips_entries_without_a_valid_id() {
    let list = ArenaList::from_json(LIST.as_bytes()).expect("list");
    assert_eq!(list.created.len(), 1);
    assert_eq!(list.created[0].clock.label(), "5+0");
    assert!(!list.created[0].clock.board_compatible());
    assert_eq!(list.started.len(), 1);
    assert_eq!(list.started[0].nb_players, 200);
    assert_eq!(list.finished, vec![]);
    assert!(ArenaList::from_json(b"[1]").is_err());
}

#[test]
fn malformed_pieces_do_not_sink_the_object() {
    let t = info(
        r#"{"id":"AbCdEfGh","minutes":"x","nbPlayers":-5,"clock":[],"verdicts":7,
            "standing":"nope","duels":{"a":1},"podium":3,"me":"x","startsAt":"garbage"}"#,
    );
    assert_eq!((t.minutes, t.nb_players), (0, 0));
    assert_eq!(t.clock, ArenaClock::default());
    assert!(t.standing.players.is_empty() && t.duels.is_empty() && t.podium.is_empty());
    assert!(t.me.is_none());
    assert_eq!(t.starts_at_ms, None);
    assert_eq!(t.status, ArenaStatus::Unknown);
}

#[test]
fn long_texts_are_cut_and_controls_removed() {
    let name = format!("a\\u0007{}", "b".repeat(200));
    let t = info(&format!(
        r#"{{"id":"AbCdEfGh","fullName":"{name}","description":"{}"}}"#,
        "d".repeat(3000)
    ));
    assert_eq!(t.full_name.chars().count(), 64);
    assert!(!t.full_name.contains('\u{7}'));
    assert_eq!(t.description.expect("description").chars().count(), 1000);
}

#[test]
fn join_refusals_cover_the_nine_server_texts() {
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
        assert_eq!(JoinRefusal::from_server_text(text), want, "{text}");
    }
}

#[test]
fn result_line_decodes() {
    let row = ArenaResult::parse_line(
        include_str!("fixtures/arena_results.ndjson")
            .lines()
            .next()
            .expect("line"),
    )
    .expect("row");
    assert_eq!(row.username, "ana");
    assert_eq!(row.performance, Some(2001));
}

#[test]
fn clock_table_equals_time_control_classification() {
    let table = [
        ((180, 0), false),
        ((300, 0), false),
        ((300, 3), false),
        ((420, 0), false),
        ((30, 0), false),
        ((60, 0), false),
        ((480, 0), true),
        ((600, 0), true),
        ((360, 3), true),
        ((300, 5), true),
        ((900, 10), true),
        ((1800, 0), true),
    ];
    for ((limit, inc), ok) in table {
        let clock = ArenaClock {
            limit_secs: limit,
            increment_secs: inc,
        };
        assert_eq!(clock.board_compatible(), ok, "{}", clock.label());
        assert_eq!(
            clock.speed(),
            mychess_online::time_control::classify(limit, inc)
        );
    }
}

#[test]
fn game_start_carries_tournament_source_and_compat() {
    let Event::GameStart(g) = Event::parse_line(&game_start_line("abcd1234", "AbCdEfGh", false))
    else {
        panic!("gameStart");
    };
    assert_eq!(g.id, "abcd1234");
    assert_eq!(g.game_id.as_deref(), Some("abcd1234"));
    assert_eq!(g.tournament_id.as_deref(), Some("AbCdEfGh"));
    assert_eq!(g.source.as_deref(), Some("tournament"));
    assert!(!g.board_compatible());
    let Event::GameStart(g) = Event::parse_line(&game_start_line("abcd1234", "AbCdEfGh", true))
    else {
        panic!("gameStart");
    };
    assert!(g.board_compatible());
}

#[test]
fn missing_or_broken_compat_counts_as_compatible() {
    for line in [
        r#"{"type":"gameStart","game":{"gameId":"abcd1234"}}"#,
        r#"{"type":"gameStart","game":{"gameId":"abcd1234","compat":"x"}}"#,
        r#"{"type":"gameStart","game":{"gameId":"abcd1234","compat":{"bot":true}}}"#,
    ] {
        let Event::GameStart(g) = Event::parse_line(line) else {
            panic!("{line}");
        };
        assert!(g.board_compatible(), "{line}");
        assert_eq!(g.tournament_id, None);
    }
}

#[test]
fn tournament_scope_follows_the_header() {
    let account = Account::default();
    let with = |scopes: Option<&[&str]>| AccountInfo {
        account: account.clone(),
        scopes: scopes.map(|s| s.iter().map(|x| (*x).to_owned()).collect()),
    };
    assert!(with(None).can_tournament(), "unknown counts as present");
    assert!(with(Some(&["board:play", "tournament:write"])).can_tournament());
    assert!(!with(Some(&["board:play"])).can_tournament());
}

#[test]
fn authorize_url_carries_the_four_scopes() {
    assert_eq!(SCOPES_BASE.len(), 3);
    assert_eq!(SCOPES_ARENA[..3], SCOPES_BASE);
    let url = authorize_url_with_scopes(
        "https://lichess.org",
        "http://127.0.0.1:1/cb",
        "c",
        "s",
        &SCOPES_ARENA,
    )
    .expect("url");
    assert!(url.contains("tournament%3Awrite"), "{url}");
    assert!(url.contains("board%3Aplay"));
}

#[test]
fn berserk_is_a_game_action() {
    assert_eq!(GameAction::Berserk, GameAction::Berserk);
}
