//! What the Arena tournaments ask the hub to do, and how the hub does it
//! (spec m8-13, D3961, D3963, D3964).
//!
//! [`ArenaCommand`] is data carried by an
//! [`Effect::Online`](crate::Effect::Online); [`perform_arena`] runs it
//! against the [`OnlineHub`] and answers with one
//! [`ArenaMessage`]. No call is ever repeated on its own (D3947): the reads
//! are retried by the schedule, the writes by the user.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use mychess_online::models::{ArenaId, ArenaInfo, JoinRefusal};
use mychess_online::{ArenaSetup, JoinParams};

use super::message::{ArenaMessage, ArenaReply, ArenaTimer, JoinCause, JoinError, ReplyKind};
use crate::error::RequestId;
use crate::online::{OnlineError, OnlineHub};

/// A payload that must not be copied by accident because it holds a secret
/// (a tournament password) or is expensive: the handle is cheap to clone and
/// two handles are equal only when they are the same payload (D3964).
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    /// Wraps `value`.
    pub fn new(value: T) -> Shared<T> {
        Shared(Arc::new(value))
    }

    /// The payload.
    pub fn get(&self) -> &T {
        &self.0
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Shared<T> {
        Shared(Arc::clone(&self.0))
    }
}

impl<T: fmt::Debug> fmt::Debug for Shared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T> PartialEq for Shared<T> {
    fn eq(&self, other: &Shared<T>) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Eq for Shared<T> {}

/// One thing for the hub to do about a tournament.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ArenaCommand {
    /// `GET /api/tournament/{id}?page=`: with the token when there is one,
    /// which adds `me` and the personal verdicts (D3904).
    Info {
        /// The epoch of the tournament being followed.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The server, for the token-less client.
        base_url: String,
        /// The tournament.
        id: ArenaId,
        /// The page of the standing (1 to 200).
        page: u32,
    },
    /// `POST .../join`, which also comes back from a pause (D3911).
    Join {
        /// The epoch.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The tournament.
        id: ArenaId,
        /// The body; the password lives only here (D3964).
        params: Shared<JoinParams>,
        /// Why it was sent.
        cause: JoinCause,
    },
    /// `POST .../withdraw`: leaves before the start, pauses afterwards.
    Withdraw {
        /// The epoch.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The tournament.
        id: ArenaId,
    },
    /// `GET .../results?nb=`, once the tournament is over (D3924).
    Results {
        /// The epoch.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The server.
        base_url: String,
        /// The tournament.
        id: ArenaId,
        /// How many rows (at most 200).
        nb: u32,
    },
    /// `POST /api/tournament` (D3947: never repeated).
    Create {
        /// The number of the call.
        request: RequestId,
        /// The form.
        setup: Shared<ArenaSetup>,
    },
    /// `POST /api/tournament/{id}` (D3948).
    Update {
        /// The epoch.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The tournament.
        id: ArenaId,
        /// The form.
        setup: Shared<ArenaSetup>,
        /// The tournament as the server last described it: the fields it no
        /// longer lets be changed are not sent (spec 2.3, D3948).
        old: Shared<ArenaInfo>,
    },
    /// `POST .../terminate` (D3949).
    Terminate {
        /// The epoch.
        epoch: u64,
        /// The number of the call.
        request: RequestId,
        /// The tournament.
        id: ArenaId,
    },
    /// Wait, then say the timer ended (D3962).
    Timer {
        /// What waits.
        kind: ArenaTimer,
        /// The number of the timer.
        generation: u64,
        /// How long.
        delay: Duration,
    },
}

/// The reply of a call that no longer belongs to any epoch (a creation is
/// not tied to a tournament being followed).
const NO_EPOCH: u64 = 0;

fn reply(epoch: u64, request: RequestId, kind: ReplyKind) -> ArenaMessage {
    ArenaMessage::Reply(ArenaReply {
        epoch,
        request,
        at: std::time::Instant::now(),
        kind,
    })
}

/// Maps the failure of a `join`: a 400 with one of the texts of F4 is a
/// refusal, everything else an error (D3907).
fn join_error(error: &mychess_online::Error) -> JoinError {
    match JoinRefusal::from_error(error) {
        Some(refusal) => JoinError::Refused(refusal),
        None => JoinError::Failed(OnlineError::from(error)),
    }
}

/// Runs one tournament command. Reads work without a token (D3904); writes
/// need the connected client and say so when there is none.
///
/// Must run inside a tokio runtime.
#[allow(clippy::too_many_lines)] // one flat arm per command reads best
pub(crate) async fn perform_arena(command: ArenaCommand, hub: &OnlineHub) -> ArenaMessage {
    match command {
        ArenaCommand::Info {
            epoch,
            request,
            base_url,
            id,
            page,
        } => {
            let result = match hub.any_client(&base_url) {
                Ok(client) => client
                    .arena_info(&id, page)
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                Err(error) => Err(error),
            };
            reply(epoch, request, ReplyKind::Info(Box::new(result)))
        }
        ArenaCommand::Join {
            epoch,
            request,
            id,
            params,
            cause,
        } => {
            let result = match hub.client() {
                Some(client) => client
                    .arena_join(&id, params.get())
                    .await
                    .map_err(|e| join_error(&e)),
                None => Err(JoinError::Failed(OnlineError::NoToken)),
            };
            reply(epoch, request, ReplyKind::Joined { cause, result })
        }
        ArenaCommand::Withdraw { epoch, request, id } => {
            let result = match hub.client() {
                Some(client) => client
                    .arena_withdraw(&id)
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                None => Err(OnlineError::NoToken),
            };
            reply(epoch, request, ReplyKind::Withdrawn(result))
        }
        ArenaCommand::Results {
            epoch,
            request,
            base_url,
            id,
            nb,
        } => {
            let result = match hub.any_client(&base_url) {
                Ok(client) => client
                    .arena_results(&id, nb)
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                Err(error) => Err(error),
            };
            reply(epoch, request, ReplyKind::Results(Box::new(result)))
        }
        ArenaCommand::Create { request, setup } => {
            let result = match hub.client() {
                Some(client) => client
                    .arena_create(setup.get())
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                None => Err(OnlineError::NoToken),
            };
            reply(NO_EPOCH, request, ReplyKind::Created(Box::new(result)))
        }
        ArenaCommand::Update {
            epoch,
            request,
            id,
            setup,
            old,
        } => {
            let result = match hub.client() {
                Some(client) => client
                    .arena_update_for(&id, setup.get(), old.get())
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                None => Err(OnlineError::NoToken),
            };
            reply(epoch, request, ReplyKind::Updated(Box::new(result)))
        }
        ArenaCommand::Terminate { epoch, request, id } => {
            let result = match hub.client() {
                Some(client) => client
                    .arena_terminate(&id)
                    .await
                    .map_err(|e| OnlineError::from(&e)),
                None => Err(OnlineError::NoToken),
            };
            reply(epoch, request, ReplyKind::Terminated(result))
        }
        ArenaCommand::Timer {
            kind,
            generation,
            delay,
        } => {
            tokio::time::sleep(delay).await;
            ArenaMessage::Timer {
                kind,
                generation,
                at: std::time::Instant::now(),
            }
        }
    }
}
