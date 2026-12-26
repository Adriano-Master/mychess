//! Models of the Lichess Arena tournament API (spec m8-13, D3905-D3907).
//!
//! The decoders read a [`serde_json::Value`] field by field instead of
//! deriving `Deserialize`: the `OpenAPI` schema and the server disagree (spec
//! F9: `startsAt` is ISO-8601 text in one answer and milliseconds in another,
//! `variant` is a key or an object), so every field is optional, numbers out
//! of range become 0 or `None`, texts are stripped of control characters and
//! cut, and lists are bounded. A malformed field never fails the whole
//! object; only a missing or invalid tournament id does.

use serde_json::Value;

use crate::{
    client::parse_game_ref,
    error::{Error, Result},
    time_control::{Speed, classify},
};

/// Longest tournament or user name kept from the server.
const MAX_NAME: usize = 64;
/// Longest description kept from the server.
const MAX_DESCRIPTION: usize = 1000;
/// Longest condition or verdict text kept from the server.
const MAX_VERDICT: usize = 120;
/// Most standing rows kept from one page.
const MAX_PLAYERS: usize = 100;
/// Most running duels kept.
const MAX_DUELS: usize = 50;
/// Most verdicts kept.
const MAX_VERDICTS: usize = 20;
/// Most podium entries kept.
const MAX_PODIUM: usize = 10;
/// Most tournaments kept per list.
const MAX_LIST: usize = 100;
/// Longest text taken as a link or an id (anything longer is not one).
const MAX_REF_LEN: usize = 2048;

/// Drops control characters (and bidirectional overrides) and keeps at most
/// `max` characters (D3934).
fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !matches!(c, '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A non-null member of an object.
fn member<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key).filter(|v| !v.is_null())
}

/// A number as `u64`: integers and integral non-negative floats; anything
/// else is `None`.
fn as_u64(value: &Value) -> Option<u64> {
    if let Some(n) = value.as_u64() {
        return Some(n);
    }
    let f = value.as_f64()?;
    if f.is_finite() && f >= 0.0 && f.fract() == 0.0 && f < 1.0e15 {
        // Non-negative, integral and below 1e15: exactly representable.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        return Some(f as u64);
    }
    None
}

fn u32_of(value: &Value, key: &str) -> Option<u32> {
    member(value, key)
        .and_then(as_u64)
        .and_then(|n| u32::try_from(n).ok())
}

fn num32(value: &Value, key: &str) -> u32 {
    u32_of(value, key).unwrap_or(0)
}

fn bool_of(value: &Value, key: &str) -> bool {
    member(value, key).and_then(Value::as_bool).unwrap_or(false)
}

fn text_of(value: &Value, key: &str, max: usize) -> Option<String> {
    member(value, key)
        .and_then(Value::as_str)
        .map(|s| clean(s, max))
        .filter(|s| !s.is_empty())
}

/// `true` when the key exists and is not `null`.
fn present(value: &Value, key: &str) -> bool {
    member(value, key).is_some()
}

/// The key of a variant given as text or as `{key, name, short}`.
fn variant_key(value: &Value) -> String {
    match member(value, "variant") {
        Some(Value::String(s)) => clean(s, 32),
        Some(obj @ Value::Object(_)) => text_of(obj, "key", 32).unwrap_or_default(),
        _ => String::new(),
    }
}

/// An instant in milliseconds, given as an integer or as ISO-8601 text.
fn instant_ms(value: &Value, key: &str) -> Option<u64> {
    match member(value, key)? {
        Value::String(s) => parse_iso8601_ms(s).or_else(|| s.trim().parse().ok()),
        other => as_u64(other),
    }
}

/// Milliseconds since the Unix epoch of an ISO-8601 UTC instant such as
/// `2026-10-26T23:45:20.728078Z` (fraction optional, `Z` required; D3906).
/// Anything else, including years outside 1970-9999, is `None`; never panics.
#[must_use]
pub fn parse_iso8601_ms(text: &str) -> Option<u64> {
    fn digits(b: &[u8]) -> Option<i64> {
        if b.is_empty() || !b.iter().all(u8::is_ascii_digit) {
            return None;
        }
        b.iter().try_fold(0_i64, |acc, d| {
            acc.checked_mul(10)?.checked_add(i64::from(d - b'0'))
        })
    }
    let b = text.trim().as_bytes();
    if !(20..=40).contains(&b.len()) || b.last() != Some(&b'Z') {
        return None;
    }
    if b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let year = digits(&b[0..4])?;
    let month = digits(&b[5..7])?;
    let day = digits(&b[8..10])?;
    let hour = digits(&b[11..13])?;
    let minute = digits(&b[14..16])?;
    let second = digits(&b[17..19])?;
    let tail = &b[19..b.len() - 1];
    let millis = if tail.is_empty() {
        0
    } else {
        let frac = tail.strip_prefix(b".")?;
        if frac.is_empty() || frac.len() > 9 {
            return None;
        }
        let mut three = [b'0'; 3];
        for (slot, d) in three.iter_mut().zip(frac) {
            *slot = *d;
        }
        if !frac.iter().all(u8::is_ascii_digit) {
            return None;
        }
        digits(&three)?
    };
    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=days_in_month).contains(&day) {
        return None;
    }
    // Howard Hinnant's days-from-civil.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = ((days * 24 + hour) * 60 + minute) * 60 + second;
    u64::try_from(secs * 1000 + millis).ok()
}

// ---------------------------------------------------------------------------
// Ids and references
// ---------------------------------------------------------------------------

/// A tournament id: 8 ASCII alphanumerics. The only way to build one is
/// [`ArenaId::parse`], so a hostile id never reaches a URL.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArenaId(String);

impl ArenaId {
    /// Validates `text` (exactly 8 ASCII letters or digits, no trimming).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (text.len() == 8 && text.bytes().all(|b| b.is_ascii_alphanumeric()))
            .then(|| Self(text.to_owned()))
    }

    /// The id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ArenaId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a text typed or pasted by the user refers to.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaRef {
    /// An Arena tournament.
    Arena(ArenaId),
    /// A Swiss tournament (not supported yet, D3900).
    Swiss,
    /// A game link (use "watch a game" instead).
    Game,
    /// Anything else.
    NotARef,
}

/// Classifies `input`: a bare 8-character id is an Arena; links are
/// `lichess.org/tournament/<id>[/...][?...]` (also `www.` and other
/// `*.lichess.org` hosts, with or without scheme), `lichess.org/swiss/<id>`
/// and game links. [`parse_game_ref`] is **not** changed (D3016): it keeps
/// refusing the `tournament` route. Never panics.
#[must_use]
pub fn parse_arena_ref(input: &str) -> ArenaRef {
    let text = input.trim();
    if text.is_empty() || text.len() > MAX_REF_LEN {
        return ArenaRef::NotARef;
    }
    if !text.contains('/') && !text.contains('.') {
        return ArenaId::parse(text).map_or(ArenaRef::NotARef, ArenaRef::Arena);
    }
    let no_scheme = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .unwrap_or(text);
    let Some((host, rest)) = no_scheme.split_once('/') else {
        return ArenaRef::NotARef;
    };
    let host = host.to_ascii_lowercase();
    if host != "lichess.org" && !host.ends_with(".lichess.org") {
        return ArenaRef::NotARef;
    }
    let path = rest.split(['?', '#']).next().unwrap_or_default();
    let mut segments = path.split('/').filter(|s| !s.is_empty());
    match (segments.next(), segments.next()) {
        (Some("tournament"), Some(id)) => {
            ArenaId::parse(id).map_or(ArenaRef::NotARef, ArenaRef::Arena)
        }
        (Some("swiss"), Some(id)) if ArenaId::parse(id).is_some() => ArenaRef::Swiss,
        _ if parse_game_ref(text).is_some() => ArenaRef::Game,
        _ => ArenaRef::NotARef,
    }
}

// ---------------------------------------------------------------------------
// Clock and status
// ---------------------------------------------------------------------------

/// The clock of a tournament game, in seconds (the server's unit).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArenaClock {
    /// Initial time.
    pub limit_secs: u32,
    /// Increment per move.
    pub increment_secs: u32,
}

impl ArenaClock {
    /// Lichess' estimated duration, `limit + 40 * increment`.
    #[must_use]
    pub fn estimated_secs(self) -> u32 {
        self.limit_secs
            .saturating_add(self.increment_secs.saturating_mul(40))
    }

    /// The speed class (same thresholds as [`classify`]).
    #[must_use]
    pub fn speed(self) -> Speed {
        classify(self.limit_secs, self.increment_secs)
    }

    /// Whether the Board API can play an Arena with this clock: rapid or
    /// slower (`estimated >= 480 s`, spec F1). Unlike a direct challenge,
    /// blitz does **not** pass.
    #[must_use]
    pub fn board_compatible(self) -> bool {
        self.estimated_secs() >= 480
    }

    /// `10+0`; clocks that are not a whole number of minutes show seconds
    /// (`30s+0`, `90s+0`).
    #[must_use]
    pub fn label(self) -> String {
        if self.limit_secs.is_multiple_of(60) {
            format!("{}+{}", self.limit_secs / 60, self.increment_secs)
        } else {
            format!("{}s+{}", self.limit_secs, self.increment_secs)
        }
    }

    fn from_value(value: &Value) -> Self {
        member(value, "clock").map_or_else(Self::default, |c| Self {
            limit_secs: num32(c, "limit"),
            increment_secs: num32(c, "increment"),
        })
    }
}

/// Where a tournament is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaStatus {
    /// Created, not started (status 10).
    Created,
    /// Running (20).
    Started,
    /// Finished (30).
    Finished,
    /// Not told or not understood.
    Unknown,
}

impl ArenaStatus {
    fn from_value(value: &Value) -> Self {
        match member(value, "status").and_then(as_u64) {
            Some(10) => return Self::Created,
            Some(20) => return Self::Started,
            Some(30) => return Self::Finished,
            _ => {}
        }
        if bool_of(value, "isFinished") {
            Self::Finished
        } else if present(value, "secondsToFinish") {
            Self::Started
        } else if present(value, "secondsToStart") {
            Self::Created
        } else {
            Self::Unknown
        }
    }
}

// ---------------------------------------------------------------------------
// GET /api/tournament/{id}
// ---------------------------------------------------------------------------

/// One entry condition and the server's verdict for the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Condition text (server data, in English).
    pub condition: String,
    /// `ok` or the reason the user fails it.
    pub verdict: String,
}

impl Verdict {
    /// Whether the user passes this condition.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.verdict.eq_ignore_ascii_case("ok")
    }
}

/// The entry conditions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdicts {
    /// Whether the user may join. Absent information counts as accepted: the
    /// server has the last word.
    pub accepted: bool,
    /// One entry per condition.
    pub list: Vec<Verdict>,
}

impl Default for Verdicts {
    fn default() -> Self {
        Self {
            accepted: true,
            list: Vec::new(),
        }
    }
}

impl Verdicts {
    fn from_value(value: &Value) -> Self {
        let Some(v) = member(value, "verdicts").filter(|v| v.is_object()) else {
            return Self::default();
        };
        let list: Vec<Verdict> = member(v, "list")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .take(MAX_VERDICTS)
                    .filter_map(|item| {
                        Some(Verdict {
                            condition: text_of(item, "condition", MAX_VERDICT)?,
                            verdict: text_of(item, "verdict", MAX_VERDICT).unwrap_or_default(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let accepted = member(v, "accepted")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| list.iter().all(Verdict::is_ok));
        Self { accepted, list }
    }
}

/// The caller's own situation (`me`, only with a token; code-only field).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MyArena {
    /// Current rank (0 when unknown).
    pub rank: u32,
    /// Paused or withdrawn.
    pub withdraw: bool,
    /// The game being played right now, if any.
    pub game_id: Option<String>,
    /// Seconds before the user may resume after a pause.
    pub pause_delay_secs: Option<u32>,
}

/// One row of the standings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingPlayer {
    /// User name.
    pub name: String,
    /// Title (`GM`, `BOT`...).
    pub title: Option<String>,
    /// Rank.
    pub rank: u32,
    /// Rating.
    pub rating: u32,
    /// Points.
    pub score: u32,
    /// On a winning streak.
    pub fire: bool,
    /// Paused or withdrawn.
    pub withdraw: bool,
    /// Points of each game, space separated.
    pub scores: String,
}

/// A page of the standings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    /// Page number (1 based).
    pub page: u32,
    /// Rows of the page.
    pub players: Vec<StandingPlayer>,
}

/// A player of a running or featured game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuelPlayer {
    /// User name.
    pub name: String,
    /// Title.
    pub title: Option<String>,
    /// Rating.
    pub rating: u32,
    /// Rank in the tournament.
    pub rank: u32,
}

impl DuelPlayer {
    fn short(value: &Value) -> Option<Self> {
        Some(Self {
            name: text_of(value, "n", MAX_NAME)?,
            title: text_of(value, "t", 16),
            rating: num32(value, "r"),
            rank: num32(value, "k"),
        })
    }

    fn long(value: &Value) -> Option<Self> {
        Some(Self {
            name: text_of(value, "name", MAX_NAME)?,
            title: text_of(value, "title", 16),
            rating: num32(value, "rating"),
            rank: num32(value, "rank"),
        })
    }
}

/// A game being played by top players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Duel {
    /// Game id.
    pub game_id: String,
    /// The two players.
    pub players: [DuelPlayer; 2],
}

/// The featured game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeaturedGame {
    /// Game id.
    pub game_id: String,
    /// White.
    pub white: DuelPlayer,
    /// Black.
    pub black: DuelPlayer,
}

/// A podium place of a finished tournament.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodiumEntry {
    /// User name.
    pub name: String,
    /// Rank.
    pub rank: u32,
    /// Rating.
    pub rating: u32,
    /// Points.
    pub score: u32,
    /// Performance rating.
    pub performance: Option<u32>,
}

/// `GET /api/tournament/{id}`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArenaInfo {
    /// Tournament id.
    pub id: ArenaId,
    /// Full name (`Daily Rapid Arena`).
    pub full_name: String,
    /// Creator's user name.
    pub created_by: Option<String>,
    /// Start instant in ms since the epoch (ISO text or integer in the JSON).
    pub starts_at_ms: Option<u64>,
    /// Duration in minutes.
    pub minutes: u32,
    /// Game clock.
    pub clock: ArenaClock,
    /// Variant key (`standard`, `chess960`...); empty when unknown.
    pub variant_key: String,
    /// Rating category key.
    pub perf_key: Option<String>,
    /// Rated.
    pub rated: bool,
    /// Berserk allowed.
    pub berserkable: bool,
    /// Streaks disabled.
    pub no_streak: bool,
    /// Private (password, or team battle).
    pub private: bool,
    /// A team battle (not supported, D3900).
    pub team_battle: bool,
    /// Bots may join.
    pub bots_allowed: bool,
    /// Life cycle state.
    pub status: ArenaStatus,
    /// Seconds to the start (only while created).
    pub seconds_to_start: Option<u32>,
    /// Seconds to the end (only while running).
    pub seconds_to_finish: Option<u32>,
    /// No new pairings are made.
    pub pairings_closed: bool,
    /// Number of players.
    pub nb_players: u32,
    /// Description (cleaned, at most 1000 characters).
    pub description: Option<String>,
    /// Entry conditions.
    pub verdicts: Verdicts,
    /// The caller's situation.
    pub me: Option<MyArena>,
    /// The caller's user name, when the answer says it.
    pub my_username: Option<String>,
    /// A page of the standings.
    pub standing: Standing,
    /// Games of the top players.
    pub duels: Vec<Duel>,
    /// The featured game.
    pub featured: Option<FeaturedGame>,
    /// Podium (finished tournaments).
    pub podium: Vec<PodiumEntry>,
}

fn scores_text(value: &Value) -> String {
    fn flatten(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Number(n) => out.push(n.to_string()),
            Value::Array(items) => {
                if let Some(first) = items.first() {
                    flatten(first, out);
                }
            }
            _ => {}
        }
    }
    match member(value, "scores") {
        Some(Value::String(s)) => clean(s, 200),
        Some(Value::Array(items)) => {
            let mut parts = Vec::new();
            for item in items.iter().take(100) {
                flatten(item, &mut parts);
            }
            clean(&parts.join(" "), 200)
        }
        _ => String::new(),
    }
}

impl StandingPlayer {
    fn from_value(value: &Value) -> Option<Self> {
        let sheet = member(value, "sheet");
        Some(Self {
            name: text_of(value, "name", MAX_NAME)?,
            title: text_of(value, "title", 16),
            rank: num32(value, "rank"),
            rating: num32(value, "rating"),
            score: num32(value, "score"),
            fire: sheet.is_some_and(|s| bool_of(s, "fire")),
            withdraw: bool_of(value, "withdraw"),
            scores: sheet.map(scores_text).unwrap_or_default(),
        })
    }
}

impl ArenaInfo {
    /// Decodes the body of `GET /api/tournament/{id}` (also the answers of
    /// create and update).
    ///
    /// # Errors
    /// [`Error::Protocol`] when the body is not a JSON object or has no valid
    /// tournament id.
    pub fn from_json(body: &[u8]) -> Result<Self> {
        let value: Value = serde_json::from_slice(body)
            .map_err(|_| Error::Protocol("tournament is not valid JSON".to_owned()))?;
        Self::from_value(&value)
    }

    #[allow(clippy::too_many_lines)]
    fn from_value(v: &Value) -> Result<Self> {
        let id = member(v, "id")
            .and_then(Value::as_str)
            .and_then(ArenaId::parse)
            .ok_or_else(|| Error::Protocol("tournament has no valid id".to_owned()))?;
        let standing = member(v, "standing").map_or_else(Standing::default, |s| Standing {
            page: num32(s, "page"),
            players: member(s, "players")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .take(MAX_PLAYERS)
                        .filter_map(StandingPlayer::from_value)
                        .collect()
                })
                .unwrap_or_default(),
        });
        let duels = member(v, "duels")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .take(MAX_DUELS)
                    .filter_map(|d| {
                        let game_id = text_of(d, "id", 12)?;
                        let p = member(d, "p")?.as_array()?;
                        Some(Duel {
                            game_id,
                            players: [
                                DuelPlayer::short(p.first()?)?,
                                DuelPlayer::short(p.get(1)?)?,
                            ],
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let featured = member(v, "featured").and_then(|f| {
            Some(FeaturedGame {
                game_id: text_of(f, "id", 12)?,
                white: DuelPlayer::long(member(f, "white")?)?,
                black: DuelPlayer::long(member(f, "black")?)?,
            })
        });
        let podium = member(v, "podium")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .take(MAX_PODIUM)
                    .filter_map(|p| {
                        Some(PodiumEntry {
                            name: text_of(p, "name", MAX_NAME)?,
                            rank: num32(p, "rank"),
                            rating: num32(p, "rating"),
                            score: num32(p, "score"),
                            performance: u32_of(p, "performance"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let me = member(v, "me").filter(|m| m.is_object()).map(|m| MyArena {
            rank: num32(m, "rank"),
            withdraw: bool_of(m, "withdraw"),
            game_id: text_of(m, "gameId", 12),
            pause_delay_secs: u32_of(m, "pauseDelay"),
        });
        let my_username = text_of(v, "myUsername", MAX_NAME).or_else(|| {
            member(v, "me").and_then(|m| {
                text_of(m, "username", MAX_NAME).or_else(|| text_of(m, "name", MAX_NAME))
            })
        });
        Ok(Self {
            id,
            full_name: text_of(v, "fullName", MAX_NAME)
                .or_else(|| text_of(v, "name", MAX_NAME))
                .unwrap_or_default(),
            created_by: text_of(v, "createdBy", MAX_NAME),
            starts_at_ms: instant_ms(v, "startsAt"),
            minutes: num32(v, "minutes"),
            clock: ArenaClock::from_value(v),
            variant_key: variant_key(v),
            perf_key: match member(v, "perf") {
                Some(Value::String(s)) => Some(clean(s, 32)),
                Some(p) => text_of(p, "key", 32),
                None => None,
            },
            rated: bool_of(v, "rated"),
            berserkable: bool_of(v, "berserkable"),
            no_streak: bool_of(v, "noStreak"),
            private: bool_of(v, "private"),
            team_battle: present(v, "teamBattle"),
            bots_allowed: bool_of(v, "botsAllowed"),
            status: ArenaStatus::from_value(v),
            seconds_to_start: u32_of(v, "secondsToStart"),
            seconds_to_finish: u32_of(v, "secondsToFinish"),
            pairings_closed: bool_of(v, "pairingsClosed"),
            nb_players: num32(v, "nbPlayers"),
            description: text_of(v, "description", MAX_DESCRIPTION),
            verdicts: Verdicts::from_value(v),
            me,
            my_username,
            standing,
            duels,
            featured,
            podium,
        })
    }
}

// ---------------------------------------------------------------------------
// GET /api/tournament (list) and /results (NDJSON)
// ---------------------------------------------------------------------------

/// One tournament of the public list.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArenaListItem {
    /// Tournament id.
    pub id: ArenaId,
    /// Full name.
    pub full_name: String,
    /// Game clock.
    pub clock: ArenaClock,
    /// Duration in minutes.
    pub minutes: u32,
    /// Start (ms since the epoch).
    pub starts_at_ms: Option<u64>,
    /// End (ms since the epoch).
    pub finishes_at_ms: Option<u64>,
    /// Number of players.
    pub nb_players: u32,
    /// Rated.
    pub rated: bool,
    /// Variant key.
    pub variant_key: String,
    /// Life cycle state.
    pub status: ArenaStatus,
    /// Private.
    pub private: bool,
}

impl ArenaListItem {
    fn from_value(v: &Value) -> Option<Self> {
        Some(Self {
            id: member(v, "id")?.as_str().and_then(ArenaId::parse)?,
            full_name: text_of(v, "fullName", MAX_NAME).unwrap_or_default(),
            clock: ArenaClock::from_value(v),
            minutes: num32(v, "minutes"),
            starts_at_ms: instant_ms(v, "startsAt"),
            finishes_at_ms: instant_ms(v, "finishesAt"),
            nb_players: num32(v, "nbPlayers"),
            rated: bool_of(v, "rated"),
            variant_key: variant_key(v),
            status: ArenaStatus::from_value(v),
            private: bool_of(v, "private"),
        })
    }
}

/// `GET /api/tournament`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArenaList {
    /// Not started.
    pub created: Vec<ArenaListItem>,
    /// Running.
    pub started: Vec<ArenaListItem>,
    /// Finished recently.
    pub finished: Vec<ArenaListItem>,
}

impl ArenaList {
    /// Decodes the body of `GET /api/tournament`; entries without a valid id
    /// are skipped.
    ///
    /// # Errors
    /// [`Error::Protocol`] when the body is not a JSON object.
    pub fn from_json(body: &[u8]) -> Result<Self> {
        let value: Value = serde_json::from_slice(body)
            .map_err(|_| Error::Protocol("tournament list is not valid JSON".to_owned()))?;
        if !value.is_object() {
            return Err(Error::Protocol(
                "tournament list is not an object".to_owned(),
            ));
        }
        let items = |key: &str| -> Vec<ArenaListItem> {
            member(&value, key)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .take(MAX_LIST)
                        .filter_map(ArenaListItem::from_value)
                        .collect()
                })
                .unwrap_or_default()
        };
        Ok(Self {
            created: items("created"),
            started: items("started"),
            finished: items("finished"),
        })
    }
}

/// One line of `GET /api/tournament/{id}/results`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArenaResult {
    /// Final rank.
    pub rank: u32,
    /// Points.
    pub score: u32,
    /// Rating.
    pub rating: u32,
    /// User name.
    pub username: String,
    /// Title.
    pub title: Option<String>,
    /// Performance rating.
    pub performance: Option<u32>,
}

impl ArenaResult {
    /// Decodes one NDJSON line; `None` when it is not a result object.
    #[must_use]
    pub fn parse_line(line: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(line).ok()?;
        Some(Self {
            rank: num32(&v, "rank"),
            score: num32(&v, "score"),
            rating: num32(&v, "rating"),
            username: text_of(&v, "username", MAX_NAME)?,
            title: text_of(&v, "title", 16),
            performance: u32_of(&v, "performance"),
        })
    }
}

/// The decoded `/results` stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ArenaResults {
    /// The rows that decoded, in server order (at most 500).
    pub rows: Vec<ArenaResult>,
    /// Lines that were not a result (complete lines with bad JSON).
    pub skipped: u32,
    /// The last line had no newline and did not decode: the answer was cut.
    pub incomplete: bool,
}

// ---------------------------------------------------------------------------
// Join refusals
// ---------------------------------------------------------------------------

/// Why the server refused a `join` (400 with `{"error": text}`, spec F4),
/// recognised by the exact text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum JoinRefusal {
    /// `Wrong entry code`.
    WrongEntryCode,
    /// `Your pause is not over yet`.
    PauseNotOver,
    /// `Tournament restrictions`.
    Restrictions,
    /// `Missing team` (team battle).
    MissingTeam,
    /// `You are not allowed to join arenas`.
    ArenaBanned,
    /// `You are not allowed to play in prized tournaments`.
    PrizeBanned,
    /// `You are joining too many tournaments`.
    TooManyJoins,
    /// `This tournament no longer exists`.
    NotFound,
    /// Any other text (including `Couldn't join for some reason?`).
    Other,
}

impl JoinRefusal {
    /// Maps the server's text; case and surrounding blanks do not matter.
    #[must_use]
    pub fn from_server_text(text: &str) -> Self {
        let t = text.trim().to_ascii_lowercase();
        match t.as_str() {
            "wrong entry code" => Self::WrongEntryCode,
            "your pause is not over yet" => Self::PauseNotOver,
            "tournament restrictions" => Self::Restrictions,
            "missing team" => Self::MissingTeam,
            "you are not allowed to join arenas" => Self::ArenaBanned,
            "you are not allowed to play in prized tournaments" => Self::PrizeBanned,
            "you are joining too many tournaments" => Self::TooManyJoins,
            "this tournament no longer exists" => Self::NotFound,
            _ => Self::Other,
        }
    }

    /// The refusal behind an [`Error`] returned by `Client::arena_join`;
    /// `None` when the error is not a 400 refusal.
    #[must_use]
    pub fn from_error(error: &Error) -> Option<Self> {
        match error {
            Error::Rejected {
                status: 400,
                reason,
            } => Some(Self::from_server_text(reason)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> ArenaId {
        ArenaId::parse(text).expect("valid id")
    }

    #[test]
    fn arena_refs() {
        let arena = ArenaRef::Arena(id("AbCdEfGh"));
        for input in [
            "AbCdEfGh",
            "  AbCdEfGh\n",
            "https://lichess.org/tournament/AbCdEfGh",
            "http://www.lichess.org/tournament/AbCdEfGh?page=2",
            "lichess.org/tournament/AbCdEfGh/team/x",
            "https://lichess.org/tournament/AbCdEfGh#x",
        ] {
            assert_eq!(parse_arena_ref(input), arena, "{input}");
        }
        assert_eq!(
            parse_arena_ref("https://lichess.org/swiss/AbCdEfGh"),
            ArenaRef::Swiss
        );
        assert_eq!(
            parse_arena_ref("https://lichess.org/abcd1234"),
            ArenaRef::Game
        );
        for bad in [
            "",
            "https://evil.example/tournament/AbCdEfGh",
            "https://notlichess.org/tournament/AbCdEfGh",
            "abcdefg",
            "abcdefghi",
            "abcdefghijkl",
            "ábcdefgh",
            "../AbCdEfGh",
            "https://lichess.org/tournament/../AbCdEfGh",
            "https://lichess.org/tournament/",
            "https://lichess.org/tournament/AbCdEfG",
            "https://lichess.org/tournament/AbCdEfGhi",
            "https://lichess.org/tournament/%2e%2e%2e%2e%2e%2e%2e%2e",
        ] {
            assert_eq!(parse_arena_ref(bad), ArenaRef::NotARef, "{bad}");
        }
        assert_eq!(parse_arena_ref(&"a".repeat(1 << 20)), ArenaRef::NotARef);
    }

    #[test]
    fn game_ref_still_refuses_tournament_links() {
        assert_eq!(
            parse_game_ref("https://lichess.org/tournament/AbCdEfGh"),
            None
        );
    }

    #[test]
    fn clock_rules_match_the_time_control_table() {
        let c = |l, i| ArenaClock {
            limit_secs: l,
            increment_secs: i,
        };
        for (clock, ok) in [
            (c(180, 0), false),
            (c(300, 0), false),
            (c(300, 3), false),
            (c(420, 0), false),
            (c(30, 0), false),
            (c(60, 0), false),
            (c(480, 0), true),
            (c(600, 0), true),
            (c(360, 3), true),
            (c(300, 5), true),
            (c(900, 10), true),
            (c(1800, 0), true),
        ] {
            assert_eq!(clock.board_compatible(), ok, "{}", clock.label());
            assert_eq!(
                clock.board_compatible(),
                matches!(clock.speed(), Speed::Rapid | Speed::Classical)
            );
        }
        assert_eq!(c(600, 0).label(), "10+0");
        assert_eq!(c(30, 0).label(), "30s+0");
        assert_eq!(c(u32::MAX, u32::MAX).estimated_secs(), u32::MAX);
    }

    #[test]
    fn iso_8601_instants() {
        assert_eq!(parse_iso8601_ms("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_iso8601_ms("2026-10-26T23:45:20.728078Z"),
            Some(1_793_058_320_728)
        );
        assert_eq!(
            parse_iso8601_ms("2024-02-29T00:00:00.5Z"),
            Some(1_709_164_800_500)
        );
        for bad in [
            "",
            "2026-10-26T23:45:20",
            "2026-10-26 23:45:20Z",
            "2026-13-26T23:45:20Z",
            "2025-02-29T00:00:00Z",
            "1969-12-31T23:59:59Z",
            "2026-10-26T24:00:00Z",
            "2026-10-26T23:45:20.Z",
            "2026-10-26T23:45:20+01:00",
            "2026-10-26T23:45:2xZ",
        ] {
            assert_eq!(parse_iso8601_ms(bad), None, "{bad}");
        }
    }

    #[test]
    fn decodes_a_hostile_object_without_failing() {
        let body = br#"{"id":"AbCdEfGh","fullName":"Fri\u0007day","startsAt":"2026-10-26T23:45:20Z",
            "minutes":-4,"clock":{"limit":"x","increment":3.5},"variant":{"key":"chess960"},
            "nbPlayers":1e30,"verdicts":{"list":"nope"},"standing":{"players":[{"name":"a"},{"rank":2}]},
            "duels":[{"id":"abcd1234","p":[{"n":"a"}]}],"unknown":{"x":1},"teamBattle":{"x":1}}"#;
        let info = ArenaInfo::from_json(body).expect("decodes");
        assert_eq!(info.full_name, "Friday");
        assert_eq!(info.minutes, 0);
        assert_eq!(info.clock, ArenaClock::default());
        assert_eq!(info.variant_key, "chess960");
        assert_eq!(info.nb_players, 0);
        assert!(info.team_battle);
        assert!(info.verdicts.accepted && info.verdicts.list.is_empty());
        assert_eq!(info.standing.players.len(), 1);
        assert_eq!(info.duels, vec![]);
        assert_eq!(info.starts_at_ms, Some(1_793_058_320_000));
        assert!(ArenaInfo::from_json(b"[]").is_err());
        assert!(ArenaInfo::from_json(br#"{"id":"../../x"}"#).is_err());
        assert!(ArenaInfo::from_json(b"").is_err());
    }

    #[test]
    fn join_refusal_texts() {
        for (text, want) in [
            ("Wrong entry code", JoinRefusal::WrongEntryCode),
            ("your pause is not over yet", JoinRefusal::PauseNotOver),
            ("Tournament restrictions", JoinRefusal::Restrictions),
            ("Missing team", JoinRefusal::MissingTeam),
            (
                "You are not allowed to join arenas",
                JoinRefusal::ArenaBanned,
            ),
            (
                "You are not allowed to play in prized tournaments",
                JoinRefusal::PrizeBanned,
            ),
            (
                " You are joining too many tournaments ",
                JoinRefusal::TooManyJoins,
            ),
            ("This tournament no longer exists", JoinRefusal::NotFound),
            ("Couldn't join for some reason?", JoinRefusal::Other),
            ("", JoinRefusal::Other),
        ] {
            assert_eq!(JoinRefusal::from_server_text(text), want, "{text}");
        }
    }

    #[test]
    fn result_lines() {
        let row = ArenaResult::parse_line(
            r#"{"rank":1,"score":30,"rating":1800,"username":"ana","performance":2000,"title":"NM"}"#,
        )
        .expect("row");
        assert_eq!((row.rank, row.score, row.performance), (1, 30, Some(2000)));
        assert_eq!(ArenaResult::parse_line("{\"rank\":1"), None);
        assert_eq!(ArenaResult::parse_line("[]"), None);
    }
}
