//! Helpers of the `m8_13_*` contract tests, phase b (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`): a rig that has joined the
//! tournament and a `gameFull` that carries the `tournamentId`.
#![allow(
    dead_code,
    unused_imports,
    unreachable_pub,
    clippy::unwrap_used,
    clippy::expect_used
)]

use std::time::Instant;

use crate::m8_3_common::*;
use mychess_app::online::{ArenaMessage, OnlinePhase, PlayingState};

/// Scopes of a token that may join tournaments.
pub const WITH_SCOPE: &str = "board:play, challenge:write, tournament:write";

/// A rig with the user connected, following the tournament and joined.
pub async fn joined(games: usize, info: &str) -> Rig {
    let mut rig = Rig::build(Opts {
        games,
        scopes: WITH_SCOPE,
        ..Opts::default()
    })
    .await;
    rig.connect().await;
    rig.arena_routes(info);
    rig.arena_open().await;
    rig.arena(ArenaMessage::Join {
        code: None,
        at: Instant::now(),
    })
    .await;
    assert!(rig.state.arena().phase.is_active(), "the user joined");
    rig
}

/// A `gameFull` line of a game of the tournament `ARENA`.
pub fn tournament_full(opts: &Full, state_line: &str) -> String {
    tournament_full_of(ARENA, opts, state_line)
}

pub fn tournament_full_of(tournament: &str, opts: &Full, state_line: &str) -> String {
    full(opts, state_line).replacen(
        r#""type":"gameFull","#,
        &format!(r#""type":"gameFull","tournamentId":"{tournament}","#),
        1,
    )
}

pub fn is_live(state: &mychess_app::AppState) -> bool {
    state.online.phase == OnlinePhase::Playing(PlayingState::Live)
}

pub fn is_finished(state: &mychess_app::AppState) -> bool {
    state.online.phase == OnlinePhase::Playing(PlayingState::Finished)
}

/// `gameStart` of a tournament game, then the `gameFull` with `state_line`.
pub async fn game_on(rig: &mut Rig, opts: &Full, state_line: &str) {
    rig.arena_game_start(true);
    rig.until("game started", is_live).await;
    assert!(
        rig.fake
            .wait_requests("GET", &format!("/api/board/game/stream/{ID}"), 1)
            .await
    );
    rig.games[0].line(&tournament_full(opts, state_line));
    rig.until("game described", |s| s.online.game.is_some())
        .await;
}
