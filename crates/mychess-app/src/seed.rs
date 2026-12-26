//! The initial content of the `MyChess` folder (spec M9-4a, D4002-D4008):
//! the packaged engine, an example database and an opening book are copied
//! on the first run, and never over anything the user has.
//!
//! - [`SeedManifest`]: `manifest.toml`, written by the packaging scripts next
//!   to the seed files (`share/mychess/seeds/`).
//! - [`SeedRegistry`]: `seed.toml` in the configuration directory, what was
//!   installed. A seed in it is never installed again, even if the user
//!   deleted or changed the files (D4004).
//! - [`install_seeds`]: the blocking copy. Each file goes to a temporary in
//!   the same directory, is compared with the source, and is published
//!   without replacing an existing file. The files of one seed (the three of
//!   an SI4 database) enter together or not at all (D4006).
//! - [`locate_seeds`]: where the seeds are (`$MYCHESS_SEEDS`, or next to the
//!   executable); without them nothing happens (D4015).
//!
//! SHA-256 of the manifest (D4003) is not used: the copy is verified byte by
//! byte against the source, and the integrity of the package itself is the
//! job of `SHA256SUMS` (see the report of the M9-4 distribution slice).

mod install;
mod manifest;
pub(crate) mod platform;
mod registry;
mod resources;

pub(crate) use install::publish_no_clobber;
pub use install::{
    InstalledSeed, SeedMode, SeedProblem, SeedProblemKind, SeedReport, install_seeds,
};
pub use manifest::{MANIFEST_FILE, SeedEntry, SeedFile, SeedKind, SeedManifest, SeedManifestError};
pub use registry::{REGISTRY_FILE, RegisteredSeed, SeedRegistry};
pub use resources::{SEEDS_ENV, locate_seeds, seeds_dir};
