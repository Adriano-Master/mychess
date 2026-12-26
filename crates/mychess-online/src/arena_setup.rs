//! Creating and editing an Arena tournament: the form, its pure validation
//! and the secret entry code (spec m8-13, D3940-D3952, D3964).
//!
//! Values come from the lists the server accepts (spec section 2.3), so the
//! GUI offers choices and never free numbers. [`ArenaSetup::validate`] returns
//! **every** problem, not only the first; the server's message stays the last
//! word. Nothing here touches the network or the clock: the time is passed in.

use zeroize::Zeroize;

use crate::models::ArenaInfo;

/// Longest entry code or password accepted locally.
const MAX_CODE_CHARS: usize = 100;
/// Longest description accepted locally (D3952).
const MAX_DESCRIPTION_CHARS: usize = 1000;
/// Eleven years in milliseconds: the server refuses a farther start.
const MAX_START_AHEAD_MS: u64 = 11 * 366 * 24 * 3600 * 1000;

/// Initial clock allowed by the server, in seconds (0, 15 s ... 60 min).
pub const ARENA_CLOCK_SECS: [u16; 21] = [
    0, 15, 30, 45, 60, 90, 120, 180, 240, 300, 360, 420, 480, 600, 900, 1200, 1500, 1800, 2400,
    3000, 3600,
];
/// Increments allowed, in seconds.
pub const ARENA_INCREMENTS: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 10, 15, 20, 25, 30, 40, 50, 60];
/// Waits before the start, in minutes.
pub const ARENA_WAITS: [u8; 10] = [1, 2, 3, 5, 10, 15, 20, 30, 45, 60];
/// Allowed minimum ratings are 1000, 1100 ... 2600.
const MIN_RATING: std::ops::RangeInclusive<u16> = 1000..=2600;
/// Allowed maximum ratings are 800, 900 ... 2200.
const MAX_RATING: std::ops::RangeInclusive<u16> = 800..=2200;
/// Allowed minimum rated games.
pub const ARENA_RATED_GAMES: [u16; 12] = [0, 5, 10, 15, 20, 30, 40, 50, 75, 100, 150, 200];
/// Allowed minimum account ages, in days.
pub const ARENA_ACCOUNT_AGES: [u16; 11] = [1, 3, 7, 14, 30, 60, 90, 180, 365, 730, 1095];
/// Durations the server takes, in minutes: the values that
/// `duration_allowed` accepts, for the list of the creation window (D3940).
pub const ARENA_DURATIONS: [u16; 28] = [
    20, 25, 30, 35, 40, 45, 50, 55, 60, 70, 80, 90, 100, 110, 120, 150, 180, 210, 240, 270, 300,
    330, 360, 420, 480, 540, 600, 720,
];
/// Minimum ratings of the entry conditions (1000, 1100 ... 2600).
pub const ARENA_MIN_RATINGS: [u16; 17] = [
    1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000, 2100, 2200, 2300, 2400, 2500,
    2600,
];
/// Maximum ratings of the entry conditions (800, 900 ... 2200).
pub const ARENA_MAX_RATINGS: [u16; 15] = [
    800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000, 2100, 2200,
];

/// A tournament password or an entry code given by the organizer. `Debug` is
/// redacted, the text is zeroed on drop (best effort) and there is no
/// implicit `Clone`: use [`EntryCode::duplicate`] (D3964).
#[derive(PartialEq, Eq)]
pub struct EntryCode(String);

impl EntryCode {
    /// Validates the text: not empty, at most 100 characters, no control
    /// characters.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let ok = !text.is_empty()
            && text.chars().count() <= MAX_CODE_CHARS
            && !text.chars().any(char::is_control);
        ok.then(|| Self(text.to_owned()))
    }

    /// The secret text, for the request body only.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// An explicit copy.
    #[must_use]
    pub fn duplicate(&self) -> Self {
        Self(self.0.clone())
    }
}

impl std::fmt::Debug for EntryCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EntryCode(<redacted>)")
    }
}

impl Drop for EntryCode {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// Parameters of `POST /api/tournament/{id}/join`.
#[derive(Debug, Default)]
pub struct JoinParams {
    /// Password or per-user entry code; sent only in the request body.
    pub entry_code: Option<EntryCode>,
    /// Put the user in the pairing waiting list for about 70 s (spec F2).
    pub pair_me_asap: bool,
}

/// A clock time the server accepts (spec 2.3), stored in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMinutes(u16);

impl ClockMinutes {
    /// 10 minutes, the default.
    pub const TEN: Self = Self(600);

    /// Builds the value from seconds when the server accepts it (0, 15, 30,
    /// 45, 60, 90, 120, 180 ... 3600 s).
    #[must_use]
    pub fn from_secs(secs: u32) -> Option<Self> {
        ARENA_CLOCK_SECS
            .iter()
            .find(|c| u32::from(**c) == secs)
            .map(|c| Self(*c))
    }

    /// Every accepted value, ascending.
    pub fn all() -> impl Iterator<Item = Self> {
        ARENA_CLOCK_SECS.iter().map(|c| Self(*c))
    }

    /// The time in seconds.
    #[must_use]
    pub fn secs(self) -> u32 {
        u32::from(self.0)
    }

    /// The `clockTime` form value in minutes (`0.25`, `0.5`, `1.5`, `10`).
    #[must_use]
    pub fn form_value(self) -> String {
        match self.0 {
            15 => "0.25".to_owned(),
            30 => "0.5".to_owned(),
            45 => "0.75".to_owned(),
            90 => "1.5".to_owned(),
            s => (s / 60).to_string(),
        }
    }
}

/// When the tournament starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaStart {
    /// Minutes from now, counted by the server (`waitMinutes`).
    WaitMinutes(u8),
    /// An absolute instant in ms since the epoch (`startDate`).
    At {
        /// Milliseconds since the Unix epoch.
        epoch_ms: u64,
    },
}

/// The variants MyChess creates (D3903).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaVariant {
    /// Standard chess.
    Standard,
    /// Chess960.
    Chess960,
}

impl ArenaVariant {
    /// The Lichess key.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Chess960 => "chess960",
        }
    }
}

/// One problem found by [`ArenaSetup::validate`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SetupIssue {
    /// The name is not 2-30 characters.
    NameLength,
    /// The name contains "lichess".
    NameHasLichess,
    /// Clock time and increment are both zero.
    ClockZero,
    /// Too few games per player fit in the duration (under 3).
    DurationTooShortForClock,
    /// Too many games per player fit in the duration (over 150).
    DurationTooLongForClock,
    /// 15 s and 0+1 clocks cannot be rated.
    RatedNeedsSlowerClock,
    /// The absolute start is not in the future.
    StartInPast,
    /// The absolute start is more than 11 years away.
    StartTooFar,
    /// The minimum rating is not below the maximum.
    RatingRangeInverted,
    /// A name of the allow list (0 based) is not a valid user name.
    AllowListName(usize),
    /// The description is over 1000 characters.
    DescriptionTooLong,
    /// The password is over 100 characters.
    PasswordTooLong,
    /// A value outside the lists the server accepts (the field name).
    ValueNotAllowed(&'static str),
}

/// The form of a new (or edited) Arena tournament.
#[derive(Debug)]
pub struct ArenaSetup {
    /// Name (2-30 characters); `None` lets Lichess pick one.
    pub name: Option<String>,
    /// Initial time per player.
    pub clock_minutes: ClockMinutes,
    /// Increment in seconds (one of the allowed values).
    pub increment_secs: u8,
    /// Duration in minutes (one of the allowed values).
    pub minutes: u16,
    /// Start.
    pub start: ArenaStart,
    /// Variant.
    pub variant: ArenaVariant,
    /// Rated.
    pub rated: bool,
    /// Berserk allowed.
    pub berserkable: bool,
    /// Streaks count double.
    pub streakable: bool,
    /// Chat enabled.
    pub has_chat: bool,
    /// Description.
    pub description: Option<String>,
    /// Password (makes the tournament private).
    pub password: Option<EntryCode>,
    /// Minimum rating.
    pub min_rating: Option<u16>,
    /// Maximum rating.
    pub max_rating: Option<u16>,
    /// Minimum rated games.
    pub min_rated_games: Option<u16>,
    /// Minimum account age in days.
    pub account_age_days: Option<u16>,
    /// Allowed users (`%titled` frees titled players).
    pub allow_list: Vec<String>,
}

impl Default for ArenaSetup {
    /// 10+0, 60 minutes, starting in 5, standard, unrated (D3942, D3944).
    fn default() -> Self {
        Self {
            name: None,
            clock_minutes: ClockMinutes::TEN,
            increment_secs: 0,
            minutes: 60,
            start: ArenaStart::WaitMinutes(5),
            variant: ArenaVariant::Standard,
            rated: false,
            berserkable: true,
            streakable: true,
            has_chat: true,
            description: None,
            password: None,
            min_rating: None,
            max_rating: None,
            min_rated_games: None,
            account_age_days: None,
            allow_list: Vec::new(),
        }
    }
}

impl Clone for ArenaSetup {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            clock_minutes: self.clock_minutes,
            increment_secs: self.increment_secs,
            minutes: self.minutes,
            start: self.start,
            variant: self.variant,
            rated: self.rated,
            berserkable: self.berserkable,
            streakable: self.streakable,
            has_chat: self.has_chat,
            description: self.description.clone(),
            password: self.password.as_ref().map(EntryCode::duplicate),
            min_rating: self.min_rating,
            max_rating: self.max_rating,
            min_rated_games: self.min_rated_games,
            account_age_days: self.account_age_days,
            allow_list: self.allow_list.clone(),
        }
    }
}

/// Whether `minutes` is an allowed duration: 20-60 by 5, 70-120 by 10,
/// 150-360 by 30, 420-600 by 60, or 720.
fn duration_allowed(minutes: u16) -> bool {
    match minutes {
        20..=60 => minutes.is_multiple_of(5),
        61..=120 => minutes.is_multiple_of(10) && minutes >= 70,
        121..=360 => minutes.is_multiple_of(30) && minutes >= 150,
        361..=600 => minutes.is_multiple_of(60),
        720 => true,
        _ => false,
    }
}

/// Whether `name` looks like a Lichess user name (or `%titled`).
fn user_name_ok(name: &str) -> bool {
    name == "%titled"
        || ((2..=30).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

fn flag(value: bool) -> String {
    if value { "true" } else { "false" }.to_owned()
}

impl ArenaSetup {
    /// Whether the Board API can play this clock (spec F1, D3942).
    #[must_use]
    pub fn board_compatible(&self) -> bool {
        self.clock().board_compatible()
    }

    fn clock(&self) -> crate::models::ArenaClock {
        crate::models::ArenaClock {
            limit_secs: self.clock_minutes.secs(),
            increment_secs: u32::from(self.increment_secs),
        }
    }

    /// `5 * (96 c + 48 i + 15)` with `c` in minutes: an exact integer so the
    /// 3-150 games bounds never suffer from float rounding.
    fn denominator5(&self) -> u64 {
        8 * u64::from(self.clock_minutes.secs()) + 240 * u64::from(self.increment_secs) + 75
    }

    /// The server's estimate of games one player can play:
    /// `minutes * 60 / (96 * clockTime + 48 * increment + 15)`.
    #[must_use]
    pub fn estimated_games(&self) -> f64 {
        // The denominator is far below 2^52, so the conversion is exact.
        #[allow(clippy::cast_precision_loss)]
        let den = self.denominator5() as f64;
        f64::from(self.minutes) * 300.0 / den
    }

    /// Whether the server keeps berserk on (`increment <= 2 * clockTime`).
    #[must_use]
    pub fn berserk_effective(&self) -> bool {
        u32::from(self.increment_secs) * 60 <= 2 * self.clock_minutes.secs()
    }

    /// Every problem of the form, in a stable order; `now_ms` is the PC clock
    /// used for the absolute start (approximate, the server decides).
    ///
    /// # Errors
    /// The list of issues, never empty.
    #[allow(clippy::too_many_lines)]
    pub fn validate(&self, now_ms: u64) -> Result<(), Vec<SetupIssue>> {
        let mut issues = Vec::new();
        if let Some(name) = self
            .name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
        {
            if !(2..=30).contains(&name.chars().count()) || name.chars().any(char::is_control) {
                issues.push(SetupIssue::NameLength);
            }
            if name.to_lowercase().contains("lichess") {
                issues.push(SetupIssue::NameHasLichess);
            }
        }
        if !ARENA_INCREMENTS.contains(&self.increment_secs) {
            issues.push(SetupIssue::ValueNotAllowed("clockIncrement"));
        }
        if !duration_allowed(self.minutes) {
            issues.push(SetupIssue::ValueNotAllowed("minutes"));
        }
        let zero = self.clock_minutes.secs() == 0 && self.increment_secs == 0;
        if zero {
            issues.push(SetupIssue::ClockZero);
        } else {
            let scaled = u64::from(self.minutes) * 300;
            let den = self.denominator5();
            if scaled < 3 * den {
                issues.push(SetupIssue::DurationTooShortForClock);
            } else if scaled > 150 * den {
                issues.push(SetupIssue::DurationTooLongForClock);
            }
        }
        let secs = self.clock_minutes.secs();
        if self.rated
            && ((secs == 15 && self.increment_secs == 0) || (secs == 0 && self.increment_secs == 1))
        {
            issues.push(SetupIssue::RatedNeedsSlowerClock);
        }
        match self.start {
            ArenaStart::WaitMinutes(w) if !ARENA_WAITS.contains(&w) => {
                issues.push(SetupIssue::ValueNotAllowed("waitMinutes"));
            }
            ArenaStart::At { epoch_ms } if epoch_ms <= now_ms => {
                issues.push(SetupIssue::StartInPast);
            }
            ArenaStart::At { epoch_ms } if epoch_ms > now_ms.saturating_add(MAX_START_AHEAD_MS) => {
                issues.push(SetupIssue::StartTooFar);
            }
            ArenaStart::WaitMinutes(_) | ArenaStart::At { .. } => {}
        }
        if self
            .min_rating
            .is_some_and(|r| !MIN_RATING.contains(&r) || r % 100 != 0)
        {
            issues.push(SetupIssue::ValueNotAllowed("minRating"));
        }
        if self
            .max_rating
            .is_some_and(|r| !MAX_RATING.contains(&r) || r % 100 != 0)
        {
            issues.push(SetupIssue::ValueNotAllowed("maxRating"));
        }
        if self
            .min_rated_games
            .is_some_and(|n| !ARENA_RATED_GAMES.contains(&n))
        {
            issues.push(SetupIssue::ValueNotAllowed("nbRatedGame"));
        }
        if self
            .account_age_days
            .is_some_and(|n| !ARENA_ACCOUNT_AGES.contains(&n))
        {
            issues.push(SetupIssue::ValueNotAllowed("accountAge"));
        }
        if let (Some(min), Some(max)) = (self.min_rating, self.max_rating)
            && min >= max
        {
            issues.push(SetupIssue::RatingRangeInverted);
        }
        for (i, name) in self.allow_list.iter().enumerate() {
            if !user_name_ok(name) {
                issues.push(SetupIssue::AllowListName(i));
            }
        }
        if self
            .description
            .as_deref()
            .is_some_and(|d| d.chars().count() > MAX_DESCRIPTION_CHARS)
        {
            issues.push(SetupIssue::DescriptionTooLong);
        }
        if self
            .password
            .as_ref()
            .is_some_and(|p| p.expose().chars().count() > MAX_CODE_CHARS)
        {
            issues.push(SetupIssue::PasswordTooLong);
        }
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues)
        }
    }

    /// The `application/x-www-form-urlencoded` fields of `POST
    /// /api/tournament` (spec 2.3). Optional fields appear only when filled;
    /// `startDate` replaces `waitMinutes`; `teamBattleByTeam` and
    /// `conditions.bots` are never sent (D3940). The password is in this list
    /// (it travels in the body), so never log the result.
    #[must_use]
    pub fn form_fields(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        self.push_name(&mut out);
        out.push(("clockTime".to_owned(), self.clock_minutes.form_value()));
        out.push(("clockIncrement".to_owned(), self.increment_secs.to_string()));
        out.push(("minutes".to_owned(), self.minutes.to_string()));
        match self.start {
            ArenaStart::WaitMinutes(w) => out.push(("waitMinutes".to_owned(), w.to_string())),
            ArenaStart::At { epoch_ms } => out.push(("startDate".to_owned(), epoch_ms.to_string())),
        }
        out.push(("variant".to_owned(), self.variant.key().to_owned()));
        self.push_flags_and_conditions(&mut out);
        out
    }

    /// The fields of `POST /api/tournament/{id}`: like [`form_fields`] but a
    /// value the server forbids changing in the tournament's current state
    /// keeps the old one (clock and variant once players joined) or is left
    /// out (the start once it began). The server stays the authority.
    ///
    /// [`form_fields`]: Self::form_fields
    #[must_use]
    pub fn form_fields_for(&self, old: &ArenaInfo) -> Vec<(String, String)> {
        let started = !matches!(
            old.status,
            crate::models::ArenaStatus::Created | crate::models::ArenaStatus::Unknown
        );
        let joined = old.nb_players > 0 || started;
        let mut out = Vec::new();
        self.push_name(&mut out);
        let (time, inc) = if joined && (old.clock.limit_secs > 0 || old.clock.increment_secs > 0) {
            (
                ClockMinutes::from_secs(old.clock.limit_secs).unwrap_or(self.clock_minutes),
                u8::try_from(old.clock.increment_secs).unwrap_or(self.increment_secs),
            )
        } else {
            (self.clock_minutes, self.increment_secs)
        };
        out.push(("clockTime".to_owned(), time.form_value()));
        out.push(("clockIncrement".to_owned(), inc.to_string()));
        out.push(("minutes".to_owned(), self.minutes.to_string()));
        if !started {
            match self.start {
                ArenaStart::WaitMinutes(w) => out.push(("waitMinutes".to_owned(), w.to_string())),
                ArenaStart::At { epoch_ms } => {
                    out.push(("startDate".to_owned(), epoch_ms.to_string()));
                }
            }
        }
        let variant = if joined && !old.variant_key.is_empty() {
            old.variant_key.clone()
        } else {
            self.variant.key().to_owned()
        };
        out.push(("variant".to_owned(), variant));
        self.push_flags_and_conditions(&mut out);
        out
    }

    fn push_name(&self, out: &mut Vec<(String, String)>) {
        if let Some(name) = self
            .name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
        {
            out.push(("name".to_owned(), name.to_owned()));
        }
    }

    fn push_flags_and_conditions(&self, out: &mut Vec<(String, String)>) {
        out.push(("rated".to_owned(), flag(self.rated)));
        out.push((
            "berserkable".to_owned(),
            flag(self.berserkable && self.berserk_effective()),
        ));
        out.push(("streakable".to_owned(), flag(self.streakable)));
        out.push(("hasChat".to_owned(), flag(self.has_chat)));
        if let Some(d) = self.description.as_deref().filter(|d| !d.trim().is_empty()) {
            out.push(("description".to_owned(), d.to_owned()));
        }
        if let Some(p) = &self.password {
            out.push(("password".to_owned(), p.expose().to_owned()));
        }
        if let Some(r) = self.min_rating {
            out.push(("conditions.minRating.rating".to_owned(), r.to_string()));
        }
        if let Some(r) = self.max_rating {
            out.push(("conditions.maxRating.rating".to_owned(), r.to_string()));
        }
        if let Some(n) = self.min_rated_games {
            out.push(("conditions.nbRatedGame.nb".to_owned(), n.to_string()));
        }
        if let Some(n) = self.account_age_days {
            out.push(("conditions.accountAge".to_owned(), n.to_string()));
        }
        if !self.allow_list.is_empty() {
            out.push(("conditions.allowList".to_owned(), self.allow_list.join(",")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(clock_secs: u32, inc: u8, minutes: u16) -> ArenaSetup {
        ArenaSetup {
            clock_minutes: ClockMinutes::from_secs(clock_secs).expect("clock"),
            increment_secs: inc,
            minutes,
            ..ArenaSetup::default()
        }
    }

    fn issues(s: &ArenaSetup) -> Vec<SetupIssue> {
        s.validate(1_000).err().unwrap_or_default()
    }

    #[test]
    fn every_offered_value_is_one_the_server_takes() {
        // The window only offers these; a value that drifted from the lists
        // of `validate` would reach the server and come back as a 400.
        for minutes in ARENA_DURATIONS {
            assert!(duration_allowed(minutes), "duration {minutes}");
        }
        for rating in ARENA_MIN_RATINGS {
            assert!(
                MIN_RATING.contains(&rating) && rating % 100 == 0,
                "{rating}"
            );
        }
        for rating in ARENA_MAX_RATINGS {
            assert!(
                MAX_RATING.contains(&rating) && rating % 100 == 0,
                "{rating}"
            );
        }
        let durations = (0..=u16::MAX).filter(|m| duration_allowed(*m)).count();
        assert_eq!(durations, ARENA_DURATIONS.len(), "a duration is missing");
        let mins = MIN_RATING.filter(|r| r % 100 == 0).count();
        assert_eq!(mins, ARENA_MIN_RATINGS.len());
        let maxs = MAX_RATING.filter(|r| r % 100 == 0).count();
        assert_eq!(maxs, ARENA_MAX_RATINGS.len());
    }

    #[test]
    fn default_is_valid_and_playable() {
        let s = ArenaSetup::default();
        assert_eq!(s.validate(0), Ok(()));
        assert!(s.board_compatible());
        assert!((s.estimated_games() - 3600.0 / 975.0).abs() < 1e-9);
    }

    #[test]
    fn duration_versus_clock_bounds() {
        // 8+0 in 40 minutes: 2400 / 783 = 3.06 games.
        assert_eq!(issues(&setup(480, 0, 40)), vec![]);
        assert_eq!(
            issues(&setup(1800, 0, 20)),
            vec![SetupIssue::DurationTooShortForClock]
        );
        assert_eq!(
            issues(&setup(15, 0, 720)),
            vec![SetupIssue::DurationTooLongForClock]
        );
        // 4+6 is the shortest playable tournament: 35 minutes (D3942).
        assert_eq!(issues(&setup(240, 6, 35)), vec![]);
        assert_eq!(
            issues(&setup(240, 6, 30)),
            vec![SetupIssue::DurationTooShortForClock]
        );
        assert_eq!(
            issues(&setup(240, 6, 37)),
            vec![SetupIssue::ValueNotAllowed("minutes")]
        );
    }

    #[test]
    fn reports_every_issue_together() {
        let s = ArenaSetup {
            name: Some("My LICHESS cup".to_owned()),
            clock_minutes: ClockMinutes::from_secs(0).expect("clock"),
            increment_secs: 0,
            rated: true,
            start: ArenaStart::At { epoch_ms: 10 },
            min_rating: Some(2000),
            max_rating: Some(1500),
            allow_list: vec!["ok_user".to_owned(), "bad name".to_owned()],
            ..ArenaSetup::default()
        };
        let found = issues(&s);
        for want in [
            SetupIssue::NameHasLichess,
            SetupIssue::ClockZero,
            SetupIssue::StartInPast,
            SetupIssue::RatingRangeInverted,
            SetupIssue::AllowListName(1),
        ] {
            assert!(found.contains(&want), "{want:?} in {found:?}");
        }
    }

    #[test]
    fn rated_fast_clocks_and_name_length() {
        let mut s = setup(15, 0, 20);
        s.rated = true;
        assert!(issues(&s).contains(&SetupIssue::RatedNeedsSlowerClock));
        let mut s = ArenaSetup {
            name: Some("x".to_owned()),
            ..ArenaSetup::default()
        };
        assert_eq!(issues(&s), vec![SetupIssue::NameLength]);
        s.name = Some("   ".to_owned());
        assert_eq!(issues(&s), vec![]);
    }

    #[test]
    fn start_in_the_future_and_too_far() {
        let mut s = ArenaSetup {
            start: ArenaStart::At { epoch_ms: 2_000 },
            ..ArenaSetup::default()
        };
        assert_eq!(s.validate(1_000), Ok(()));
        s.start = ArenaStart::At {
            epoch_ms: 1_000 + MAX_START_AHEAD_MS + 1,
        };
        assert_eq!(s.validate(1_000), Err(vec![SetupIssue::StartTooFar]));
        s.start = ArenaStart::WaitMinutes(4);
        assert_eq!(
            s.validate(1_000),
            Err(vec![SetupIssue::ValueNotAllowed("waitMinutes")])
        );
    }

    #[test]
    fn form_fields_match_the_server_names() {
        let mut s = setup(30, 0, 20);
        s.start = ArenaStart::At {
            epoch_ms: 1_800_000_000_000,
        };
        s.password = EntryCode::new("s3cret");
        s.min_rating = Some(1500);
        s.allow_list = vec!["ana".to_owned(), "%titled".to_owned()];
        let fields = s.form_fields();
        let get = |k: &str| fields.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("clockTime"), Some("0.5"));
        assert_eq!(get("clockIncrement"), Some("0"));
        assert_eq!(get("minutes"), Some("20"));
        assert_eq!(get("startDate"), Some("1800000000000"));
        assert_eq!(get("waitMinutes"), None);
        assert_eq!(get("variant"), Some("standard"));
        assert_eq!(get("rated"), Some("false"));
        assert_eq!(get("berserkable"), Some("true"));
        assert_eq!(get("password"), Some("s3cret"));
        assert_eq!(get("conditions.minRating.rating"), Some("1500"));
        assert_eq!(get("conditions.maxRating.rating"), None);
        assert_eq!(get("conditions.allowList"), Some("ana,%titled"));
        assert!(
            !fields
                .iter()
                .any(|(n, _)| n.contains("teamBattle") || n == "conditions.bots")
        );
        assert_eq!(get("name"), None);
        assert_eq!(
            ArenaSetup::default()
                .form_fields()
                .iter()
                .find(|(n, _)| n == "waitMinutes")
                .map(|(_, v)| v.as_str()),
            Some("5")
        );
    }

    #[test]
    fn berserk_is_off_when_the_server_would_ignore_it() {
        let s = setup(60, 5, 60);
        assert!(!s.berserk_effective());
        let fields = s.form_fields();
        assert!(fields.contains(&("berserkable".to_owned(), "false".to_owned())));
    }

    #[test]
    fn clock_values_round_trip() {
        assert_eq!(ClockMinutes::all().count(), 21);
        assert_eq!(
            ClockMinutes::from_secs(90)
                .map(ClockMinutes::form_value)
                .as_deref(),
            Some("1.5")
        );
        assert_eq!(
            ClockMinutes::from_secs(3600)
                .map(ClockMinutes::form_value)
                .as_deref(),
            Some("60")
        );
        assert_eq!(ClockMinutes::from_secs(100), None);
    }

    #[test]
    fn durations_follow_the_server_list() {
        for ok in [20, 25, 60, 70, 120, 150, 180, 360, 420, 600, 720] {
            assert!(duration_allowed(ok), "{ok}");
        }
        for bad in [0, 19, 21, 65, 61, 130, 160, 400, 660, 721] {
            assert!(!duration_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn entry_code_is_redacted_and_validated() {
        let code = EntryCode::new("hunter2").expect("code");
        assert!(!format!("{code:?}").contains("hunter2"));
        let s = ArenaSetup {
            password: Some(code),
            ..ArenaSetup::default()
        };
        assert!(!format!("{s:?}").contains("hunter2"));
        assert!(
            !format!(
                "{:?}",
                JoinParams {
                    entry_code: s.password.as_ref().map(EntryCode::duplicate),
                    pair_me_asap: true
                }
            )
            .contains("hunter2")
        );
        assert!(EntryCode::new("").is_none());
        assert!(EntryCode::new("a\nb").is_none());
        assert!(EntryCode::new(&"x".repeat(101)).is_none());
        assert_eq!(
            s.clone().password.map(|p| p.expose().to_owned()).as_deref(),
            Some("hunter2")
        );
    }

    #[test]
    fn edit_keeps_forbidden_values_of_the_old_tournament() {
        let old = ArenaInfo::from_json(
            br#"{"id":"AbCdEfGh","status":20,"nbPlayers":4,"variant":"chess960","clock":{"limit":600,"increment":0}}"#,
        )
        .expect("info");
        let mut s = setup(300, 3, 60);
        s.variant = ArenaVariant::Standard;
        let fields = s.form_fields_for(&old);
        let get = |k: &str| fields.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("clockTime"), Some("10"));
        assert_eq!(get("clockIncrement"), Some("0"));
        assert_eq!(get("variant"), Some("chess960"));
        assert_eq!(get("waitMinutes"), None);
        assert_eq!(get("startDate"), None);
        assert_eq!(get("minutes"), Some("60"));
    }
}
