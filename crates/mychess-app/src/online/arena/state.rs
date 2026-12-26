//! The state machine of the Arena tournament being followed (spec m8-13,
//! section 7.2, D3910-D3924, D3930-D3934).
//!
//! [`ArenaState::apply`] is pure: it takes one [`ArenaMessage`], the little
//! it must know of the session ([`ArenaCtx`]) and says what the program has
//! to do ([`ArenaOut`]). It never reads the clock (the instant comes in the
//! message), never calls the network and never panics on what the server
//! said.

use std::time::{Duration, Instant};

use mychess_online::models::{
    ArenaClock, ArenaId, ArenaInfo, ArenaResult, ArenaResults, ArenaStatus, JoinRefusal,
    parse_arena_ref,
};
use mychess_online::models::{ArenaRef, Verdict};
use mychess_online::{ArenaSetup, JoinParams};

use super::commands::{ArenaCommand, Shared};
use super::draft::{ArenaDraft, DraftStart};
use super::message::{
    ArenaCode, ArenaFormIssue, ArenaMessage, ArenaNotice, ArenaRefusal, ArenaReply, ArenaTimer,
    JoinCause, JoinError, ReplyKind,
};
use super::pairing::{self, JoinBudget, Situation};
use crate::error::RequestId;
use crate::online::OnlineError;

/// How many rows of the final result are asked for (D3924).
const RESULT_ROWS: u32 = 100;

/// Highest page of the standing the panel walks to (D3931).
pub const MAX_PAGE: u32 = 5;

/// What the user is doing inside a tournament he joined (section 7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaActivity {
    /// Joined; the tournament has not started.
    Registered,
    /// Between games, waiting for a pairing since `since` (D3914).
    Waiting {
        /// When the wait began (the end of the last game or the join).
        since: Instant,
    },
    /// Playing a game of the tournament.
    InGame {
        /// The game.
        game_id: String,
    },
}

/// Where the tournament being followed is (section 7.2).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArenaPhase {
    /// No tournament is followed.
    Idle,
    /// The first `GET` is in flight.
    Loading,
    /// Loaded; the user is not in it.
    Viewing,
    /// A `join` is in flight.
    Joining,
    /// Joined and not paused.
    Active(ArenaActivity),
    /// Joined and paused (`withdraw` after the start).
    Paused,
    /// Over; the final results are loaded.
    Ended,
}

impl ArenaPhase {
    /// Whether a tournament is being followed at all.
    #[must_use]
    pub fn is_following(&self) -> bool {
        !matches!(self, ArenaPhase::Idle)
    }

    /// Whether the user is in the tournament and able to be paired (D3919).
    #[must_use]
    pub fn is_active(&self) -> bool {
        matches!(self, ArenaPhase::Active(_))
    }

    /// Whether the user is in the tournament, paused or not.
    #[must_use]
    pub fn is_entered(&self) -> bool {
        matches!(self, ArenaPhase::Active(_) | ArenaPhase::Paused)
    }
}

/// What the machine needs to know of the online session.
///
/// The ids are owned: the machine lives inside the session, so borrowing
/// them from it would forbid changing it while the context is alive.
#[derive(Debug, Clone)]
pub struct ArenaCtx<'a> {
    /// The server.
    pub base_url: &'a str,
    /// An account is connected.
    pub connected: bool,
    /// The token may join and create tournaments (D3901).
    pub can_tournament: bool,
    /// The event stream is up: without it the next game would not arrive
    /// (D1315).
    pub link_up: bool,
    /// The event stream is being reopened: the timers wait (D3923).
    pub reconnecting: bool,
    /// A game of the user is on.
    pub game_live: bool,
    /// The tournament of the game that is on, when it has one.
    pub game_tournament: Option<String>,
    /// The game that is on.
    pub game_id: Option<String>,
    /// The id (lower case) of the account connected. The description of a
    /// tournament only carries `myUsername` when the server feels like it
    /// (a finished tournament may come without it), and the line of the
    /// user still has to be marked (D3931).
    pub account_id: Option<String>,
}

/// What the program must do after a tournament message.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) enum ArenaOut {
    /// Run a command.
    Command(ArenaCommand),
    /// Show a remark.
    Notice(ArenaNotice),
    /// Open the panel or give it the focus.
    Show,
    /// Ask the password again (the code was wrong).
    AskCode,
}

/// A tournament that was just created (D3947).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedArena {
    /// The id.
    pub id: String,
    /// The full name the server gave it.
    pub name: String,
    /// The link to share (without the password, D3945).
    pub link: String,
    /// When it starts, in milliseconds since the Unix epoch.
    pub starts_at_ms: Option<u64>,
}

/// The tournament being followed.
#[derive(Debug)]
pub struct ArenaState {
    /// Where it is.
    pub phase: ArenaPhase,
    /// The tournament, once one is followed.
    pub id: Option<ArenaId>,
    /// What the server last said about it.
    pub info: Option<ArenaInfo>,
    /// The page of the standing shown (1 to [`MAX_PAGE`]).
    pub page: u32,
    /// The final results (D3924).
    pub results: Vec<ArenaResult>,
    /// Some rows of the final results were lost (D3933).
    pub results_incomplete: bool,
    /// When the server last answered.
    pub updated_at: Option<Instant>,
    /// The panel is in the layout (D3930).
    pub panel_open: bool,
    /// The registration for a pairing keeps failing (D3912).
    pub pairing_stuck: bool,
    /// Berserk was used in the current game (D3918).
    pub berserk_used: bool,
    /// A creation, edit or termination is in flight: the button waits
    /// (D3947).
    pub busy_form: bool,
    /// The tournament just created, for the "created" box.
    pub created: Option<CreatedArena>,
    /// What the server refused in the form, by field (D3950).
    pub form_issues: Vec<ArenaFormIssue>,
    /// Join the tournament as soon as it is created (D3946).
    join_on_create: bool,
    /// The password of the creation, kept only until the `join` that
    /// follows it (D3946); never stored anywhere else.
    create_code: Option<ArenaCode>,
    epoch: u64,
    next_request: u64,
    info_req: Option<RequestId>,
    join_req: Option<RequestId>,
    withdraw_req: Option<RequestId>,
    results_req: Option<RequestId>,
    create_req: Option<RequestId>,
    update_req: Option<RequestId>,
    terminate_req: Option<RequestId>,
    poll_gen: u64,
    pair_gen: u64,
    join_gen: u64,
    pause_gen: u64,
    budget: JoinBudget,
    join_failures: u8,
    pause_retry_done: bool,
    results_asked: bool,
    last_refresh: Option<Instant>,
    /// The poll waits at least this long, raised by a 429 (D3930).
    poll_floor: Option<Duration>,
    /// Leaving the tournament, so the `withdraw` answer stops the follow.
    leaving: bool,
    /// The user was already pulled out of a clock MyChess cannot play
    /// (D3902), so the next description of the same tournament does not
    /// withdraw him again. A server that never reflects the withdrawal
    /// would otherwise keep `update` and its effects going in circles.
    paused_unplayable: bool,
}

impl Default for ArenaState {
    fn default() -> ArenaState {
        ArenaState::new()
    }
}

impl ArenaState {
    /// No tournament followed.
    #[must_use]
    pub fn new() -> ArenaState {
        ArenaState {
            phase: ArenaPhase::Idle,
            id: None,
            info: None,
            page: 1,
            results: Vec::new(),
            results_incomplete: false,
            updated_at: None,
            panel_open: false,
            pairing_stuck: false,
            berserk_used: false,
            busy_form: false,
            created: None,
            form_issues: Vec::new(),
            join_on_create: false,
            create_code: None,
            epoch: 0,
            next_request: 0,
            info_req: None,
            join_req: None,
            withdraw_req: None,
            results_req: None,
            create_req: None,
            update_req: None,
            terminate_req: None,
            poll_gen: 0,
            pair_gen: 0,
            join_gen: 0,
            pause_gen: 0,
            budget: JoinBudget::new(),
            join_failures: 0,
            pause_retry_done: false,
            results_asked: false,
            last_refresh: None,
            poll_floor: None,
            leaving: false,
            paused_unplayable: false,
        }
    }

    // ---- what the rest of the program asks ----

    /// The tournament followed, as text.
    #[must_use]
    pub fn arena_id(&self) -> Option<&str> {
        self.id.as_ref().map(ArenaId::as_str)
    }

    /// Whether the user is in the tournament and may be paired at any
    /// moment: seeks, challenges and new games against an engine are
    /// refused while this is true (D3919).
    #[must_use]
    pub fn engaged(&self) -> bool {
        self.phase.is_active()
    }

    /// Whether the clock of the tournament is one the Board API plays (F1,
    /// D3902); `true` when nothing is known yet, so the button is not
    /// disabled for a reason that was never shown.
    #[must_use]
    pub fn board_compatible(&self) -> bool {
        self.info
            .as_ref()
            .is_none_or(|i| i.clock.board_compatible())
    }

    /// Whether MyChess plays the variant of the tournament (D3903).
    #[must_use]
    pub fn variant_playable(&self) -> bool {
        self.info
            .as_ref()
            .is_none_or(|i| matches!(i.variant_key.as_str(), "standard" | "chess960"))
    }

    /// The verdicts of the entry conditions that are not met (D3907).
    #[must_use]
    pub fn failed_verdicts(&self) -> Vec<&Verdict> {
        self.info
            .as_ref()
            .map(|i| i.verdicts.list.iter().filter(|v| !v.is_ok()).collect())
            .unwrap_or_default()
    }

    /// Why joining is refused now, or `None` when it is allowed.
    #[must_use]
    pub fn join_refusal(&self, ctx: &ArenaCtx<'_>) -> Option<ArenaRefusal> {
        let info = self.info.as_ref()?;
        if !ctx.connected {
            return Some(ArenaRefusal::WrongState);
        }
        if !ctx.can_tournament {
            return Some(ArenaRefusal::ScopeMissing);
        }
        if info.team_battle {
            return Some(ArenaRefusal::TeamBattle);
        }
        if !self.variant_playable() {
            return Some(ArenaRefusal::Variant);
        }
        if !info.clock.board_compatible() {
            return Some(ArenaRefusal::TimeControl);
        }
        if info.status == ArenaStatus::Finished {
            return Some(ArenaRefusal::Finished);
        }
        if ctx.game_live {
            return Some(ArenaRefusal::GameInProgress);
        }
        if !ctx.link_up {
            return Some(ArenaRefusal::EventsNotReady);
        }
        None
    }

    /// Whether the panel shows "waiting for a pairing" (D3914).
    #[must_use]
    pub fn waiting_since(&self) -> Option<Instant> {
        match &self.phase {
            ArenaPhase::Active(ArenaActivity::Waiting { since }) => Some(*since),
            _ => None,
        }
    }

    /// Whether the berserk button belongs on the bar of the game (D3918):
    /// a tournament game of this tournament, berserk allowed, within the
    /// first two plies and not used yet.
    #[must_use]
    pub fn can_berserk(&self, plies: usize, game_tournament: Option<&str>) -> bool {
        let Some(info) = self.info.as_ref() else {
            return false;
        };
        game_tournament.is_some_and(|t| t == info.id.as_str())
            && info.berserkable
            && plies < 2
            && !self.berserk_used
    }

    fn situation(&self, ctx: &ArenaCtx<'_>) -> Situation {
        let info = self.info.as_ref();
        Situation {
            status: info.map_or(ArenaStatus::Unknown, |i| i.status),
            seconds_to_start: info.and_then(|i| i.seconds_to_start),
            pairings_closed: info.is_some_and(|i| i.pairings_closed),
            active: self.phase.is_active(),
            in_game: ctx.game_live,
            panel_open: self.panel_open,
            reconnecting: ctx.reconnecting,
        }
    }

    fn request(&mut self) -> RequestId {
        self.next_request = self.next_request.wrapping_add(1);
        RequestId(self.next_request)
    }

    // ---- the state machine ----

    /// Applies one message.
    pub(crate) fn apply(&mut self, message: ArenaMessage, ctx: &ArenaCtx<'_>) -> Vec<ArenaOut> {
        let mut outs = Vec::new();
        match message {
            ArenaMessage::Open { text, at } => self.open(&text, at, ctx, &mut outs),
            ArenaMessage::Forget { at } => self.forget(at, ctx, &mut outs),
            ArenaMessage::Join { code, at } => {
                self.join(code, JoinCause::Enter, at, ctx, &mut outs);
            }
            ArenaMessage::Pause { at } => self.pause(at, ctx, &mut outs),
            ArenaMessage::Resume { at } => {
                self.join(None, JoinCause::Resume, at, ctx, &mut outs);
            }
            ArenaMessage::Leave { at } => self.leave(at, ctx, &mut outs),
            ArenaMessage::Refresh { at } => self.refresh(at, ctx, &mut outs),
            ArenaMessage::Page { page, at } => self.set_page(page, at, ctx, &mut outs),
            ArenaMessage::Berserk => {}
            ArenaMessage::PanelVisible { open, at } => {
                if self.panel_open != open {
                    self.panel_open = open;
                    self.arm_poll(at, ctx, &mut outs);
                }
            }
            ArenaMessage::Create {
                draft,
                now_ms,
                at: _,
            } => self.create(&draft, now_ms, ctx, &mut outs),
            ArenaMessage::Save {
                draft,
                now_ms,
                at: _,
            } => self.save(&draft, now_ms, ctx, &mut outs),
            ArenaMessage::Terminate { confirmed, at: _ } => {
                self.terminate(confirmed, ctx, &mut outs);
            }
            ArenaMessage::DismissCreated => {
                self.created = None;
                self.form_issues.clear();
            }
            ArenaMessage::Reply(reply) => self.reply(reply, ctx, &mut outs),
            ArenaMessage::Timer {
                kind,
                generation,
                at,
            } => self.timer(kind, generation, at, ctx, &mut outs),
        }
        outs
    }

    fn refuse(outs: &mut Vec<ArenaOut>, reason: ArenaRefusal) {
        outs.push(ArenaOut::Notice(ArenaNotice::Refused(reason)));
    }

    // ---- following a tournament ----

    fn open(&mut self, text: &str, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        match parse_arena_ref(text) {
            ArenaRef::Arena(id) => self.follow(id, at, ctx, outs),
            ArenaRef::Swiss => Self::refuse(outs, ArenaRefusal::Swiss),
            ArenaRef::Game => Self::refuse(outs, ArenaRefusal::GameLink),
            _ => Self::refuse(outs, ArenaRefusal::BadRef),
        }
    }

    /// Starts following `id` (also used by the automatic follow of D3977).
    pub(crate) fn follow(
        &mut self,
        id: ArenaId,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        outs.push(ArenaOut::Show);
        if self.id.as_ref() == Some(&id) && self.phase.is_following() {
            // The same tournament: ask the server again instead of losing
            // what is on screen.
            return self.refresh(at, ctx, outs);
        }
        self.epoch = self.epoch.wrapping_add(1);
        self.drop_tournament();
        self.id = Some(id);
        self.phase = ArenaPhase::Loading;
        self.ask_info(at, ctx, outs);
    }

    /// Forgets everything about the tournament, keeping the panel state.
    fn drop_tournament(&mut self) {
        self.id = None;
        self.info = None;
        self.page = 1;
        self.results.clear();
        self.results_incomplete = false;
        self.results_asked = false;
        self.updated_at = None;
        self.pairing_stuck = false;
        self.berserk_used = false;
        self.join_failures = 0;
        self.pause_retry_done = false;
        self.poll_floor = None;
        self.leaving = false;
        self.paused_unplayable = false;
        self.info_req = None;
        self.join_req = None;
        self.withdraw_req = None;
        self.results_req = None;
        self.update_req = None;
        self.terminate_req = None;
        self.create_code = None;
        self.join_on_create = false;
        // Every timer of the old tournament becomes stale (D3963).
        self.poll_gen = self.poll_gen.wrapping_add(1);
        self.pair_gen = self.pair_gen.wrapping_add(1);
        self.join_gen = self.join_gen.wrapping_add(1);
        self.pause_gen = self.pause_gen.wrapping_add(1);
        self.phase = ArenaPhase::Idle;
    }

    /// Stops following; an active user without a game is withdrawn first
    /// (D3922).
    fn forget(&mut self, _at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !self.phase.is_following() {
            return;
        }
        if ctx.game_live {
            return Self::refuse(outs, ArenaRefusal::GameInProgress);
        }
        self.withdraw_if_entered(ctx, outs);
        self.epoch = self.epoch.wrapping_add(1);
        self.drop_tournament();
    }

    /// The `withdraw` sent when the program leaves the tournament behind
    /// (quit, sign out, forget): best effort, nothing waits for it (D3922).
    pub(crate) fn withdraw_if_entered(&mut self, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        let Some(id) = self.id.clone() else {
            return;
        };
        if !self.phase.is_active() || ctx.game_live || !ctx.connected {
            return;
        }
        let request = self.request();
        self.withdraw_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Withdraw {
            epoch: self.epoch,
            request,
            id,
        }));
    }

    fn leave(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !self.phase.is_entered() {
            return Self::refuse(outs, ArenaRefusal::WrongState);
        }
        if ctx.game_live {
            return Self::refuse(outs, ArenaRefusal::GameInProgress);
        }
        let Some(id) = self.id.clone() else {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        };
        self.leaving = true;
        let request = self.request();
        self.withdraw_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Withdraw {
            epoch: self.epoch,
            request,
            id,
        }));
        let _ = at;
    }

    fn pause(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !self.phase.is_active() {
            return Self::refuse(outs, ArenaRefusal::WrongState);
        }
        let Some(id) = self.id.clone() else {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        };
        let request = self.request();
        self.withdraw_req = Some(request);
        self.leaving = false;
        outs.push(ArenaOut::Command(ArenaCommand::Withdraw {
            epoch: self.epoch,
            request,
            id,
        }));
        let _ = (at, ctx);
    }

    fn refresh(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !self.phase.is_following() {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        }
        let too_soon = self
            .last_refresh
            .is_some_and(|last| at.saturating_duration_since(last) < pairing::REFRESH_MIN);
        if too_soon {
            return;
        }
        self.last_refresh = Some(at);
        self.ask_info(at, ctx, outs);
    }

    fn set_page(&mut self, page: u32, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        let page = page.clamp(1, MAX_PAGE);
        if page == self.page {
            return;
        }
        self.page = page;
        self.ask_info(at, ctx, outs);
    }

    /// Asks the server about the tournament and arms the next poll.
    fn ask_info(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        let Some(id) = self.id.clone() else {
            return;
        };
        let request = self.request();
        self.info_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Info {
            epoch: self.epoch,
            request,
            base_url: ctx.base_url.to_owned(),
            id,
            page: self.page,
        }));
        self.arm_poll(at, ctx, outs);
    }

    fn arm_poll(&mut self, _at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        self.poll_gen = self.poll_gen.wrapping_add(1);
        let Some(interval) = self.situation(ctx).poll_interval() else {
            return;
        };
        let delay = self
            .poll_floor
            .map_or(interval, |floor| interval.max(floor));
        outs.push(ArenaOut::Command(ArenaCommand::Timer {
            kind: ArenaTimer::Poll,
            generation: self.poll_gen,
            delay,
        }));
    }

    /// Arms the registration for a pairing, when one can come (D3912).
    fn arm_pairing(&mut self, delay: Duration, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        self.pair_gen = self.pair_gen.wrapping_add(1);
        if !self.situation(ctx).may_register() {
            return;
        }
        outs.push(ArenaOut::Command(ArenaCommand::Timer {
            kind: ArenaTimer::Pair,
            generation: self.pair_gen,
            delay,
        }));
    }

    // ---- joining ----

    fn join(
        &mut self,
        code: Option<ArenaCode>,
        cause: JoinCause,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        let Some(id) = self.id.clone() else {
            if cause.is_explicit() {
                Self::refuse(outs, ArenaRefusal::NoArena);
            }
            return;
        };
        if let Some(reason) = self.join_refusal(ctx) {
            if cause.is_explicit() {
                Self::refuse(outs, reason);
            }
            return;
        }
        if cause == JoinCause::Resume && self.phase != ArenaPhase::Paused {
            return Self::refuse(outs, ArenaRefusal::WrongState);
        }
        if !self.budget.allows(at) {
            if cause.is_explicit() {
                Self::refuse(outs, ArenaRefusal::TooManyJoins);
            }
            return;
        }
        self.budget.record(at);
        let request = self.request();
        self.join_req = Some(request);
        if cause.is_explicit() {
            self.phase = ArenaPhase::Joining;
            // Nothing may stay in "joining" for ever (D3912).
            self.join_gen = self.join_gen.wrapping_add(1);
            outs.push(ArenaOut::Command(ArenaCommand::Timer {
                kind: ArenaTimer::JoinWatchdog,
                generation: self.join_gen,
                delay: pairing::JOIN_WATCHDOG,
            }));
        }
        outs.push(ArenaOut::Command(ArenaCommand::Join {
            epoch: self.epoch,
            request,
            id,
            params: Shared::new(JoinParams {
                entry_code: code.map(ArenaCode::into_inner),
                pair_me_asap: true,
            }),
            cause,
        }));
    }

    // ---- answers ----

    fn reply(&mut self, reply: ArenaReply, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        let ArenaReply {
            epoch,
            request,
            at,
            kind,
        } = reply;
        // A creation belongs to no tournament: its epoch is not checked.
        let creation = matches!(kind, ReplyKind::Created(_));
        if !creation && epoch != self.epoch {
            return;
        }
        match kind {
            ReplyKind::Info(result) if self.info_req == Some(request) => {
                self.info_req = None;
                self.info_arrived(*result, at, ctx, outs);
            }
            ReplyKind::Joined { cause, result } if self.join_req == Some(request) => {
                self.join_req = None;
                self.join_answered(cause, result, at, ctx, outs);
            }
            ReplyKind::Withdrawn(result) if self.withdraw_req == Some(request) => {
                self.withdraw_req = None;
                self.withdraw_answered(&result, at, ctx, outs);
            }
            ReplyKind::Results(result) if self.results_req == Some(request) => {
                self.results_req = None;
                self.results_arrived(*result, outs);
            }
            ReplyKind::Created(result) if self.create_req == Some(request) => {
                self.create_req = None;
                self.busy_form = false;
                self.created_answered(*result, at, ctx, outs);
            }
            ReplyKind::Updated(result) if self.update_req == Some(request) => {
                self.update_req = None;
                self.busy_form = false;
                match *result {
                    Ok(info) => {
                        self.info = Some(info);
                        self.form_issues.clear();
                        outs.push(ArenaOut::Notice(ArenaNotice::Saved));
                    }
                    Err(error) => self.form_failed(&error, outs),
                }
            }
            ReplyKind::Terminated(result) if self.terminate_req == Some(request) => {
                self.terminate_req = None;
                self.busy_form = false;
                match result {
                    Ok(()) => {
                        outs.push(ArenaOut::Notice(ArenaNotice::Terminated));
                        self.ask_info(at, ctx, outs);
                    }
                    Err(error) => self.form_failed(&error, outs),
                }
            }
            _ => {}
        }
    }

    /// The tournament as the server describes it now (spec 3.3).
    fn info_arrived(
        &mut self,
        result: Result<ArenaInfo, OnlineError>,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        let mut info = match result {
            Ok(info) => info,
            Err(error) => {
                // The old data stays on screen; the panel says how old it is.
                if let OnlineError::RateLimited { secs } = &error {
                    self.poll_floor = Some(Duration::from_secs(*secs));
                }
                if self.phase == ArenaPhase::Loading {
                    self.phase = ArenaPhase::Idle;
                    self.id = None;
                }
                outs.push(ArenaOut::Notice(match error {
                    OnlineError::NotFound => ArenaNotice::NotFound,
                    other => ArenaNotice::Error(other),
                }));
                self.arm_poll(at, ctx, outs);
                return;
            }
        };
        // The account connected is the surer source of who the user is: the
        // tournament JSON carries `myUsername` only when the server adds it.
        if info.my_username.is_none() {
            info.my_username.clone_from(&ctx.account_id);
        }
        self.poll_floor = None;
        self.updated_at = Some(at);
        let was_entered = self.phase.is_entered();
        let unplayable_now = Self::unplayable(&info);
        self.info = Some(info);
        self.settle_phase(at, ctx, outs);
        // A clock MyChess plays again: a later change may pull the user out
        // once more.
        if !unplayable_now {
            self.paused_unplayable = false;
        }
        // The organizer changed the clock under the user (D3902). Only the
        // first description that shows the bad clock withdraws him: the
        // server may well keep describing him as entered (it is under no
        // obligation to reflect the withdrawal at once), and withdrawing
        // again on every answer would be a cycle of `withdraw` and `get`
        // that never settles.
        if was_entered && unplayable_now && self.phase.is_active() && !self.paused_unplayable {
            self.paused_unplayable = true;
            outs.push(ArenaOut::Notice(ArenaNotice::PausedUnplayable));
            self.pause(at, ctx, outs);
        }
        self.arm_poll(at, ctx, outs);
        self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
    }

    /// Puts the phase where the description of the server says it belongs
    /// (D3914): only the event stream starts a game.
    /// Whether this is a tournament MyChess cannot play: a clock the Board
    /// API refuses (F1) or a variant beyond standard and Chess960.
    fn unplayable(info: &ArenaInfo) -> bool {
        !info.clock.board_compatible()
            || !matches!(info.variant_key.as_str(), "standard" | "chess960")
    }

    fn settle_phase(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        let Some(info) = self.info.as_ref() else {
            return;
        };
        if info.status == ArenaStatus::Finished {
            self.phase = ArenaPhase::Ended;
            if !self.results_asked {
                self.results_asked = true;
                let (Some(id), request) = (self.id.clone(), self.request()) else {
                    return;
                };
                self.results_req = Some(request);
                outs.push(ArenaOut::Command(ArenaCommand::Results {
                    epoch: self.epoch,
                    request,
                    base_url: ctx.base_url.to_owned(),
                    id,
                    nb: RESULT_ROWS,
                }));
            }
            return;
        }
        let Some(me) = info.me.as_ref() else {
            // Not in it (or not logged in): nothing was joined.
            if !matches!(self.phase, ArenaPhase::Joining) {
                self.phase = ArenaPhase::Viewing;
            }
            return;
        };
        if me.withdraw {
            // A pause the user did not ask for means he lost his turn (F6).
            if self.phase.is_active() {
                outs.push(ArenaOut::Notice(ArenaNotice::WithdrawnNoMove));
            }
            self.phase = ArenaPhase::Paused;
            return;
        }
        // The user was pulled out of a clock MyChess cannot play (D3902) and
        // the withdrawal went through. The server may well go on describing
        // him as entered, but the panel does not claim he is waiting for a
        // pairing he could not play, and nothing registers him again while
        // this lasts. A clock that becomes playable clears the flag.
        if Self::unplayable(info) && self.paused_unplayable {
            self.phase = ArenaPhase::Paused;
            return;
        }
        let in_game = ctx
            .game_tournament
            .as_deref()
            .is_some_and(|t| t == info.id.as_str())
            .then(|| ctx.game_id.clone())
            .flatten();
        self.phase = ArenaPhase::Active(match in_game {
            Some(game_id) => ArenaActivity::InGame { game_id },
            None if info.status == ArenaStatus::Created => ArenaActivity::Registered,
            None => match &self.phase {
                // The wait goes on from where it started.
                ArenaPhase::Active(ArenaActivity::Waiting { since }) => {
                    ArenaActivity::Waiting { since: *since }
                }
                _ => ArenaActivity::Waiting { since: at },
            },
        });
    }

    fn join_answered(
        &mut self,
        cause: JoinCause,
        result: Result<(), JoinError>,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        if cause.is_explicit() {
            // The watchdog has nothing left to guard.
            self.join_gen = self.join_gen.wrapping_add(1);
        }
        match result {
            Ok(()) => {
                self.join_failures = 0;
                self.pairing_stuck = false;
                if cause.is_explicit() {
                    outs.push(ArenaOut::Notice(ArenaNotice::Joined));
                    self.pause_retry_done = false;
                    // The server answers `join` without a body: the state
                    // comes from the next description (D3911).
                    self.phase = ArenaPhase::Active(ArenaActivity::Waiting { since: at });
                    self.ask_info(at, ctx, outs);
                }
                self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
            }
            Err(JoinError::Refused(refusal)) => {
                self.refusal(cause, refusal, at, ctx, outs);
            }
            Err(JoinError::Failed(error)) => {
                if cause.is_explicit() {
                    self.phase = ArenaPhase::Viewing;
                    outs.push(ArenaOut::Notice(match error {
                        OnlineError::ScopeMissing => {
                            ArenaNotice::Refused(ArenaRefusal::ScopeMissing)
                        }
                        OnlineError::ArenaForbidden => ArenaNotice::Forbidden,
                        other => ArenaNotice::Error(other),
                    }));
                } else {
                    self.pairing_failed(outs);
                    if let OnlineError::RateLimited { secs } = error {
                        self.arm_pairing(
                            Duration::from_secs(secs).max(pairing::PAIR_INTERVAL),
                            ctx,
                            outs,
                        );
                        return;
                    }
                    self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
                }
            }
        }
    }

    /// One of the nine texts of F4 (D3907).
    fn refusal(
        &mut self,
        cause: JoinCause,
        refusal: JoinRefusal,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        if !cause.is_explicit() {
            self.pairing_failed(outs);
            self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
            return;
        }
        match refusal {
            JoinRefusal::WrongEntryCode => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::WrongEntryCode));
                outs.push(ArenaOut::AskCode);
            }
            JoinRefusal::PauseNotOver => {
                self.phase = ArenaPhase::Paused;
                let secs = self.info.as_ref().and_then(|i| {
                    i.me.as_ref()
                        .and_then(|me| me.pause_delay_secs)
                        .filter(|s| *s > 0)
                });
                outs.push(ArenaOut::Notice(ArenaNotice::PauseNotOver { secs }));
                // One more try when the wait is over, and only one (D3913).
                if let Some(secs) = secs.filter(|_| !self.pause_retry_done) {
                    self.pause_retry_done = true;
                    self.pause_gen = self.pause_gen.wrapping_add(1);
                    outs.push(ArenaOut::Command(ArenaCommand::Timer {
                        kind: ArenaTimer::PauseRetry,
                        generation: self.pause_gen,
                        delay: Duration::from_secs(u64::from(secs).saturating_add(1)),
                    }));
                }
            }
            JoinRefusal::Restrictions => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::Restrictions));
                self.ask_info(at, ctx, outs);
            }
            JoinRefusal::MissingTeam => {
                self.phase = ArenaPhase::Viewing;
                Self::refuse(outs, ArenaRefusal::TeamBattle);
            }
            JoinRefusal::ArenaBanned | JoinRefusal::PrizeBanned => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::NotAllowed));
            }
            JoinRefusal::TooManyJoins => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::TooManyJoins));
            }
            JoinRefusal::NotFound => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::NotFound));
            }
            _ => {
                self.phase = ArenaPhase::Viewing;
                outs.push(ArenaOut::Notice(ArenaNotice::Error(
                    OnlineError::Rejected {
                        reason: String::new(),
                    },
                )));
            }
        }
    }

    /// A registration that failed: three in a row are worth a warning
    /// (D3912).
    fn pairing_failed(&mut self, outs: &mut Vec<ArenaOut>) {
        self.join_failures = self.join_failures.saturating_add(1);
        if self.join_failures >= pairing::JOIN_FAILURE_WARNING && !self.pairing_stuck {
            self.pairing_stuck = true;
            outs.push(ArenaOut::Notice(ArenaNotice::PairingStuck));
        }
    }

    fn withdraw_answered(
        &mut self,
        result: &Result<(), OnlineError>,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        let leaving = std::mem::take(&mut self.leaving);
        match result {
            Ok(()) => {
                if leaving {
                    outs.push(ArenaOut::Notice(ArenaNotice::Left));
                    self.epoch = self.epoch.wrapping_add(1);
                    self.drop_tournament();
                    return;
                }
                self.phase = ArenaPhase::Paused;
                // No pairing while paused (D3912(iv)).
                self.pair_gen = self.pair_gen.wrapping_add(1);
                outs.push(ArenaOut::Notice(ArenaNotice::Paused));
                self.ask_info(at, ctx, outs);
            }
            Err(error) => {
                // The user is still in the tournament: a withdrawal that the
                // network or the server refused must be tried again, or a
                // clock MyChess cannot play would keep him entered and being
                // paired (D3902). The next description tries once more, so
                // one attempt per poll at most.
                if !leaving {
                    self.paused_unplayable = false;
                }
                outs.push(ArenaOut::Notice(match error {
                    OnlineError::ScopeMissing => ArenaNotice::Refused(ArenaRefusal::ScopeMissing),
                    OnlineError::ArenaForbidden => ArenaNotice::Forbidden,
                    other => ArenaNotice::Error(other.clone()),
                }));
            }
        }
    }

    fn results_arrived(
        &mut self,
        result: Result<ArenaResults, OnlineError>,
        outs: &mut Vec<ArenaOut>,
    ) {
        match result {
            Ok(results) => {
                self.results = results.rows;
                self.results_incomplete = results.incomplete;
            }
            Err(error) => {
                // The podium of the description is still shown.
                self.results_asked = false;
                outs.push(ArenaOut::Notice(ArenaNotice::Error(error)));
            }
        }
    }

    // ---- creating, editing and terminating (D3940-D3949) ----

    fn create(
        &mut self,
        draft: &ArenaDraft,
        now_ms: u64,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        if !ctx.connected {
            return Self::refuse(outs, ArenaRefusal::WrongState);
        }
        if !ctx.can_tournament {
            return Self::refuse(outs, ArenaRefusal::ScopeMissing);
        }
        if self.busy_form {
            return;
        }
        let setup = match draft.to_setup(now_ms) {
            Ok(setup) => setup,
            Err(issues) => {
                self.form_issues = issues;
                return Self::refuse(outs, ArenaRefusal::Form);
            }
        };
        self.form_issues.clear();
        // The creator is only joined when the clock is one MyChess plays
        // (D3942, D3946).
        self.join_on_create = draft.join_on_create && draft.board_compatible();
        self.create_code = draft.password.as_ref().map(ArenaCode::duplicate);
        self.busy_form = true;
        let request = self.request();
        self.create_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Create {
            request,
            setup: Shared::new(setup),
        }));
    }

    fn created_answered(
        &mut self,
        result: Result<ArenaInfo, OnlineError>,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        match result {
            Ok(info) => {
                let id = info.id.clone();
                self.created = Some(CreatedArena {
                    id: id.as_str().to_owned(),
                    name: info.full_name.clone(),
                    link: format!("https://lichess.org/tournament/{id}"),
                    starts_at_ms: info.starts_at_ms,
                });
                self.form_issues.clear();
                outs.push(ArenaOut::Notice(ArenaNotice::Created));
                let code = self.create_code.take();
                let join = std::mem::take(&mut self.join_on_create);
                self.follow(id, at, ctx, outs);
                self.info = Some(info);
                if join {
                    self.join(code, JoinCause::AfterCreate, at, ctx, outs);
                }
            }
            Err(error) => {
                self.create_code = None;
                self.join_on_create = false;
                self.form_failed(&error, outs);
            }
        }
    }

    fn save(
        &mut self,
        draft: &ArenaDraft,
        now_ms: u64,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        let Some(id) = self.id.clone() else {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        };
        if !ctx.can_tournament {
            return Self::refuse(outs, ArenaRefusal::ScopeMissing);
        }
        if self.phase == ArenaPhase::Ended {
            return Self::refuse(outs, ArenaRefusal::Finished);
        }
        if self.busy_form {
            return;
        }
        let Some(old) = self.info.clone() else {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        };
        // The fields the tournament froze keep the value it already has, so
        // a start in the past (it began) is not the user's problem (D3948).
        let setup = match self.draft_for_edit(draft).to_setup(now_ms) {
            Ok(setup) => setup,
            Err(issues) => {
                self.form_issues = issues;
                return Self::refuse(outs, ArenaRefusal::Form);
            }
        };
        self.form_issues.clear();
        self.busy_form = true;
        let request = self.request();
        self.update_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Update {
            epoch: self.epoch,
            request,
            id,
            setup: Shared::new(setup),
            old: Shared::new(old),
        }));
    }

    fn terminate(&mut self, confirmed: bool, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !confirmed {
            return;
        }
        let Some(id) = self.id.clone() else {
            return Self::refuse(outs, ArenaRefusal::NoArena);
        };
        if !ctx.can_tournament {
            return Self::refuse(outs, ArenaRefusal::ScopeMissing);
        }
        if self.phase == ArenaPhase::Ended {
            return Self::refuse(outs, ArenaRefusal::Finished);
        }
        if self.busy_form {
            return;
        }
        self.busy_form = true;
        let request = self.request();
        self.terminate_req = Some(request);
        outs.push(ArenaOut::Command(ArenaCommand::Terminate {
            epoch: self.epoch,
            request,
            id,
        }));
    }

    /// A create, edit or terminate that failed (D3947, D3950).
    fn form_failed(&mut self, error: &OnlineError, outs: &mut Vec<ArenaOut>) {
        let notice = match error {
            OnlineError::FormRejected { fields } => {
                self.form_issues = fields
                    .iter()
                    .map(|(field, message)| ArenaFormIssue::Server {
                        field: field.clone(),
                        message: message.clone(),
                    })
                    .collect();
                ArenaNotice::Refused(ArenaRefusal::Form)
            }
            // A redirect is the server saying "you did not create this".
            OnlineError::Protocol | OnlineError::Network | OnlineError::Timeout => {
                ArenaNotice::CreateUncertain
            }
            OnlineError::ScopeMissing => ArenaNotice::Refused(ArenaRefusal::ScopeMissing),
            OnlineError::ArenaForbidden => ArenaNotice::Forbidden,
            OnlineError::NotTheCreator => ArenaNotice::NotTheCreator,
            other => ArenaNotice::Error(other.clone()),
        };
        outs.push(ArenaOut::Notice(notice));
    }

    // ---- timers ----

    fn timer(
        &mut self,
        kind: ArenaTimer,
        generation: u64,
        at: Instant,
        ctx: &ArenaCtx<'_>,
        outs: &mut Vec<ArenaOut>,
    ) {
        match kind {
            ArenaTimer::Poll if generation == self.poll_gen => {
                if self.phase.is_following() {
                    self.ask_info(at, ctx, outs);
                }
            }
            ArenaTimer::Pair if generation == self.pair_gen => {
                self.join(None, JoinCause::Pairing, at, ctx, outs);
                // Whether or not it went out, the next cycle is armed.
                if self.join_req.is_none() {
                    self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
                }
            }
            ArenaTimer::JoinWatchdog if generation == self.join_gen => {
                if self.phase == ArenaPhase::Joining {
                    self.phase = ArenaPhase::Viewing;
                    self.join_req = None;
                    outs.push(ArenaOut::Notice(ArenaNotice::Error(OnlineError::Timeout)));
                }
            }
            ArenaTimer::PauseRetry if generation == self.pause_gen => {
                self.join(None, JoinCause::Resume, at, ctx, outs);
            }
            _ => {}
        }
    }

    // ---- what the session tells the tournament ----

    /// The event stream went away or came back (D3923). Either way the
    /// timers that were pending are dropped, because `arm_poll` and
    /// `arm_pairing` move their generation on: while the stream is being
    /// reopened neither is armed again (the next game would not arrive
    /// anyway), and its return arms one fresh cycle of each.
    ///
    /// A stream that is lost for good takes another path: without a live
    /// game the session resets the tournament, and with one the schedule
    /// already waits for the game. Afterwards `join_refusal` answers
    /// `EventsNotReady` while the link is down, so what is left is an idle
    /// timer, never a call.
    pub(crate) fn relink(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !self.phase.is_following() {
            return;
        }
        self.arm_poll(at, ctx, outs);
        self.arm_pairing(pairing::PAIR_INTERVAL, ctx, outs);
    }

    /// A game of this tournament started (D3916): the wait is over.
    pub(crate) fn game_started(&mut self, game_id: &str, tournament_id: &str) {
        self.berserk_used = false;
        if self
            .info
            .as_ref()
            .is_some_and(|i| i.id.as_str() == tournament_id)
        {
            self.phase = ArenaPhase::Active(ArenaActivity::InGame {
                game_id: game_id.to_owned(),
            });
        }
    }

    /// The game of the tournament ended: the user goes back to the waiting
    /// list after a short delay (D3912(i)).
    pub(crate) fn game_ended(&mut self, at: Instant, ctx: &ArenaCtx<'_>, outs: &mut Vec<ArenaOut>) {
        if !matches!(self.phase, ArenaPhase::Active(ArenaActivity::InGame { .. })) {
            return;
        }
        self.berserk_used = false;
        self.phase = ArenaPhase::Active(ArenaActivity::Waiting { since: at });
        self.arm_pairing(pairing::PAIR_AFTER_GAME, ctx, outs);
        self.arm_poll(at, ctx, outs);
    }

    /// Berserk was accepted by the server (D3918).
    pub(crate) fn berserk_done(&mut self) {
        self.berserk_used = true;
    }

    /// The session was disconnected or the account changed: nothing of the
    /// old tournament is kept (D3963).
    pub(crate) fn reset(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.drop_tournament();
        self.created = None;
        self.form_issues.clear();
        self.busy_form = false;
        self.create_req = None;
    }

    /// The clock of the tournament, for the panel.
    #[must_use]
    pub fn clock(&self) -> Option<ArenaClock> {
        self.info.as_ref().map(|i| i.clock)
    }

    /// The form as it will be sent for the tournament being followed: the
    /// fields the server no longer lets be changed take the value the
    /// tournament already has (spec 2.3, D3948), which is what
    /// `ArenaSetup::form_fields_for` sends. The window validates this one,
    /// so a frozen field never shows a problem the user cannot fix.
    #[must_use]
    pub fn draft_for_edit(&self, draft: &ArenaDraft) -> ArenaDraft {
        let Some(info) = self.info.as_ref() else {
            return draft.clone();
        };
        let started = !matches!(info.status, ArenaStatus::Created | ArenaStatus::Unknown);
        let joined = info.nb_players > 0 || started;
        let mut draft = draft.clone();
        if joined && (info.clock.limit_secs > 0 || info.clock.increment_secs > 0) {
            draft.clock_secs = info.clock.limit_secs;
            draft.increment_secs = u8::try_from(info.clock.increment_secs).unwrap_or(0);
            draft.chess960 = info.variant_key == "chess960";
        }
        if started {
            // `form_fields_for` sends no start at all for a tournament that
            // began: any value here is dropped, so take one that is valid.
            draft.start = DraftStart::default();
        }
        draft
    }

    /// The setup a form starts from when the tournament is edited (D3948).
    #[must_use]
    pub fn edit_draft(&self) -> Option<ArenaDraft> {
        self.info.as_ref().map(ArenaDraft::from_info)
    }

    /// Whether `setup` would be accepted locally; used by the window to keep
    /// the button disabled (D3941).
    #[must_use]
    pub fn setup_is_valid(setup: &ArenaSetup, now_ms: u64) -> bool {
        setup.validate(now_ms).is_ok()
    }
}
