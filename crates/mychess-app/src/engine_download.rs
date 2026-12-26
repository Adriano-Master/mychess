//! Downloading an engine on request (spec M9-4, owner decision of 2026-12-24).
//!
//! The package does not carry Stockfish (103 MB because of its neural
//! network). The welcome offers to download it, **only when the user presses
//! the button**, after saying what it is, where it comes from, its license
//! and its size. Nothing here runs by itself.
//!
//! Safety, in order, and none of it optional:
//! 1. The address and the expected SHA-256 and sizes come from one table,
//!    the `sources` module; the link must be `https`.
//! 2. The archive goes to a temporary file in the destination folder; its
//!    size and SHA-256 must be the pinned ones **before** anything is read
//!    from it.
//! 3. The program is extracted to another temporary, and its own SHA-256 is
//!    checked too. On any mismatch every temporary is deleted and the user is
//!    told; the program is never made executable and never retried silently.
//! 4. Only then is it given the execute permission and moved into place
//!    without replacing an existing file.
//!
//! The request carries only the generic client name `MyChess`.

mod control;
mod install;
mod sources;
mod tar;

pub use control::{DownloadControl, DownloadPhase};
pub use install::{EngineDownloadError, InstalledEngine, download_engine};
pub use sources::{EngineSource, engine_source, sources};
