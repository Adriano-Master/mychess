//! The messages of the Arena tournaments (spec m8-13, D3961, D3962, D3964).
//!
//! The front-end never sees the types of `mychess-online`: the answers of
//! the server travel inside the opaque [`ArenaReply`], the way
//! [`StreamUpdate`](crate::online::OnlineMessage) carries what the streams
//! say. The instant of every message comes from the caller (D3962): nothing
//! here reads the clock.

use std::fmt;
use std::time::Instant;

use mychess_online::models::{ArenaInfo, ArenaResults, JoinRefusal};
use mychess_online::{EntryCode, SetupIssue};

use super::draft::ArenaDraft;
use crate::error::RequestId;
use crate::online::OnlineError;

/// A tournament password or a per-user entry code on its way to the server
/// (D3964).
///
/// `Debug` is redacted, the text is zeroed when it is dropped and the only
/// copies are the explicit ones: [`Clone`] is written by hand (the message
/// and the effect need it) and never derived, so a copy is always visible in
/// the code.
pub struct ArenaCode(EntryCode);

impl ArenaCode {
    /// The code typed by the user; `None` for a text that could not be a
    /// code (empty, over 100 characters or with control characters).
    #[must_use]
    pub fn new(text: &str) -> Option<ArenaCode> {
        EntryCode::new(text).map(ArenaCode)
    }

    /// An explicit copy.
    #[must_use]
    pub fn duplicate(&self) -> ArenaCode {
        ArenaCode(self.0.duplicate())
    }

    pub(crate) fn into_inner(self) -> EntryCode {
        self.0
    }
}

impl Clone for ArenaCode {
    fn clone(&self) -> ArenaCode {
        self.duplicate()
    }
}

impl fmt::Debug for ArenaCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArenaCode(<redacted>)")
    }
}

impl PartialEq for ArenaCode {
    /// Two codes are equal when the texts are; used by the tests only.
    fn eq(&self, other: &ArenaCode) -> bool {
        self.0 == other.0
    }
}

impl Eq for ArenaCode {}

/// What a tournament timer waits for (D3962).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaTimer {
    /// Ask the server about the tournament again (D3930).
    Poll,
    /// Register for a pairing (D3912).
    Pair,
    /// A `join` has been in flight too long (D3912).
    JoinWatchdog,
    /// The pause delay the server announced is over (D3913).
    PauseRetry,
}

/// Why a `join` was sent: the answer is shown differently (D3911, D3912).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum JoinCause {
    /// The user pressed "Join".
    Enter,
    /// The user pressed "Resume" after a pause.
    Resume,
    /// The schedule registered him for the next pairing.
    Pairing,
    /// The tournament was just created with "join on create" on (D3946).
    AfterCreate,
}

impl JoinCause {
    /// Whether the user is waiting for this answer on screen.
    pub(crate) fn is_explicit(self) -> bool {
        !matches!(self, JoinCause::Pairing)
    }
}

/// Why a `join` failed (D3907, D3908).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum JoinError {
    /// The server refused it with one of the texts of F4.
    Refused(JoinRefusal),
    /// Anything else (network, scope, rate limit).
    Failed(OnlineError),
}

/// What one tournament call answered. Opaque: the payload belongs to the
/// state machine, the front-end reads [`ArenaState`](super::ArenaState).
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaReply {
    pub(crate) epoch: u64,
    pub(crate) request: RequestId,
    pub(crate) at: Instant,
    pub(crate) kind: ReplyKind,
}

/// The answer itself.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReplyKind {
    /// `GET /api/tournament/{id}`.
    Info(Box<Result<ArenaInfo, OnlineError>>),
    /// `POST .../join`.
    Joined {
        /// Why it was sent.
        cause: JoinCause,
        /// What the server said.
        result: Result<(), JoinError>,
    },
    /// `POST .../withdraw`.
    Withdrawn(Result<(), OnlineError>),
    /// `GET .../results`.
    Results(Box<Result<ArenaResults, OnlineError>>),
    /// `POST /api/tournament`.
    Created(Box<Result<ArenaInfo, OnlineError>>),
    /// `POST /api/tournament/{id}`.
    Updated(Box<Result<ArenaInfo, OnlineError>>),
    /// `POST .../terminate`.
    Terminated(Result<(), OnlineError>),
}

/// An event of the Arena tournaments.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ArenaMessage {
    /// Follow the tournament of a link or a bare id (D3905).
    Open {
        /// What the user typed or pasted.
        text: String,
        /// When.
        at: Instant,
    },
    /// Stop following the tournament (the panel goes empty, D3922).
    Forget {
        /// When.
        at: Instant,
    },
    /// Join the tournament, with the password or entry code if there is one.
    Join {
        /// The code, when the user gave one.
        code: Option<ArenaCode>,
        /// When.
        at: Instant,
    },
    /// Pause: `withdraw` keeps the points and stops the pairings (D3913).
    Pause {
        /// When.
        at: Instant,
    },
    /// Come back from a pause.
    Resume {
        /// When.
        at: Instant,
    },
    /// Leave the tournament (before it starts it removes the player) and
    /// stop following it.
    Leave {
        /// When.
        at: Instant,
    },
    /// Ask the server now; ignored less than five seconds after the last
    /// manual refresh (D3930).
    Refresh {
        /// When.
        at: Instant,
    },
    /// Show another page of the standing (1 to 5, D3931).
    Page {
        /// The page.
        page: u32,
        /// When.
        at: Instant,
    },
    /// Berserk in the tournament game that is on (D3918).
    Berserk,
    /// The panel entered or left the layout: the polling follows it (D3930).
    PanelVisible {
        /// Whether it is in the layout now.
        open: bool,
        /// When.
        at: Instant,
    },
    /// Create a tournament from the form (D3940).
    Create {
        /// The form.
        draft: Box<ArenaDraft>,
        /// The clock of the PC, for the absolute start (D3943).
        now_ms: u64,
        /// When.
        at: Instant,
    },
    /// Save the tournament being edited (D3948).
    Save {
        /// The form.
        draft: Box<ArenaDraft>,
        /// The clock of the PC.
        now_ms: u64,
        /// When.
        at: Instant,
    },
    /// Terminate the tournament; `confirmed` is the answer to the question
    /// (D3949).
    Terminate {
        /// The user confirmed.
        confirmed: bool,
        /// When.
        at: Instant,
    },
    /// Close the "tournament created" box.
    DismissCreated,
    /// An answer of a call.
    Reply(ArenaReply),
    /// A timer ended (D3962).
    Timer {
        /// What waited.
        kind: ArenaTimer,
        /// The number of the timer; an older one is dropped.
        generation: u64,
        /// When.
        at: Instant,
    },
}

/// Why a tournament command was refused without touching the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaRefusal {
    /// The text is not a tournament link or id (D3905).
    BadRef,
    /// The link is of a Swiss tournament (D3900).
    Swiss,
    /// The link is of a game: "watch a game" takes it.
    GameLink,
    /// No tournament is being followed.
    NoArena,
    /// MyChess does not play this time control (F1, D3902).
    TimeControl,
    /// The variant is not played here (D3903).
    Variant,
    /// A team battle is never joined (D3900).
    TeamBattle,
    /// The tournament is over.
    Finished,
    /// The token cannot join or create tournaments (D3901).
    ScopeMissing,
    /// A game is on: finish it first.
    GameInProgress,
    /// The event stream is not up: the next game would not arrive (D1315).
    EventsNotReady,
    /// The local budget of `join` calls is spent (D3912).
    TooManyJoins,
    /// The form has problems (D3941).
    Form,
    /// The state of the tournament does not allow it.
    WrongState,
}

impl ArenaRefusal {
    /// The Fluent key (`arena-refused-*`).
    #[must_use]
    pub fn message_key(self) -> &'static str {
        match self {
            ArenaRefusal::BadRef => "arena-refused-bad-ref",
            ArenaRefusal::Swiss => "arena-refused-swiss",
            ArenaRefusal::GameLink => "arena-refused-game-link",
            ArenaRefusal::NoArena => "arena-refused-no-arena",
            ArenaRefusal::TimeControl => "arena-refused-time-control",
            ArenaRefusal::Variant => "arena-refused-variant",
            ArenaRefusal::TeamBattle => "arena-refused-team-battle",
            ArenaRefusal::Finished => "arena-refused-finished",
            ArenaRefusal::ScopeMissing => "arena-refused-scope-missing",
            ArenaRefusal::GameInProgress => "arena-refused-game-in-progress",
            ArenaRefusal::EventsNotReady => "arena-refused-events-not-ready",
            ArenaRefusal::TooManyJoins => "arena-refused-too-many-joins",
            ArenaRefusal::Form => "arena-refused-form",
            ArenaRefusal::WrongState => "arena-refused-wrong-state",
        }
    }
}

/// A remark of the tournaments for the status bar and the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaNotice {
    /// A command was refused.
    Refused(ArenaRefusal),
    /// The tournament was joined.
    Joined,
    /// The user is paused; the points are kept (D3913).
    Paused,
    /// The user left the tournament.
    Left,
    /// The server says the pause is not over; one more try is scheduled
    /// (D3913).
    PauseNotOver {
        /// Seconds still to wait, when the server said how many.
        secs: Option<u32>,
    },
    /// The password or entry code was wrong (the dialog opens again).
    WrongEntryCode,
    /// The entry conditions are not met: the verdicts are in the panel.
    Restrictions,
    /// The account is not allowed to join arenas.
    NotAllowed,
    /// Too many tournaments joined at once.
    TooManyJoins,
    /// The user was taken out for not playing the first move (F6).
    WithdrawnNoMove,
    /// The organizer changed the clock to one MyChess cannot play and the
    /// user was paused (D3902).
    PausedUnplayable,
    /// The registration for a pairing failed three times in a row (D3912).
    PairingStuck,
    /// The tournament was created.
    Created,
    /// The creation may or may not have happened: look at Lichess before
    /// trying again (D3947).
    CreateUncertain,
    /// The tournament was saved.
    Saved,
    /// The tournament was terminated.
    Terminated,
    /// Only the creator may edit or terminate it (a 303, D3908).
    NotTheCreator,
    /// The account may not join tournaments, although the scope is there
    /// (D3908).
    Forbidden,
    /// The tournament does not exist.
    NotFound,
    /// Anything else the server said.
    Error(OnlineError),
}

impl ArenaNotice {
    /// The Fluent key (`arena-notice-*`, `arena-refused-*` or
    /// `online-error-*`).
    #[must_use]
    pub fn message_key(&self) -> &'static str {
        match self {
            ArenaNotice::Refused(reason) => reason.message_key(),
            ArenaNotice::Joined => "arena-notice-joined",
            ArenaNotice::Paused => "arena-notice-paused",
            ArenaNotice::Left => "arena-notice-left",
            ArenaNotice::PauseNotOver { .. } => "arena-notice-pause-not-over",
            ArenaNotice::WrongEntryCode => "arena-notice-wrong-entry-code",
            ArenaNotice::Restrictions => "arena-notice-restrictions",
            ArenaNotice::NotAllowed => "arena-notice-not-allowed",
            ArenaNotice::TooManyJoins => "arena-notice-too-many-joins",
            ArenaNotice::WithdrawnNoMove => "arena-notice-withdrawn-no-move",
            ArenaNotice::PausedUnplayable => "arena-notice-paused-unplayable",
            ArenaNotice::PairingStuck => "arena-notice-pairing-stuck",
            ArenaNotice::Created => "arena-notice-created",
            ArenaNotice::CreateUncertain => "arena-notice-create-uncertain",
            ArenaNotice::Saved => "arena-notice-saved",
            ArenaNotice::Terminated => "arena-notice-terminated",
            ArenaNotice::NotTheCreator => "arena-notice-not-the-creator",
            ArenaNotice::Forbidden => "arena-notice-forbidden",
            ArenaNotice::NotFound => "arena-notice-not-found",
            ArenaNotice::Error(error) => error.message_key(),
        }
    }
}

/// A problem of the creation form, for the field it belongs to (D3941,
/// D3950).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaFormIssue {
    /// Something the local validation found.
    Local(SetupIssue),
    /// Something the server refused: the field name it used and its own
    /// message, kept as data (D3907).
    Server {
        /// The field of the server (`clockTime`, `global`...).
        field: String,
        /// What the server said.
        message: String,
    },
}

/// The field of the creation form a problem belongs to, so the window can
/// show it next to the right widget (D3941, D3950). The names of the server
/// (`clockTime`, `minutes`...) are mapped here, never in the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaField {
    /// The name of the tournament.
    Name,
    /// Time per player.
    Clock,
    /// Increment.
    Increment,
    /// Duration in minutes.
    Minutes,
    /// When it starts.
    Start,
    /// Rated or casual.
    Rated,
    /// Description.
    Description,
    /// Password.
    Password,
    /// Minimum rating.
    MinRating,
    /// Maximum rating.
    MaxRating,
    /// Minimum rated games.
    MinRatedGames,
    /// Minimum age of the account.
    AccountAge,
    /// The allow list.
    AllowList,
    /// Something the form as a whole owns, or a field this version does not
    /// know: it is shown at the end.
    Other,
}

/// The field a name of the server belongs to; `Other` for anything else
/// (`global` and whatever a later version of the API adds).
fn field_of_name(name: &str) -> ArenaField {
    match name {
        "name" => ArenaField::Name,
        "clockTime" => ArenaField::Clock,
        "clockIncrement" => ArenaField::Increment,
        "minutes" => ArenaField::Minutes,
        "waitMinutes" | "startDate" => ArenaField::Start,
        "rated" => ArenaField::Rated,
        "description" => ArenaField::Description,
        "password" => ArenaField::Password,
        "conditions.minRating.rating" | "minRating" => ArenaField::MinRating,
        "conditions.maxRating.rating" | "maxRating" => ArenaField::MaxRating,
        "conditions.nbRatedGame.nb" | "nbRatedGame" => ArenaField::MinRatedGames,
        "conditions.accountAge" | "accountAge" => ArenaField::AccountAge,
        "conditions.allowList" | "allowList" => ArenaField::AllowList,
        _ => ArenaField::Other,
    }
}

impl ArenaFormIssue {
    /// The field the problem belongs to.
    #[must_use]
    pub fn field(&self) -> ArenaField {
        match self {
            ArenaFormIssue::Local(issue) => match issue {
                SetupIssue::NameLength | SetupIssue::NameHasLichess => ArenaField::Name,
                SetupIssue::ClockZero => ArenaField::Clock,
                SetupIssue::DurationTooShortForClock | SetupIssue::DurationTooLongForClock => {
                    ArenaField::Minutes
                }
                SetupIssue::RatedNeedsSlowerClock => ArenaField::Rated,
                SetupIssue::StartInPast | SetupIssue::StartTooFar => ArenaField::Start,
                SetupIssue::RatingRangeInverted => ArenaField::MinRating,
                SetupIssue::AllowListName(_) => ArenaField::AllowList,
                SetupIssue::DescriptionTooLong => ArenaField::Description,
                SetupIssue::PasswordTooLong => ArenaField::Password,
                SetupIssue::ValueNotAllowed(name) => field_of_name(name),
                _ => ArenaField::Other,
            },
            ArenaFormIssue::Server { field, .. } => field_of_name(field),
        }
    }

    /// The Fluent key of a problem the local validation found; `None` for
    /// one the server sent, whose own text is shown instead
    /// ([`ArenaFormIssue::server_message`]).
    #[must_use]
    pub fn message_key(&self) -> Option<&'static str> {
        let ArenaFormIssue::Local(issue) = self else {
            return None;
        };
        Some(match issue {
            SetupIssue::NameLength => "arena-issue-name-length",
            SetupIssue::NameHasLichess => "arena-issue-name-lichess",
            SetupIssue::ClockZero => "arena-issue-clock-zero",
            SetupIssue::DurationTooShortForClock => "arena-issue-duration-short",
            SetupIssue::DurationTooLongForClock => "arena-issue-duration-long",
            SetupIssue::RatedNeedsSlowerClock => "arena-issue-rated-clock",
            SetupIssue::StartInPast => "arena-issue-start-past",
            SetupIssue::StartTooFar => "arena-issue-start-far",
            SetupIssue::RatingRangeInverted => "arena-issue-rating-range",
            SetupIssue::AllowListName(_) => "arena-issue-allow-name",
            SetupIssue::DescriptionTooLong => "arena-issue-description-long",
            SetupIssue::PasswordTooLong => "arena-issue-password-long",
            SetupIssue::ValueNotAllowed(_) => "arena-issue-value",
            // A problem a later version of `mychess-online` adds still has
            // to say something.
            _ => "arena-refused-form",
        })
    }

    /// The line of the allow list the problem is about, counted from 1.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        match self {
            ArenaFormIssue::Local(SetupIssue::AllowListName(i)) => Some(i.saturating_add(1)),
            _ => None,
        }
    }

    /// What the server said, for a problem it sent.
    #[must_use]
    pub fn server_message(&self) -> Option<&str> {
        match self {
            ArenaFormIssue::Server { message, .. } => Some(message.as_str()),
            ArenaFormIssue::Local(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_code_never_shows_its_text() {
        let code = ArenaCode::new("hunter2").expect("a valid code");
        let shown = format!("{code:?}");
        assert!(!shown.contains("hunter2"), "{shown}");
        let copy = code.duplicate();
        assert_eq!(code, copy);
        let message = ArenaMessage::Join {
            code: Some(code),
            at: Instant::now(),
        };
        let shown = format!("{message:?}");
        assert!(!shown.contains("hunter2"), "{shown}");
    }

    #[test]
    fn a_code_that_could_not_be_one_is_refused() {
        assert!(ArenaCode::new("").is_none());
        assert!(ArenaCode::new("a\nb").is_none());
        assert!(ArenaCode::new(&"x".repeat(101)).is_none());
        assert!(ArenaCode::new(&"x".repeat(100)).is_some());
    }

    #[test]
    fn every_notice_and_refusal_has_its_own_key() {
        let notices = [
            ArenaNotice::Joined,
            ArenaNotice::Paused,
            ArenaNotice::Left,
            ArenaNotice::PauseNotOver { secs: None },
            ArenaNotice::WrongEntryCode,
            ArenaNotice::Restrictions,
            ArenaNotice::NotAllowed,
            ArenaNotice::TooManyJoins,
            ArenaNotice::WithdrawnNoMove,
            ArenaNotice::PausedUnplayable,
            ArenaNotice::PairingStuck,
            ArenaNotice::Created,
            ArenaNotice::CreateUncertain,
            ArenaNotice::Saved,
            ArenaNotice::Terminated,
            ArenaNotice::NotTheCreator,
            ArenaNotice::Forbidden,
            ArenaNotice::NotFound,
        ];
        let mut keys: Vec<&str> = notices.iter().map(ArenaNotice::message_key).collect();
        keys.sort_unstable();
        let count = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), count, "two notices share a key");
        let refusals = [
            ArenaRefusal::BadRef,
            ArenaRefusal::Swiss,
            ArenaRefusal::GameLink,
            ArenaRefusal::NoArena,
            ArenaRefusal::TimeControl,
            ArenaRefusal::Variant,
            ArenaRefusal::TeamBattle,
            ArenaRefusal::Finished,
            ArenaRefusal::ScopeMissing,
            ArenaRefusal::GameInProgress,
            ArenaRefusal::EventsNotReady,
            ArenaRefusal::TooManyJoins,
            ArenaRefusal::Form,
            ArenaRefusal::WrongState,
        ];
        let mut keys: Vec<&str> = refusals.iter().map(|r| r.message_key()).collect();
        keys.sort_unstable();
        let count = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), count, "two refusals share a key");
    }
}
