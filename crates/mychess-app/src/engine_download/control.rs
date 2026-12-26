//! The progress and the stop request of a running download, shared between
//! the state (which shows them) and the task (which writes them).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

/// What the task is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadPhase {
    /// Receiving the archive.
    Downloading,
    /// Checking and unpacking it.
    Verifying,
}

#[derive(Debug, Default)]
struct Cell {
    done: AtomicU64,
    total: AtomicU64,
    phase: AtomicU8,
    cancelled: AtomicBool,
}

/// Shared handle; clones see the same numbers.
#[derive(Debug, Clone, Default)]
pub struct DownloadControl(Arc<Cell>);

impl PartialEq for DownloadControl {
    fn eq(&self, other: &DownloadControl) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for DownloadControl {}

impl DownloadControl {
    /// A control for a new download.
    #[must_use]
    pub fn new() -> DownloadControl {
        DownloadControl::default()
    }

    /// Asks the task to stop; it deletes its temporaries and answers
    /// `Cancelled`.
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
    }

    /// Whether [`DownloadControl::cancel`] was called.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::Relaxed)
    }

    pub(crate) fn set_progress(&self, done: u64, total: Option<u64>) {
        self.0.done.store(done, Ordering::Relaxed);
        self.0.total.store(total.unwrap_or(0), Ordering::Relaxed);
    }

    pub(crate) fn set_phase(&self, phase: DownloadPhase) {
        self.0.phase.store(phase as u8, Ordering::Relaxed);
    }

    /// Bytes received so far.
    #[must_use]
    pub fn done(&self) -> u64 {
        self.0.done.load(Ordering::Relaxed)
    }

    /// Bytes expected, when the server said.
    #[must_use]
    pub fn total(&self) -> Option<u64> {
        Some(self.0.total.load(Ordering::Relaxed)).filter(|t| *t > 0)
    }

    /// The step the task is in.
    #[must_use]
    pub fn phase(&self) -> DownloadPhase {
        if self.0.phase.load(Ordering::Relaxed) == DownloadPhase::Verifying as u8 {
            DownloadPhase::Verifying
        } else {
            DownloadPhase::Downloading
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clones_share_the_numbers_and_compare_by_identity() {
        let a = DownloadControl::new();
        let b = a.clone();
        a.set_progress(10, Some(40));
        assert_eq!((b.done(), b.total()), (10, Some(40)));
        assert_eq!(a, b);
        assert_ne!(a, DownloadControl::new());
        assert_eq!(a.phase(), DownloadPhase::Downloading);
        b.set_phase(DownloadPhase::Verifying);
        assert_eq!(a.phase(), DownloadPhase::Verifying);
        assert!(!a.is_cancelled());
        b.cancel();
        assert!(a.is_cancelled());
        a.set_progress(5, None);
        assert_eq!(a.total(), None);
    }
}
