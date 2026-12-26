//! Arena tournaments of Lichess (spec m8-13, phase b): the tournament being
//! followed, its schedule and the form of a new one.
//!
//! The module is called `arena`, never `tournament`, because the tournament
//! between engines (M8-2) already owns that word (D3960). It lives inside
//! [`OnlineState`](crate::online::OnlineState): a tournament game is an
//! online game like any other and goes through the same machine (D3916).
//!
//! The parts: [`ArenaState`] (the machine), [`ArenaMessage`] (what happens),
//! [`ArenaCommand`] (what the hub must do), [`pairing`] (when to register
//! for a pairing and when to ask the server again), [`ArenaDraft`] (the
//! creation form) and the records the panel shows.

pub mod pairing;

mod commands;
mod draft;
mod message;
mod state;
mod view;

pub use commands::ArenaCommand;
pub(crate) use commands::perform_arena;
pub use draft::{ArenaDraft, DraftPreview, DraftStart, format_utc_minute, parse_utc_minute};
pub use message::{
    ArenaCode, ArenaField, ArenaFormIssue, ArenaMessage, ArenaNotice, ArenaRefusal, ArenaReply,
    ArenaTimer, JoinCause,
};
pub(crate) use state::ArenaOut;
pub use state::{ArenaActivity, ArenaCtx, ArenaPhase, ArenaState, CreatedArena, MAX_PAGE};
pub use view::{
    ArenaActivityView, ArenaHeader, ArenaStage, ArenaView, ArenaWarning, DuelRow, MyStanding,
    ResultRow, StandingRow,
};
