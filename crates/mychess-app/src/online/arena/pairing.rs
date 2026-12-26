//! The schedule of the pairing registration and of the polling (spec m8-13,
//! D3912, D3930).
//!
//! Everything here is pure: constants and decisions taken from the state the
//! server last described plus an [`Instant`] handed in. Nothing reads the
//! clock, opens a connection or allocates per call.

use std::time::{Duration, Instant};

use mychess_online::models::ArenaStatus;

/// How often the user is registered for a pairing while waiting
/// (D3912(ii)).
pub const PAIR_INTERVAL: Duration = Duration::from_secs(50);

/// How long after a game ends the user is registered again (D3912(i)): the
/// server still believes he is playing for a moment.
pub const PAIR_AFTER_GAME: Duration = Duration::from_secs(3);

/// How long before the start of the tournament the registration begins
/// (D3912(iii)), in seconds.
pub const PAIR_LEAD_SECS: u32 = 120;

/// How long a `join` may stay in flight before the panel stops saying
/// "joining" (D3912).
pub const JOIN_WATCHDOG: Duration = Duration::from_secs(30);

/// The window of the local `join` budget (D3912).
pub const JOIN_WINDOW: Duration = Duration::from_secs(600);

/// Most `join` calls inside [`JOIN_WINDOW`]; the server allows 30 (D3912).
pub const MAX_JOINS: usize = 20;

/// Failures in a row before the panel warns (D3912).
pub const JOIN_FAILURE_WARNING: u8 = 3;

/// Poll interval with the tournament running (D3930).
pub const POLL_ACTIVE: Duration = Duration::from_secs(15);

/// Poll interval while the user plays a game of the tournament (D3930).
pub const POLL_IN_GAME: Duration = Duration::from_secs(60);

/// Poll interval before the start, while more than [`POLL_NEAR_START_SECS`]
/// are left (D3930).
pub const POLL_BEFORE_START: Duration = Duration::from_secs(30);

/// Below this many seconds to the start the poll goes to [`POLL_ACTIVE`].
pub const POLL_NEAR_START_SECS: u32 = 120;

/// Shortest wait between two manual refreshes (D3930).
pub const REFRESH_MIN: Duration = Duration::from_secs(5);

/// How long the panel waits without a game before it says that other players
/// may be missing (spec 3.7).
pub const LONELY_WAIT: Duration = Duration::from_secs(120);

/// What the schedule needs to know about the tournament and the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Situation {
    /// Where the tournament is.
    pub status: ArenaStatus,
    /// Seconds to the start, as the **server** counts them (D1334).
    pub seconds_to_start: Option<u32>,
    /// The server closed the pairings (the last minutes).
    pub pairings_closed: bool,
    /// The user is registered and not paused.
    pub active: bool,
    /// A game of the user is on.
    pub in_game: bool,
    /// The panel is in the layout.
    pub panel_open: bool,
    /// The stream of the events is being reopened: nothing is scheduled
    /// until it is back (D3923).
    pub reconnecting: bool,
}

impl Situation {
    /// How long until the tournament is asked about again; `None` stops the
    /// polling (D3930).
    #[must_use]
    pub fn poll_interval(self) -> Option<Duration> {
        if self.reconnecting || self.status == ArenaStatus::Finished {
            return None;
        }
        // Nothing to show and nothing at stake: no call at all.
        if !self.panel_open && !self.active {
            return None;
        }
        if self.in_game {
            return Some(POLL_IN_GAME);
        }
        if self.status == ArenaStatus::Created {
            let far = self
                .seconds_to_start
                .is_none_or(|secs| secs > POLL_NEAR_START_SECS);
            return Some(if far { POLL_BEFORE_START } else { POLL_ACTIVE });
        }
        Some(POLL_ACTIVE)
    }

    /// Whether the user may be registered for a pairing now (D3912): active,
    /// no game on, pairings open, the tournament not finished and, before the
    /// start, within [`PAIR_LEAD_SECS`].
    #[must_use]
    pub fn may_register(self) -> bool {
        if !self.active || self.in_game || self.pairings_closed || self.reconnecting {
            return false;
        }
        match self.status {
            ArenaStatus::Started => true,
            ArenaStatus::Created => self
                .seconds_to_start
                .is_some_and(|secs| secs <= PAIR_LEAD_SECS),
            // Finished, Unknown, or a status the server has not taught us:
            // nothing is risked.
            _ => false,
        }
    }
}

/// The local budget of `join` calls: at most [`MAX_JOINS`] inside
/// [`JOIN_WINDOW`], so a loop of retries never reaches the limit of the
/// server (D3912).
#[derive(Debug, Default, Clone)]
pub struct JoinBudget {
    /// The instants of the calls still inside the window, oldest first.
    calls: Vec<Instant>,
}

impl JoinBudget {
    /// An empty budget.
    #[must_use]
    pub fn new() -> JoinBudget {
        JoinBudget { calls: Vec::new() }
    }

    fn forget_old(&mut self, now: Instant) {
        self.calls
            .retain(|at| now.saturating_duration_since(*at) < JOIN_WINDOW);
    }

    /// Whether a call may be made at `now`.
    #[must_use]
    pub fn allows(&self, now: Instant) -> bool {
        self.calls
            .iter()
            .filter(|at| now.saturating_duration_since(**at) < JOIN_WINDOW)
            .count()
            < MAX_JOINS
    }

    /// Records a call made at `now` and drops the ones that left the window.
    pub fn record(&mut self, now: Instant) {
        self.forget_old(now);
        if self.calls.len() < MAX_JOINS {
            self.calls.push(now);
        }
    }

    /// How many calls are left in the window at `now`.
    #[must_use]
    pub fn left(&self, now: Instant) -> usize {
        MAX_JOINS.saturating_sub(
            self.calls
                .iter()
                .filter(|at| now.saturating_duration_since(**at) < JOIN_WINDOW)
                .count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn situation() -> Situation {
        Situation {
            status: ArenaStatus::Started,
            seconds_to_start: None,
            pairings_closed: false,
            active: true,
            in_game: false,
            panel_open: true,
            reconnecting: false,
        }
    }

    #[test]
    fn the_poll_interval_follows_the_state_of_the_tournament() {
        let running = situation();
        assert_eq!(running.poll_interval(), Some(POLL_ACTIVE));
        assert_eq!(
            Situation {
                in_game: true,
                ..running
            }
            .poll_interval(),
            Some(POLL_IN_GAME)
        );
        assert_eq!(
            Situation {
                status: ArenaStatus::Created,
                seconds_to_start: Some(600),
                ..running
            }
            .poll_interval(),
            Some(POLL_BEFORE_START)
        );
        assert_eq!(
            Situation {
                status: ArenaStatus::Created,
                seconds_to_start: Some(30),
                ..running
            }
            .poll_interval(),
            Some(POLL_ACTIVE)
        );
        assert_eq!(
            Situation {
                status: ArenaStatus::Finished,
                ..running
            }
            .poll_interval(),
            None
        );
        assert_eq!(
            Situation {
                reconnecting: true,
                ..running
            }
            .poll_interval(),
            None
        );
        assert_eq!(
            Situation {
                panel_open: false,
                active: false,
                ..running
            }
            .poll_interval(),
            None
        );
        // Not watching but registered: the next game must still arrive.
        assert_eq!(
            Situation {
                panel_open: false,
                ..running
            }
            .poll_interval(),
            Some(POLL_ACTIVE)
        );
    }

    #[test]
    fn the_registration_only_happens_when_a_pairing_can_come() {
        let running = situation();
        assert!(running.may_register());
        for blocked in [
            Situation {
                active: false,
                ..running
            },
            Situation {
                in_game: true,
                ..running
            },
            Situation {
                pairings_closed: true,
                ..running
            },
            Situation {
                reconnecting: true,
                ..running
            },
            Situation {
                status: ArenaStatus::Finished,
                ..running
            },
            Situation {
                status: ArenaStatus::Unknown,
                ..running
            },
            // Created and still far from the start.
            Situation {
                status: ArenaStatus::Created,
                seconds_to_start: Some(PAIR_LEAD_SECS + 1),
                ..running
            },
            // Created without a countdown: nothing says it is close.
            Situation {
                status: ArenaStatus::Created,
                seconds_to_start: None,
                ..running
            },
        ] {
            assert!(!blocked.may_register(), "{blocked:?}");
        }
        assert!(
            Situation {
                status: ArenaStatus::Created,
                seconds_to_start: Some(PAIR_LEAD_SECS),
                ..running
            }
            .may_register()
        );
    }

    #[test]
    fn the_join_budget_allows_twenty_calls_in_ten_minutes() {
        let start = Instant::now();
        let mut budget = JoinBudget::new();
        for i in 0..MAX_JOINS {
            let at = start + Duration::from_secs(i as u64);
            assert!(budget.allows(at), "call {i}");
            budget.record(at);
        }
        let at = start + Duration::from_secs(MAX_JOINS as u64);
        assert!(!budget.allows(at));
        assert_eq!(budget.left(at), 0);
        // The window slides: a call leaves it as soon as it is older than
        // ten minutes.
        let one_left = start + JOIN_WINDOW;
        assert!(budget.allows(one_left));
        assert_eq!(budget.left(one_left), 1);
        let all_gone = start + JOIN_WINDOW + Duration::from_secs(MAX_JOINS as u64);
        assert_eq!(budget.left(all_gone), MAX_JOINS);
    }
}
