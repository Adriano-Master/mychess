//! Arena tournament routes of [`FakeLichess`] (spec m8-13, D3973).
//!
//! Thin scripting helpers over [`FakeLichess::enqueue`] and
//! [`FakeLichess::fallback`], so a test says what the server does in the
//! server's own terms. Paths are the real ones of the Lichess API.

use super::{FakeLichess, Response};

/// The 400 texts of a refused `join` (spec F4), in the order of
/// [`JoinRefusal`](crate::models::JoinRefusal).
pub const JOIN_ERRORS: [&str; 9] = [
    "Wrong entry code",
    "Your pause is not over yet",
    "Tournament restrictions",
    "Missing team",
    "You are not allowed to join arenas",
    "You are not allowed to play in prized tournaments",
    "You are joining too many tournaments",
    "This tournament no longer exists",
    "Couldn't join for some reason?",
];

/// A `gameStart` event line of a tournament game, with the `tournamentId`,
/// `source` and `compat` the server sends (spec 1).
#[must_use]
pub fn game_start_line(game_id: &str, tournament_id: &str, board_compatible: bool) -> String {
    format!(
        concat!(
            r#"{{"type":"gameStart","game":{{"gameId":"{g}","fullId":"{g}wxyz","id":"{g}","#,
            r#""color":"white","fen":"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","#,
            r#""hasMoved":false,"isMyTurn":true,"lastMove":"","opponent":{{"id":"bob","username":"Bob","rating":1500}},"#,
            r#""perf":"rapid","rated":false,"secondsLeft":600,"source":"tournament","speed":"rapid","#,
            r#""status":{{"id":20,"name":"started"}},"tournamentId":"{t}","variant":{{"key":"standard","name":"Standard"}},"#,
            r#""compat":{{"bot":false,"board":{b}}}}}}}"#
        ),
        g = game_id,
        t = tournament_id,
        b = board_compatible
    )
}

fn path(id: &str, suffix: &str) -> String {
    if id.is_empty() {
        "/api/tournament".to_owned()
    } else if suffix.is_empty() {
        format!("/api/tournament/{id}")
    } else {
        format!("/api/tournament/{id}/{suffix}")
    }
}

impl FakeLichess {
    /// Scripts `GET /api/tournament/{id}` (every page) with `json`.
    pub fn script_arena_info(&self, id: &str, json: &str) {
        self.fallback("GET", &path(id, ""), Response::json(200, json));
    }

    /// Queues a `GET /api/tournament/{id}` answer (one per request).
    pub fn enqueue_arena_info(&self, id: &str, response: Response) {
        self.enqueue("GET", &path(id, ""), response);
    }

    /// Scripts `GET /api/tournament` with `json`.
    pub fn script_arena_list(&self, json: &str) {
        self.fallback("GET", "/api/tournament", Response::json(200, json));
    }

    /// Queues a 400 refusal of `join` with the server's text.
    pub fn enqueue_arena_join_error(&self, id: &str, text: &str) {
        let body = serde_json::json!({ "error": text }).to_string();
        self.enqueue("POST", &path(id, "join"), Response::json(400, &body));
    }

    /// Scripts `join` and `withdraw` as `{"ok":true}`.
    pub fn script_arena_join_ok(&self, id: &str) {
        self.fallback("POST", &path(id, "join"), Response::ok());
        self.fallback("POST", &path(id, "withdraw"), Response::ok());
    }

    /// Scripts `GET .../results` with these NDJSON lines; `terminated`
    /// controls the final newline (a cut answer has none).
    pub fn script_arena_results(&self, id: &str, lines: &[&str], terminated: bool) {
        let mut body = lines.join("\n");
        if terminated {
            body.push('\n');
        }
        self.fallback(
            "GET",
            &path(id, "results"),
            Response::body(200, "application/x-ndjson", body.as_bytes()),
        );
    }

    /// Queues the 400 of a refused creation (`id` empty) or edit:
    /// `{"error":{"field":["message"]}}` (spec F10).
    pub fn enqueue_arena_form_error(&self, id: &str, field: &str, message: &str) {
        let body = serde_json::json!({ "error": { field: [message] } }).to_string();
        self.enqueue("POST", &path(id, ""), Response::json(400, &body));
    }

    /// Scripts `POST .../terminate` and `POST /api/tournament/{id}` (edit) as
    /// the 303 the server sends to someone who is not the creator.
    pub fn script_arena_not_creator(&self, id: &str) {
        let back = format!("/tournament/{id}");
        self.fallback("POST", &path(id, ""), Response::redirect(303, &back));
        self.fallback(
            "POST",
            &path(id, "terminate"),
            Response::redirect(303, &back),
        );
    }
}
