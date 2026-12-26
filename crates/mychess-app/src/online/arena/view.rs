//! What the panel shows, derived from the description of the server (spec
//! m8-13, sections 3.3, 3.8 and 3.9).
//!
//! The front-end never sees the types of `mychess-online`: these are plain
//! records built from [`ArenaState`]. Every text of the server passes through
//! `clean_text` with the limits of section 4 (D3934), and every number that
//! is out of range becomes 0 or `None` (D1348).

use mychess_online::models::{ArenaInfo, ArenaStatus};

use super::state::{ArenaActivity, ArenaPhase, ArenaState, MAX_PAGE};
use crate::online::game_builder::clean_text;

/// Longest tournament name shown (D3934).
const MAX_NAME: usize = 64;
/// Longest description kept for the panel.
const MAX_DESCRIPTION: usize = 1000;
/// Longest user name shown.
const MAX_USER: usize = 64;
/// Longest condition or verdict text shown.
const MAX_VERDICT: usize = 120;
/// Most players of one page.
const MAX_ROWS: usize = 100;
/// Most duels listed (D3934).
const MAX_DUELS: usize = 50;
/// Most verdicts listed.
const MAX_VERDICTS: usize = 20;

/// Where the tournament is, for the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaStage {
    /// Waiting for the start.
    Waiting,
    /// Running.
    Running,
    /// Over.
    Finished,
    /// The server did not say.
    Unknown,
}

impl From<ArenaStatus> for ArenaStage {
    fn from(status: ArenaStatus) -> ArenaStage {
        match status {
            ArenaStatus::Created => ArenaStage::Waiting,
            ArenaStatus::Started => ArenaStage::Running,
            ArenaStatus::Finished => ArenaStage::Finished,
            _ => ArenaStage::Unknown,
        }
    }
}

/// A warning shown at the top of the panel, most important first (spec 3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaWarning {
    /// MyChess does not play this time control (F1, D3902).
    TimeControl,
    /// The variant is not played here (D3903).
    Variant,
    /// A team battle is only followed (D3900).
    TeamBattle,
    /// An entry condition is not met: the texts come from the server and are
    /// shown as data, between quotes (D3907).
    Verdict {
        /// The condition.
        condition: String,
        /// The verdict.
        verdict: String,
    },
}

/// The header of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArenaHeader {
    /// The id.
    pub id: String,
    /// The full name.
    pub name: String,
    /// Who created it.
    pub created_by: Option<String>,
    /// The time control as `10+0`.
    pub clock: String,
    /// The duration in minutes.
    pub minutes: u32,
    /// The variant key (`standard`, `chess960`...).
    pub variant: String,
    /// Rated.
    pub rated: bool,
    /// Berserk allowed.
    pub berserkable: bool,
    /// Streaks do not count double.
    pub no_streak: bool,
    /// A password or entry code is needed.
    pub private: bool,
    /// Where it is.
    pub stage: ArenaStage,
    /// Seconds to the start, as the server counts them (D1334).
    pub seconds_to_start: Option<u32>,
    /// Seconds to the end.
    pub seconds_to_finish: Option<u32>,
    /// The server closed the pairings (the last minutes).
    pub pairings_closed: bool,
    /// How many players.
    pub nb_players: u32,
    /// The description, cleaned.
    pub description: Option<String>,
    /// The link to share.
    pub link: String,
}

/// One line of the standing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingRow {
    /// Place.
    pub rank: u32,
    /// Title (`GM`).
    pub title: Option<String>,
    /// Name.
    pub name: String,
    /// Rating.
    pub rating: u32,
    /// Points.
    pub score: u32,
    /// On a streak.
    pub fire: bool,
    /// Paused.
    pub withdraw: bool,
    /// The line of the user.
    pub is_me: bool,
}

/// One game of the leaders, or the featured game (spec 3.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuelRow {
    /// The game, for "watch".
    pub game_id: String,
    /// White (or the first player of a duel).
    pub white: String,
    /// Black.
    pub black: String,
    /// Rating of White.
    pub white_rating: u32,
    /// Rating of Black.
    pub black_rating: u32,
}

/// One line of the final result (spec 3.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultRow {
    /// Place.
    pub rank: u32,
    /// Name.
    pub name: String,
    /// Title.
    pub title: Option<String>,
    /// Rating.
    pub rating: u32,
    /// Points.
    pub score: u32,
    /// Performance.
    pub performance: Option<u32>,
    /// The line of the user.
    pub is_me: bool,
}

/// Where the user stands (spec 3.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MyStanding {
    /// Place.
    pub rank: u32,
    /// Points.
    pub score: u32,
    /// Paused.
    pub paused: bool,
}

/// Everything the panel needs, in one piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArenaView {
    /// The header.
    pub header: ArenaHeader,
    /// The warnings, most important first.
    pub warnings: Vec<ArenaWarning>,
    /// The page of the standing that is loaded.
    pub page: u32,
    /// The lines of that page.
    pub standing: Vec<StandingRow>,
    /// Where the user stands.
    pub me: Option<MyStanding>,
    /// The games of the leaders.
    pub duels: Vec<DuelRow>,
    /// The featured game.
    pub featured: Option<DuelRow>,
    /// The podium, once the tournament is over.
    pub podium: Vec<ResultRow>,
    /// The final table, once it is loaded.
    pub results: Vec<ResultRow>,
    /// Some rows of the final table were lost (D3933).
    pub results_incomplete: bool,
}

fn name_of(text: &str) -> String {
    clean_text(text, MAX_USER)
}

fn title_of(text: Option<&String>) -> Option<String> {
    text.map(|t| clean_text(t, 8)).filter(|t| !t.is_empty())
}

impl ArenaState {
    /// What the panel shows; `None` while no tournament is described.
    #[must_use]
    pub fn view(&self) -> Option<ArenaView> {
        let info = self.info.as_ref()?;
        let my_name = info.my_username.as_deref().map(str::to_ascii_lowercase);
        let is_me = |name: &str| {
            my_name
                .as_deref()
                .is_some_and(|me| name.to_ascii_lowercase() == me)
        };
        Some(ArenaView {
            header: Self::header(info),
            warnings: Self::warnings(info),
            // The page of the rows that are drawn, not the one that was
            // asked for: between the click and the reply the label would
            // otherwise disagree with the rows under it (D3931). The server
            // is not trusted to send a page in range.
            page: match info.standing.page {
                1..=MAX_PAGE => info.standing.page,
                _ => self.page,
            },
            standing: info
                .standing
                .players
                .iter()
                .take(MAX_ROWS)
                .map(|p| StandingRow {
                    rank: p.rank,
                    title: title_of(p.title.as_ref()),
                    name: name_of(&p.name),
                    rating: p.rating,
                    score: p.score,
                    fire: p.fire,
                    withdraw: p.withdraw,
                    is_me: is_me(&p.name),
                })
                .collect(),
            me: info.me.as_ref().map(|me| MyStanding {
                rank: me.rank,
                score: info
                    .standing
                    .players
                    .iter()
                    .find(|p| is_me(&p.name))
                    .map_or(0, |p| p.score),
                paused: me.withdraw,
            }),
            duels: info
                .duels
                .iter()
                .take(MAX_DUELS)
                .map(|d| DuelRow {
                    game_id: d.game_id.clone(),
                    white: name_of(&d.players[0].name),
                    black: name_of(&d.players[1].name),
                    white_rating: d.players[0].rating,
                    black_rating: d.players[1].rating,
                })
                .collect(),
            featured: info.featured.as_ref().map(|f| DuelRow {
                game_id: f.game_id.clone(),
                white: name_of(&f.white.name),
                black: name_of(&f.black.name),
                white_rating: f.white.rating,
                black_rating: f.black.rating,
            }),
            podium: info
                .podium
                .iter()
                .map(|p| ResultRow {
                    rank: p.rank,
                    name: name_of(&p.name),
                    title: None,
                    rating: p.rating,
                    score: p.score,
                    performance: p.performance,
                    is_me: is_me(&p.name),
                })
                .collect(),
            results: self
                .results
                .iter()
                .map(|r| ResultRow {
                    rank: r.rank,
                    name: name_of(&r.username),
                    title: title_of(r.title.as_ref()),
                    rating: r.rating,
                    score: r.score,
                    performance: r.performance,
                    is_me: is_me(&r.username),
                })
                .collect(),
            results_incomplete: self.results_incomplete,
        })
    }

    fn header(info: &ArenaInfo) -> ArenaHeader {
        ArenaHeader {
            id: info.id.as_str().to_owned(),
            name: clean_text(&info.full_name, MAX_NAME),
            created_by: info
                .created_by
                .as_deref()
                .map(name_of)
                .filter(|n| !n.is_empty()),
            clock: info.clock.label(),
            minutes: info.minutes,
            variant: info.variant_key.clone(),
            rated: info.rated,
            berserkable: info.berserkable,
            no_streak: info.no_streak,
            private: info.private,
            stage: info.status.into(),
            seconds_to_start: info.seconds_to_start,
            seconds_to_finish: info.seconds_to_finish,
            pairings_closed: info.pairings_closed,
            nb_players: info.nb_players,
            description: info
                .description
                .as_deref()
                .map(|d| clean_text(d, MAX_DESCRIPTION))
                .filter(|d| !d.is_empty()),
            link: format!("https://lichess.org/tournament/{}", info.id),
        }
    }

    fn warnings(info: &ArenaInfo) -> Vec<ArenaWarning> {
        let mut out = Vec::new();
        if !info.clock.board_compatible() {
            out.push(ArenaWarning::TimeControl);
        }
        if !matches!(info.variant_key.as_str(), "standard" | "chess960") {
            out.push(ArenaWarning::Variant);
        }
        if info.team_battle {
            out.push(ArenaWarning::TeamBattle);
        }
        for verdict in info
            .verdicts
            .list
            .iter()
            .filter(|v| !v.is_ok())
            .take(MAX_VERDICTS)
        {
            out.push(ArenaWarning::Verdict {
                condition: clean_text(&verdict.condition, MAX_VERDICT),
                verdict: clean_text(&verdict.verdict, MAX_VERDICT),
            });
        }
        out
    }

    /// A one-line description of what the user is doing, for the status bar.
    #[must_use]
    pub fn activity(&self) -> ArenaActivityView {
        match &self.phase {
            ArenaPhase::Idle => ArenaActivityView::None,
            ArenaPhase::Loading => ArenaActivityView::Loading,
            ArenaPhase::Viewing => ArenaActivityView::Viewing,
            ArenaPhase::Joining => ArenaActivityView::Joining,
            ArenaPhase::Active(ArenaActivity::Registered) => ArenaActivityView::Registered,
            ArenaPhase::Active(ArenaActivity::Waiting { .. }) => ArenaActivityView::Waiting,
            ArenaPhase::Active(ArenaActivity::InGame { .. }) => ArenaActivityView::Playing,
            ArenaPhase::Paused => ArenaActivityView::Paused,
            ArenaPhase::Ended => ArenaActivityView::Ended,
        }
    }
}

/// The phase of the tournament without the data the front-end does not need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaActivityView {
    /// No tournament.
    None,
    /// Being loaded.
    Loading,
    /// Loaded, not joined.
    Viewing,
    /// Joining.
    Joining,
    /// Joined, not started.
    Registered,
    /// Waiting for a pairing.
    Waiting,
    /// Playing.
    Playing,
    /// Paused.
    Paused,
    /// Over.
    Ended,
}

impl ArenaActivityView {
    /// The Fluent key (`arena-state-*`).
    #[must_use]
    pub fn message_key(self) -> &'static str {
        match self {
            ArenaActivityView::None => "arena-state-none",
            ArenaActivityView::Loading => "arena-state-loading",
            ArenaActivityView::Viewing => "arena-state-viewing",
            ArenaActivityView::Joining => "arena-state-joining",
            ArenaActivityView::Registered => "arena-state-registered",
            ArenaActivityView::Waiting => "arena-state-waiting",
            ArenaActivityView::Playing => "arena-state-playing",
            ArenaActivityView::Paused => "arena-state-paused",
            ArenaActivityView::Ended => "arena-state-ended",
        }
    }
}
