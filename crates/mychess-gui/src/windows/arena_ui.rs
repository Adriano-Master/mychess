//! The visual state of the Arena tournaments of Lichess and the events of
//! their panel and small windows (spec m8-13, phase c, D3965-D3968, D3976).
//!
//! The application owns the tournament (`mychess_app::online::arena`); what
//! is here is what the screen needs: the inner tab of the panel, the two
//! small windows (open, password) and the confirmations. [`ArenaUi::update`]
//! never blocks and never touches the network: it returns the messages to
//! send in an [`Outcome`]. The clipboard and the quit are the shell's
//! business (`shell/arena_glue.rs`).
//!
//! **The password** is typed into a [`Secret`] (redacted in `Debug`) and
//! handed to the application inside an `ArenaCode`, which is wiped when it
//! drops (D3964); the field is emptied on submit.

use std::time::Instant;

use mychess_app::online::{
    ArenaCode, ArenaDraft, ArenaMessage, ArenaNotice, ArenaPhase, ArenaRefusal, DraftStart,
    OnlineMessage, OnlineNotice,
};
use mychess_app::{AppState, Message as AppMessage, PrefChange, PrefsMessage};

use crate::windows::dialog_ui::Outcome;
use crate::windows::online_ui::Secret;

/// Id of the field of the tournament link.
pub const ARENA_OPEN_FIELD_ID: &str = "arena-open-field";
/// Id of the field of the password.
pub const ARENA_CODE_FIELD_ID: &str = "arena-code-field";
/// Id of the name field of the creation form.
pub const ARENA_NAME_FIELD_ID: &str = "arena-name-field";
/// Id of the field of the absolute start.
pub const ARENA_START_FIELD_ID: &str = "arena-start-field";

/// Longest name taken (the server allows 30; a little more is kept so the
/// problem is shown instead of the typing being swallowed).
const MAX_NAME_CHARS: usize = 60;
/// Longest description taken.
const MAX_DESCRIPTION_CHARS: usize = 1200;
/// Longest allow list taken.
const MAX_ALLOW_CHARS: usize = 4000;
/// Longest text of the absolute start.
const MAX_START_CHARS: usize = 20;
/// The presets of the clock, in seconds and increment (spec 3.10(2)).
pub const ARENA_PRESETS: [(u32, u8); 6] =
    [(600, 0), (360, 3), (300, 5), (480, 0), (900, 10), (1800, 0)];

/// The longest text taken for a tournament link.
const MAX_LINK_CHARS: usize = 200;

/// The inner tab of the panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ArenaTab {
    /// The description of the tournament.
    #[default]
    Info,
    /// The standing.
    Standing,
    /// The games of the leaders.
    Games,
}

/// The small window that is open, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaDialog {
    /// "Open a tournament": a link or an id.
    Open,
    /// "Password or entry code".
    Password,
    /// "Create an Arena tournament" or "Edit the tournament" (D3940).
    Create,
    /// "Tournament created": the link and what to do with it (D3947).
    Created,
}

/// The questions the tournament asks before it acts (D3949, D3922).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaConfirm {
    /// "End the tournament for every player?"
    Terminate,
    /// "A tournament game is on: quit anyway?"
    Quit,
}

/// What is on top, for the dialog layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaActive {
    /// The window of the link.
    Open,
    /// The window of the password.
    Password,
    /// A confirmation.
    Confirm,
    /// The creation (or edition) form.
    Create,
    /// The box of the tournament just created.
    Created,
}

/// A field of the creation form changed (spec 3.10, D3940-D3952). Every
/// numeric field carries a value of the lists the server takes: the window
/// offers choices, never a free number.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ArenaFormMessage {
    /// The name.
    Name(String),
    /// Time per player, in seconds.
    Clock(u32),
    /// Increment, in seconds.
    Increment(u8),
    /// Duration, in minutes.
    Minutes(u16),
    /// A preset of clock and increment.
    Preset(u32, u8),
    /// `true`: an absolute start instead of a wait.
    StartAt(bool),
    /// The wait before the start, in minutes.
    Wait(u8),
    /// The text of the absolute start (`YYYY-MM-DD HH:MM`).
    StartText(String),
    /// Rated.
    Rated(bool),
    /// Chess960 instead of standard.
    Chess960(bool),
    /// Berserk allowed.
    Berserkable(bool),
    /// Streaks are worth four points.
    Streakable(bool),
    /// Chat enabled.
    Chat(bool),
    /// The description.
    Description(String),
    /// The password (redacted).
    Password(Secret),
    /// Minimum rating of the entry conditions.
    MinRating(Option<u16>),
    /// Maximum rating.
    MaxRating(Option<u16>),
    /// Minimum number of rated games.
    MinRatedGames(Option<u16>),
    /// Minimum age of the account, in days.
    AccountAge(Option<u16>),
    /// The allow list.
    AllowList(String),
    /// Join the tournament as soon as it is created.
    JoinOnCreate(bool),
    /// Fold or unfold the entry conditions.
    Advanced(bool),
}

/// An event of the panel and the windows of the tournament.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ArenaUiMessage {
    /// Opens the window of the link.
    OpenDialog,
    /// Closes the window on top.
    Close,
    /// The link field changed.
    Input(String),
    /// The password field changed.
    Code(Secret),
    /// Enter or the main button of the open window.
    Submit,
    /// An inner tab.
    Tab(ArenaTab),
    /// The Join button (asks for the password first when the tournament is
    /// private).
    Join,
    /// Pause (after the start).
    Pause,
    /// Come back from a pause.
    Resume,
    /// Leave the tournament.
    Leave,
    /// Stop following the tournament.
    Forget,
    /// Ask the server now.
    Refresh,
    /// Another page of the standing.
    Page(u32),
    /// Watch a game of the tournament.
    Watch(String),
    /// Berserk in the game that is on.
    Berserk,
    /// The "End tournament" button: asks first.
    AskTerminate,
    /// The answer of a confirmation.
    Confirm(bool),
    /// Authorize the tournament scope again (PKCE with the four scopes).
    Reauthorize,
    /// The box of the scope in the connection window.
    ScopeBox(bool),
    /// Copies the link of the tournament.
    CopyLink,
    /// A tick of the clock (the wait counter moves).
    Tick(Instant),
    /// Opens the form that creates a tournament (D3940).
    CreateDialog {
        /// The clock of the PC, in milliseconds since the Unix epoch: the
        /// preview and the absolute start need it and no view reads a clock
        /// (D3943).
        now_ms: u64,
    },
    /// Opens the same form filled with the tournament being followed (D3948).
    EditDialog {
        /// The clock of the PC, in milliseconds since the Unix epoch.
        now_ms: u64,
    },
    /// A field of the form changed.
    Form(ArenaFormMessage),
    /// "Create tournament" or "Save".
    FormSubmit {
        /// The clock of the PC, in milliseconds since the Unix epoch.
        now_ms: u64,
    },
    /// Closes the box of the tournament just created.
    DismissCreated,
    /// "Open in the panel": shows the panel of the tournament just created
    /// (the application is already following it, D3947).
    ShowCreated,
}

/// The visual state of the tournaments.
#[derive(Debug)]
pub struct ArenaUi {
    /// The inner tab of the panel.
    pub tab: ArenaTab,
    /// The small window open, if any.
    pub dialog: Option<ArenaDialog>,
    /// The question waiting for an answer.
    pub confirm: Option<ArenaConfirm>,
    /// The link typed.
    pub input: String,
    /// The password typed (redacted in `Debug`).
    pub code: Secret,
    /// The link was sent and the application did not take it: its remark
    /// is shown in the window.
    pub submitted: bool,
    /// The instant of the last event (views never read the clock).
    pub now: Instant,
    /// The form of the tournament being created or edited (D3940).
    pub draft: ArenaDraft,
    /// The form edits the tournament being followed instead of creating a
    /// new one (D3948).
    pub editing: bool,
    /// The entry conditions are unfolded.
    pub advanced: bool,
    /// The password typed in the form (redacted in `Debug`).
    pub create_code: Secret,
    /// The clock of the PC of the last event, in milliseconds since the Unix
    /// epoch: the preview of the form reads this, never the clock (D3943).
    pub now_ms: u64,
    /// The form was sent and the answer has not arrived: a tournament saved
    /// closes the window, a refusal keeps it with the problems.
    pub sent_form: bool,
}

impl Default for ArenaUi {
    fn default() -> ArenaUi {
        ArenaUi {
            tab: ArenaTab::Info,
            dialog: None,
            confirm: None,
            input: String::new(),
            code: Secret::default(),
            submitted: false,
            now: Instant::now(),
            draft: ArenaDraft::default(),
            editing: false,
            advanced: false,
            create_code: Secret::default(),
            now_ms: 0,
            sent_form: false,
        }
    }
}

fn arena(message: ArenaMessage) -> AppMessage {
    AppMessage::Online(OnlineMessage::Arena(message))
}

impl ArenaUi {
    /// What is on top for the dialog layer.
    pub fn active(&self) -> Option<ArenaActive> {
        if self.confirm.is_some() {
            return Some(ArenaActive::Confirm);
        }
        self.dialog.map(|dialog| match dialog {
            ArenaDialog::Open => ArenaActive::Open,
            ArenaDialog::Password => ArenaActive::Password,
            ArenaDialog::Create => ArenaActive::Create,
            ArenaDialog::Created => ArenaActive::Created,
        })
    }

    /// The widget to focus when a window has just opened.
    pub fn focus_of(active: ArenaActive) -> Option<&'static str> {
        match active {
            ArenaActive::Open => Some(ARENA_OPEN_FIELD_ID),
            ArenaActive::Password => Some(ARENA_CODE_FIELD_ID),
            ArenaActive::Create => Some(ARENA_NAME_FIELD_ID),
            ArenaActive::Confirm | ArenaActive::Created => None,
        }
    }

    /// Opens the window of the link (a fresh field).
    pub fn open_dialog(&mut self) {
        self.input.clear();
        self.submitted = false;
        self.dialog = Some(ArenaDialog::Open);
    }

    /// Asks the password again (the application said it was wrong).
    pub fn ask_code(&mut self) {
        self.code.clear();
        self.dialog = Some(ArenaDialog::Password);
    }

    /// The panel took the tournament: the window of the link is done.
    pub fn tournament_shown(&mut self) {
        if self.dialog == Some(ArenaDialog::Open) {
            self.dialog = None;
            self.input.clear();
            self.submitted = false;
        }
    }

    /// Brings the visual state up to date with the application: a question
    /// that no longer makes sense closes.
    pub fn sync(&mut self, app: &AppState) {
        if self.confirm == Some(ArenaConfirm::Terminate) && !app.arena().phase.is_following() {
            self.confirm = None;
        }
        if self.confirm == Some(ArenaConfirm::Quit) && !app.online.phase.is_live() {
            self.confirm = None;
        }
        if self.dialog == Some(ArenaDialog::Password) && !app.arena().phase.is_following() {
            self.close_password();
        }
        // The creation answered: the form gives way to the box with the
        // link (D3947). Closing that box is what clears `created`.
        if app.arena().created.is_some() {
            if self.dialog == Some(ArenaDialog::Create) {
                self.close_form();
            }
            self.dialog = Some(ArenaDialog::Created);
        } else if self.dialog == Some(ArenaDialog::Created) {
            self.dialog = None;
        }
        // A tournament saved closes the window; a refusal keeps it open with
        // the problems of the fields (D3948).
        if self.sent_form && !app.arena().busy_form {
            self.sent_form = false;
            let saved = matches!(
                app.online.notice.as_ref(),
                Some(OnlineNotice::Arena(ArenaNotice::Saved))
            );
            if self.editing && saved && app.arena().form_issues.is_empty() {
                self.close_form();
                self.dialog = None;
            }
        }
    }

    /// Forgets the form and its password.
    fn close_form(&mut self) {
        self.create_code.clear();
        self.draft.password = None;
        self.editing = false;
        self.advanced = false;
        self.sent_form = false;
    }

    /// Closes the box of the tournament just created.
    fn close_created(&mut self) {
        if self.dialog == Some(ArenaDialog::Created) {
            self.dialog = None;
        }
    }

    fn close_password(&mut self) {
        self.code.clear();
        if self.dialog == Some(ArenaDialog::Password) {
            self.dialog = None;
        }
    }

    /// The remark of the application about the last tournament command that
    /// the open window should show, when it is a failure.
    pub fn failure(&self, app: &AppState) -> Option<&'static str> {
        if !self.submitted {
            return None;
        }
        match app.online.notice.as_ref()? {
            OnlineNotice::Arena(notice) if is_failure(notice) => Some(notice.message_key()),
            _ => None,
        }
    }

    /// Opens the creation form, filled from the preferences (D3970). The
    /// password of a form is never kept from one to the next.
    pub fn open_create(&mut self, app: &AppState, now_ms: u64) {
        self.draft = ArenaDraft::from_prefs(&app.prefs.online);
        self.editing = false;
        self.advanced = false;
        self.create_code.clear();
        self.now_ms = now_ms;
        self.dialog = Some(ArenaDialog::Create);
    }

    /// Opens the same form filled with the tournament being followed; does
    /// nothing when there is none (D3948).
    pub fn open_edit(&mut self, app: &AppState, now_ms: u64) {
        let Some(draft) = app.arena().edit_draft() else {
            return;
        };
        self.draft = draft;
        self.editing = true;
        self.advanced = false;
        self.create_code.clear();
        self.now_ms = now_ms;
        self.dialog = Some(ArenaDialog::Create);
    }

    /// The form as the application will send it: an edit does not send the
    /// fields the tournament froze, so they are not the user's problem
    /// (D3948).
    #[must_use]
    pub fn effective_draft(&self, app: &AppState) -> ArenaDraft {
        if self.editing {
            app.arena().draft_for_edit(&self.draft)
        } else {
            self.draft.clone()
        }
    }

    /// Whether the form has no problem the application would refuse, with
    /// the clock of the last event (the view never reads a clock).
    #[must_use]
    pub fn form_is_valid(&self, app: &AppState) -> bool {
        self.effective_draft(app).to_setup(self.now_ms).is_ok()
    }

    /// The problems of the form as the local validation sees them.
    #[must_use]
    pub fn form_issues(&self, app: &AppState) -> Vec<mychess_app::online::ArenaFormIssue> {
        self.effective_draft(app)
            .to_setup(self.now_ms)
            .err()
            .unwrap_or_default()
    }

    fn form(&mut self, message: ArenaFormMessage) -> Outcome {
        let draft = &mut self.draft;
        match message {
            ArenaFormMessage::Name(text) => {
                draft.name = text.chars().take(MAX_NAME_CHARS).collect();
            }
            ArenaFormMessage::Clock(secs) => draft.clock_secs = secs,
            ArenaFormMessage::Increment(secs) => draft.increment_secs = secs,
            ArenaFormMessage::Minutes(minutes) => draft.minutes = minutes,
            ArenaFormMessage::Preset(secs, increment) => {
                draft.clock_secs = secs;
                draft.increment_secs = increment;
            }
            ArenaFormMessage::StartAt(at) => {
                draft.start = if at {
                    DraftStart::At {
                        text: mychess_app::online::format_utc_minute(
                            self.now_ms.saturating_add(60 * 60 * 1000),
                        ),
                    }
                } else {
                    DraftStart::default()
                };
            }
            ArenaFormMessage::Wait(minutes) => draft.start = DraftStart::In { minutes },
            ArenaFormMessage::StartText(text) => {
                draft.start = DraftStart::At {
                    text: text.chars().take(MAX_START_CHARS).collect(),
                };
            }
            ArenaFormMessage::Rated(on) => draft.rated = on,
            ArenaFormMessage::Chess960(on) => draft.chess960 = on,
            ArenaFormMessage::Berserkable(on) => draft.berserkable = on,
            ArenaFormMessage::Streakable(on) => draft.streakable = on,
            ArenaFormMessage::Chat(on) => draft.has_chat = on,
            ArenaFormMessage::Description(text) => {
                draft.description = text.chars().take(MAX_DESCRIPTION_CHARS).collect();
            }
            ArenaFormMessage::Password(secret) => {
                // The draft holds the code only to send it; `ArenaCode` is
                // redacted in `Debug` and wiped when it drops (D3964).
                draft.password = ArenaCode::new(secret.expose().trim());
                self.create_code = secret;
            }
            ArenaFormMessage::MinRating(rating) => draft.min_rating = rating,
            ArenaFormMessage::MaxRating(rating) => draft.max_rating = rating,
            ArenaFormMessage::MinRatedGames(games) => draft.min_rated_games = games,
            ArenaFormMessage::AccountAge(days) => draft.account_age_days = days,
            ArenaFormMessage::AllowList(text) => {
                draft.allow_list = text.chars().take(MAX_ALLOW_CHARS).collect();
            }
            ArenaFormMessage::JoinOnCreate(on) => draft.join_on_create = on,
            ArenaFormMessage::Advanced(on) => self.advanced = on,
        }
        Outcome::default()
    }

    /// "Create tournament" or "Save": the form travels to the application,
    /// which is the one that calls the server (D3947).
    fn form_submit(&mut self, app: &AppState, now_ms: u64) -> Outcome {
        self.now_ms = now_ms;
        if app.arena().busy_form || self.effective_draft(app).to_setup(now_ms).is_err() {
            return Outcome::default();
        }
        let draft = Box::new(self.draft.clone());
        let at = Instant::now();
        self.sent_form = true;
        let message = if self.editing {
            ArenaMessage::Save { draft, now_ms, at }
        } else {
            ArenaMessage::Create { draft, now_ms, at }
        };
        Outcome::send(arena(message))
    }

    fn join(&mut self, app: &AppState) -> Outcome {
        let private = app.arena().view().is_some_and(|v| v.header.private);
        if private {
            self.ask_code();
            return Outcome {
                focus: Self::focus_of(ArenaActive::Password),
                ..Outcome::default()
            };
        }
        Outcome::send(arena(ArenaMessage::Join {
            code: None,
            at: Instant::now(),
        }))
    }

    fn submit(&mut self) -> Outcome {
        match self.dialog {
            Some(ArenaDialog::Open) => {
                let text = self.input.trim();
                if text.is_empty() {
                    return Outcome::default();
                }
                self.submitted = true;
                Outcome::send(arena(ArenaMessage::Open {
                    text: text.to_owned(),
                    at: Instant::now(),
                }))
            }
            Some(ArenaDialog::Password) => {
                let code = ArenaCode::new(self.code.expose().trim());
                self.close_password();
                Outcome::send(arena(ArenaMessage::Join {
                    code,
                    at: Instant::now(),
                }))
            }
            // The form and the box of the created tournament have their own
            // buttons.
            Some(ArenaDialog::Create | ArenaDialog::Created) | None => Outcome::default(),
        }
    }

    fn answer(&mut self, yes: bool) -> Outcome {
        let Some(kind) = self.confirm.take() else {
            return Outcome::default();
        };
        if !yes {
            return Outcome::default();
        }
        match kind {
            ArenaConfirm::Terminate => Outcome::send(arena(ArenaMessage::Terminate {
                confirmed: true,
                at: Instant::now(),
            })),
            // The shell quits.
            ArenaConfirm::Quit => Outcome::default(),
        }
    }

    /// Applies an event. The clipboard, the reauthorization and the quit
    /// are the shell's: it never forwards those here.
    pub fn update(&mut self, message: ArenaUiMessage, app: &AppState) -> Outcome {
        let at = Instant::now();
        match message {
            ArenaUiMessage::OpenDialog => {
                self.open_dialog();
                Outcome {
                    focus: Self::focus_of(ArenaActive::Open),
                    ..Outcome::default()
                }
            }
            ArenaUiMessage::Close => {
                self.dialog = None;
                self.code.clear();
                self.submitted = false;
                // Cancel also forgets the form and its password (D3964).
                self.close_form();
                Outcome::default()
            }
            ArenaUiMessage::Input(text) => {
                self.input = text.chars().take(MAX_LINK_CHARS).collect();
                self.submitted = false;
                Outcome::default()
            }
            ArenaUiMessage::Code(secret) => {
                self.code = secret;
                Outcome::default()
            }
            ArenaUiMessage::Submit => self.submit(),
            ArenaUiMessage::Tab(tab) => {
                self.tab = tab;
                Outcome::default()
            }
            ArenaUiMessage::Join => self.join(app),
            ArenaUiMessage::Pause => Outcome::send(arena(ArenaMessage::Pause { at })),
            ArenaUiMessage::Resume => Outcome::send(arena(ArenaMessage::Resume { at })),
            ArenaUiMessage::Leave => Outcome::send(arena(ArenaMessage::Leave { at })),
            ArenaUiMessage::Forget => Outcome::send(arena(ArenaMessage::Forget { at })),
            ArenaUiMessage::Refresh => Outcome::send(arena(ArenaMessage::Refresh { at })),
            ArenaUiMessage::Page(page) => Outcome::send(arena(ArenaMessage::Page { page, at })),
            ArenaUiMessage::Watch(id) => {
                Outcome::send(AppMessage::Online(OnlineMessage::Watch(id)))
            }
            ArenaUiMessage::Berserk => Outcome::send(arena(ArenaMessage::Berserk)),
            ArenaUiMessage::AskTerminate => {
                self.confirm = Some(ArenaConfirm::Terminate);
                Outcome::default()
            }
            ArenaUiMessage::Confirm(yes) => self.answer(yes),
            ArenaUiMessage::ScopeBox(on) => {
                let mut prefs = app.prefs.online.as_ref().clone();
                if prefs.arena_tournament_scope == on {
                    return Outcome::default();
                }
                prefs.arena_tournament_scope = on;
                Outcome::send(AppMessage::Prefs(PrefsMessage::Set(PrefChange::Online(
                    Box::new(prefs),
                ))))
            }
            // The shell handles these (clipboard, sign-in).
            ArenaUiMessage::Tick(now) => {
                self.now = now;
                Outcome::default()
            }
            ArenaUiMessage::CreateDialog { now_ms } => {
                self.open_create(app, now_ms);
                Outcome {
                    focus: Self::focus_of(ArenaActive::Create),
                    ..Outcome::default()
                }
            }
            ArenaUiMessage::EditDialog { now_ms } => {
                self.open_edit(app, now_ms);
                Outcome {
                    focus: self
                        .dialog
                        .is_some()
                        .then(|| Self::focus_of(ArenaActive::Create))
                        .flatten(),
                    ..Outcome::default()
                }
            }
            ArenaUiMessage::Form(message) => self.form(message),
            ArenaUiMessage::FormSubmit { now_ms } => self.form_submit(app, now_ms),
            ArenaUiMessage::DismissCreated => {
                self.close_created();
                Outcome::send(arena(ArenaMessage::DismissCreated))
            }
            // The shell shows the panel and then closes the box.
            ArenaUiMessage::ShowCreated
            | ArenaUiMessage::Reauthorize
            | ArenaUiMessage::CopyLink => Outcome::default(),
        }
    }

    /// Escape in the window on top.
    pub fn escape(&mut self, active: ArenaActive) -> Outcome {
        match active {
            // Esc is "No".
            ArenaActive::Confirm => self.answer(false),
            ArenaActive::Open | ArenaActive::Password => {
                self.dialog = None;
                self.code.clear();
                self.submitted = false;
                Outcome::default()
            }
            ArenaActive::Create => {
                self.close_form();
                self.dialog = None;
                Outcome::default()
            }
            ArenaActive::Created => {
                self.close_created();
                Outcome::send(arena(ArenaMessage::DismissCreated))
            }
        }
    }

    /// Enter in the window on top (unless a text field used it).
    pub fn enter(&mut self, active: ArenaActive, app: &AppState) -> Outcome {
        match active {
            // Ending the tournament and quitting are deliberate: the safe
            // answer is the default (D1478).
            ArenaActive::Confirm => self.answer(false),
            ArenaActive::Open | ArenaActive::Password => self.submit(),
            // Creating is deliberate and the form is long: Enter sends it
            // only when every field is right (D3947).
            ArenaActive::Create => {
                let now_ms = self.now_ms;
                self.form_submit(app, now_ms)
            }
            ArenaActive::Created => {
                self.close_created();
                Outcome::send(arena(ArenaMessage::DismissCreated))
            }
        }
    }
}

/// Whether the remark is a failure the open window should show.
pub fn is_failure(notice: &ArenaNotice) -> bool {
    matches!(
        notice,
        ArenaNotice::Refused(_)
            | ArenaNotice::WrongEntryCode
            | ArenaNotice::Restrictions
            | ArenaNotice::NotAllowed
            | ArenaNotice::TooManyJoins
            | ArenaNotice::Forbidden
            | ArenaNotice::NotFound
            | ArenaNotice::Error(_)
    )
}

/// The refusals that the panel explains next to a disabled "Join" button.
pub fn join_note(refusal: ArenaRefusal) -> Option<&'static str> {
    match refusal {
        ArenaRefusal::GameInProgress
        | ArenaRefusal::EventsNotReady
        | ArenaRefusal::Finished
        | ArenaRefusal::TooManyJoins => Some(refusal.message_key()),
        _ => None,
    }
}

/// Whether the panel should be offered the "Authorize tournaments" button:
/// connected and the token lacks the scope.
pub fn needs_reauthorization(app: &AppState) -> bool {
    app.online.phase.is_connected()
        && app
            .online
            .account
            .as_ref()
            .is_some_and(|a| !a.can_tournament)
}

/// Whether the tournament is being followed and the user may be paired.
pub fn is_engaged(app: &AppState) -> bool {
    matches!(app.arena().phase, ArenaPhase::Active(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_never_shows_in_debug() {
        let ui = ArenaUi {
            code: Secret::new("hunter2"),
            ..Default::default()
        };
        assert!(!format!("{ui:?}").contains("hunter2"));
        assert!(!format!("{:?}", ArenaUiMessage::Code(Secret::new("hunter2"))).contains("hunter2"));
    }

    #[test]
    fn confirmations_answer_no_to_escape_and_enter() {
        let mut ui = ArenaUi {
            confirm: Some(ArenaConfirm::Terminate),
            ..Default::default()
        };
        let out = ui.escape(ArenaActive::Confirm);
        assert!(out.messages.is_empty(), "escape: {:?}", out.messages);
        assert!(ui.confirm.is_none(), "escape kept the confirmation open");
        ui.confirm = Some(ArenaConfirm::Terminate);
        let out = ui.enter(ArenaActive::Confirm, &AppState::default());
        assert!(out.messages.is_empty(), "enter: {:?}", out.messages);
        assert!(ui.confirm.is_none(), "enter kept the confirmation open");
    }
}
