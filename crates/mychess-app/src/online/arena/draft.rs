//! The form of a tournament being created or edited (spec m8-13, D3940-D3952).
//!
//! [`ArenaDraft`] is what the window holds: text and choices. Turning it into
//! an [`ArenaSetup`] is pure and total, so the front-end can show the
//! problems of every field while the user types, without a call. The clock of
//! the PC comes in as `now_ms` (D3943); nothing here reads it.

use mychess_online::models::{ArenaInfo, parse_iso8601_ms};
use mychess_online::{ArenaSetup, ArenaStart, ArenaVariant, ClockMinutes, SetupIssue};

use super::message::{ArenaCode, ArenaFormIssue};

/// Longest description kept (D3952).
const MAX_DESCRIPTION_CHARS: usize = 1000;
/// Most names of the allow list.
const MAX_ALLOW_LIST: usize = 1000;

/// Where the tournament begins, as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftStart {
    /// In `minutes` from now, counted by the server.
    In {
        /// Minutes to wait (1 to 60).
        minutes: u8,
    },
    /// At an absolute UTC instant typed as `YYYY-MM-DD HH:MM` (D3943).
    At {
        /// What the user typed.
        text: String,
    },
}

impl Default for DraftStart {
    fn default() -> DraftStart {
        DraftStart::In { minutes: 5 }
    }
}

impl DraftStart {
    /// The instant in milliseconds since the Unix epoch, for
    /// [`DraftStart::At`] only; `None` when the text cannot be read.
    #[must_use]
    pub fn epoch_ms(&self) -> Option<u64> {
        match self {
            DraftStart::In { .. } => None,
            DraftStart::At { text } => parse_utc_minute(text),
        }
    }
}

/// `YYYY-MM-DD HH:MM` (UTC) as milliseconds since the Unix epoch; `None` for
/// anything else. The same reader as the server's ISO-8601 (D3906), so a
/// leap day or a bad month is refused in one place. Never panics.
#[must_use]
pub fn parse_utc_minute(text: &str) -> Option<u64> {
    let text = text.trim();
    let (date, time) = text.split_once([' ', 'T'])?;
    if date.len() != 10 || time.len() != 5 {
        return None;
    }
    parse_iso8601_ms(&format!("{date}T{time}:00Z"))
}

/// `YYYY-MM-DD HH:MM` (UTC) of `epoch_ms`, for the preview of the window.
#[must_use]
pub fn format_utc_minute(epoch_ms: u64) -> String {
    let (y, m, d, hh, mm, _) = crate::online::utc_parts(epoch_ms / 1000);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

/// The form of the "create a tournament" window.
///
/// Every numeric field holds a value of the lists the server accepts (spec
/// 2.3): the window offers choices, never a free number, so
/// [`ArenaSetup::validate`] only has to confirm them.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaDraft {
    /// Name; empty lets Lichess pick one.
    pub name: String,
    /// Initial time per player, in seconds (0, 15, 30 ... 3600).
    pub clock_secs: u32,
    /// Increment in seconds.
    pub increment_secs: u8,
    /// Duration in minutes.
    pub minutes: u16,
    /// When it starts.
    pub start: DraftStart,
    /// Chess960 instead of standard (D3903).
    pub chess960: bool,
    /// Rated (off by default, D3944).
    pub rated: bool,
    /// Berserk allowed.
    pub berserkable: bool,
    /// Streaks count double.
    pub streakable: bool,
    /// Chat enabled.
    pub has_chat: bool,
    /// Description (up to 1000 characters).
    pub description: String,
    /// Password; makes the tournament private (D3945).
    pub password: Option<ArenaCode>,
    /// Minimum rating of the entry conditions.
    pub min_rating: Option<u16>,
    /// Maximum rating.
    pub max_rating: Option<u16>,
    /// Minimum number of rated games.
    pub min_rated_games: Option<u16>,
    /// Minimum age of the account, in days.
    pub account_age_days: Option<u16>,
    /// Allowed users, one name per line.
    pub allow_list: String,
    /// Join the tournament as soon as it is created (D3946).
    pub join_on_create: bool,
}

impl Default for ArenaDraft {
    /// 10+0, 60 minutes, starting in 5, standard, casual (D3942, D3944).
    fn default() -> ArenaDraft {
        ArenaDraft {
            name: String::new(),
            clock_secs: 600,
            increment_secs: 0,
            minutes: 60,
            start: DraftStart::default(),
            chess960: false,
            rated: false,
            berserkable: true,
            streakable: true,
            has_chat: true,
            description: String::new(),
            password: None,
            min_rating: None,
            max_rating: None,
            min_rated_games: None,
            account_age_days: None,
            allow_list: String::new(),
            join_on_create: true,
        }
    }
}

impl ArenaDraft {
    /// The form filled from the preferences of the user (D3970).
    #[must_use]
    pub fn from_prefs(prefs: &crate::online::OnlinePrefs) -> ArenaDraft {
        ArenaDraft {
            clock_secs: prefs.arena_time_secs,
            increment_secs: u8::try_from(prefs.arena_increment_secs).unwrap_or(0),
            minutes: prefs.arena_minutes,
            start: DraftStart::In {
                minutes: prefs.arena_wait_minutes,
            },
            rated: prefs.arena_rated,
            berserkable: prefs.arena_berserkable,
            streakable: prefs.arena_streakable,
            join_on_create: prefs.arena_join_on_create,
            ..ArenaDraft::default()
        }
    }

    /// The form of an existing tournament, for the edit window (D3948). The
    /// password is never read back from the server: it does not send it.
    #[must_use]
    pub(crate) fn from_info(info: &ArenaInfo) -> ArenaDraft {
        ArenaDraft {
            name: info.full_name.clone(),
            clock_secs: info.clock.limit_secs,
            increment_secs: u8::try_from(info.clock.increment_secs).unwrap_or(0),
            minutes: u16::try_from(info.minutes).unwrap_or(60),
            start: info
                .starts_at_ms
                .map_or_else(DraftStart::default, |ms| DraftStart::At {
                    text: format_utc_minute(ms),
                }),
            chess960: info.variant_key == "chess960",
            rated: info.rated,
            berserkable: info.berserkable,
            streakable: !info.no_streak,
            description: info.description.clone().unwrap_or_default(),
            join_on_create: false,
            ..ArenaDraft::default()
        }
    }

    /// The names of the allow list, one per line, blanks dropped.
    #[must_use]
    pub fn allow_names(&self) -> Vec<String> {
        self.allow_list
            .lines()
            .flat_map(|line| line.split([',', ' ', '\t']))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .take(MAX_ALLOW_LIST)
            .map(str::to_owned)
            .collect()
    }

    /// The setup the server is sent, or the problems to show by field.
    ///
    /// Values outside the lists the server accepts come back as
    /// [`SetupIssue::ValueNotAllowed`], so a front-end that offers a free
    /// number cannot slip one through.
    ///
    /// # Errors
    /// Every problem found, in a stable order, never empty.
    pub fn to_setup(&self, now_ms: u64) -> Result<ArenaSetup, Vec<ArenaFormIssue>> {
        let mut issues: Vec<ArenaFormIssue> = Vec::new();
        let local = |issue: SetupIssue, issues: &mut Vec<ArenaFormIssue>| {
            issues.push(ArenaFormIssue::Local(issue));
        };
        let clock = if let Some(clock) = ClockMinutes::from_secs(self.clock_secs) {
            clock
        } else {
            local(SetupIssue::ValueNotAllowed("clockTime"), &mut issues);
            ClockMinutes::TEN
        };
        let start = match &self.start {
            DraftStart::In { minutes } => ArenaStart::WaitMinutes(*minutes),
            DraftStart::At { text } => {
                if let Some(epoch_ms) = parse_utc_minute(text) {
                    ArenaStart::At { epoch_ms }
                } else {
                    local(SetupIssue::ValueNotAllowed("startDate"), &mut issues);
                    // A start that cannot be read must not become "now": the
                    // validation below would then accept it.
                    ArenaStart::At { epoch_ms: 0 }
                }
            }
        };
        let name = self.name.trim();
        let description = self.description.trim();
        if description.chars().count() > MAX_DESCRIPTION_CHARS {
            local(SetupIssue::DescriptionTooLong, &mut issues);
        }
        let setup = ArenaSetup {
            name: (!name.is_empty()).then(|| name.to_owned()),
            clock_minutes: clock,
            increment_secs: self.increment_secs,
            minutes: self.minutes,
            start,
            variant: if self.chess960 {
                ArenaVariant::Chess960
            } else {
                ArenaVariant::Standard
            },
            rated: self.rated,
            berserkable: self.berserkable,
            streakable: self.streakable,
            has_chat: self.has_chat,
            description: (!description.is_empty())
                .then(|| description.chars().take(MAX_DESCRIPTION_CHARS).collect()),
            password: self.password.as_ref().map(|c| c.duplicate().into_inner()),
            min_rating: self.min_rating,
            max_rating: self.max_rating,
            min_rated_games: self.min_rated_games,
            account_age_days: self.account_age_days,
            allow_list: self.allow_names(),
        };
        if let Err(found) = setup.validate(now_ms) {
            for issue in found {
                // A start that could not be read is already reported as
                // "not allowed": the server would say the same twice.
                let duplicate = matches!(issue, SetupIssue::StartInPast)
                    && issues.contains(&ArenaFormIssue::Local(SetupIssue::ValueNotAllowed(
                        "startDate",
                    )));
                if !duplicate {
                    issues.push(ArenaFormIssue::Local(issue));
                }
            }
        }
        if issues.is_empty() {
            Ok(setup)
        } else {
            Err(issues)
        }
    }

    /// Whether MyChess can play the time control of the form (F1, D3942).
    #[must_use]
    pub fn board_compatible(&self) -> bool {
        mychess_online::models::ArenaClock {
            limit_secs: self.clock_secs,
            increment_secs: u32::from(self.increment_secs),
        }
        .board_compatible()
    }

    /// The preview of the window: start and end in UTC and how many games a
    /// player is expected to play (D3942). `None` for a start that cannot be
    /// read. The absolute times are approximate: the server has its own
    /// clock.
    #[must_use]
    pub fn preview(&self, now_ms: u64) -> Option<DraftPreview> {
        let start_ms = match &self.start {
            DraftStart::In { minutes } => {
                now_ms.saturating_add(u64::from(*minutes).saturating_mul(60_000))
            }
            DraftStart::At { .. } => self.start.epoch_ms()?,
        };
        let end_ms = start_ms.saturating_add(u64::from(self.minutes).saturating_mul(60_000));
        let games = ArenaSetup {
            clock_minutes: ClockMinutes::from_secs(self.clock_secs)?,
            increment_secs: self.increment_secs,
            minutes: self.minutes,
            ..ArenaSetup::default()
        }
        .estimated_games();
        let games = games.round().clamp(0.0, 999.0);
        // `round` leaves no fraction and `clamp` bounds the value to 0..=999,
        // so the conversion is exact; a NaN estimate saturates to 0.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let games = games as u32;
        Some(DraftPreview {
            start_utc: format_utc_minute(start_ms),
            end_utc: format_utc_minute(end_ms),
            games,
        })
    }
}

/// The preview of the creation form (D3942).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftPreview {
    /// Start, `YYYY-MM-DD HH:MM` UTC (approximate).
    pub start_utc: String,
    /// End, the same way.
    pub end_utc: String,
    /// Games one player is expected to play.
    pub games: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-10-29 21:25:00 UTC.
    const NOW_MS: u64 = 1_793_309_100_000;

    #[test]
    fn the_default_form_is_accepted() {
        let draft = ArenaDraft::default();
        let setup = draft.to_setup(NOW_MS).expect("the default is valid");
        assert_eq!(setup.clock_minutes.secs(), 600);
        assert_eq!(setup.minutes, 60);
        assert!(!setup.rated && draft.board_compatible());
    }

    #[test]
    fn an_absolute_start_is_read_and_shown_in_utc() {
        assert_eq!(
            parse_utc_minute("2026-10-29 21:25"),
            Some(1_793_309_100_000)
        );
        assert_eq!(format_utc_minute(1_793_309_100_000), "2026-10-29 21:25");
        // A leap day exists in 2028 and not in 2026.
        assert!(parse_utc_minute("2028-02-29 00:00").is_some());
        assert!(parse_utc_minute("2026-02-29 00:00").is_none());
        for bad in [
            "",
            "2026-10-29",
            "2026-13-01 00:00",
            "2026-10-29 24:00",
            "26-10-29 21:25",
            "2026/10/29 21:25",
            "2026-10-29 21:25:00",
        ] {
            assert!(parse_utc_minute(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_start_that_cannot_be_read_is_one_problem_not_two() {
        let draft = ArenaDraft {
            start: DraftStart::At {
                text: "tomorrow".to_owned(),
            },
            ..ArenaDraft::default()
        };
        let issues = draft.to_setup(NOW_MS).expect_err("a bad start");
        assert_eq!(
            issues,
            vec![ArenaFormIssue::Local(SetupIssue::ValueNotAllowed(
                "startDate"
            ))]
        );
    }

    #[test]
    fn a_clock_outside_the_list_of_the_server_is_refused() {
        let draft = ArenaDraft {
            clock_secs: 7,
            ..ArenaDraft::default()
        };
        let issues = draft.to_setup(NOW_MS).expect_err("7 s is not a choice");
        assert!(
            issues.contains(&ArenaFormIssue::Local(SetupIssue::ValueNotAllowed(
                "clockTime"
            ))),
            "{issues:?}"
        );
    }

    #[test]
    fn every_problem_of_the_form_comes_back_at_once() {
        let draft = ArenaDraft {
            name: "L".to_owned(),
            clock_secs: 1800,
            increment_secs: 0,
            minutes: 20,
            ..ArenaDraft::default()
        };
        let issues = draft.to_setup(NOW_MS).expect_err("two problems");
        assert!(
            issues.contains(&ArenaFormIssue::Local(SetupIssue::NameLength)),
            "{issues:?}"
        );
        assert!(
            issues.contains(&ArenaFormIssue::Local(SetupIssue::DurationTooShortForClock)),
            "{issues:?}"
        );
    }

    #[test]
    fn the_preview_shows_the_start_the_end_and_the_number_of_games() {
        let draft = ArenaDraft::default();
        let preview = draft.preview(NOW_MS).expect("a preview");
        assert_eq!(preview.start_utc, "2026-10-29 21:30");
        assert_eq!(preview.end_utc, "2026-10-29 22:30");
        // 60 * 300 / (8 * 600 + 75) = 3.7 games of 10+0 in an hour.
        assert_eq!(preview.games, 4);
    }

    #[test]
    fn the_allow_list_takes_names_separated_by_lines_commas_or_blanks() {
        let draft = ArenaDraft {
            allow_list: " ana, beto\ncarla\n\n  davi \n".to_owned(),
            ..ArenaDraft::default()
        };
        assert_eq!(draft.allow_names(), ["ana", "beto", "carla", "davi"]);
    }

    #[test]
    fn the_password_of_the_form_never_shows_in_debug() {
        let draft = ArenaDraft {
            password: ArenaCode::new("letmein"),
            ..ArenaDraft::default()
        };
        let shown = format!("{draft:?}");
        assert!(!shown.contains("letmein"), "{shown}");
        let setup = draft.to_setup(NOW_MS).expect("valid");
        assert!(!format!("{setup:?}").contains("letmein"));
    }
}
