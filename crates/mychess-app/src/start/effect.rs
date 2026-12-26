//! The effect of the start-up: the blocking disk work of the first run.

use std::path::PathBuf;

use super::dirs::config_dir;
use super::folders::{FolderReport, engine_folder, find_bundled_engines, prepare_user_folder};
use super::message::StartMessage;
use crate::engine_download::{
    DownloadControl, EngineDownloadError, download_engine, engine_source,
};
use crate::error::RequestId;
use crate::message::Message;
use crate::seed::{REGISTRY_FILE, SeedMode, install_seeds, locate_seeds};

/// Disk work of the start-up, run by [`perform`](crate::perform).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartEffect {
    /// Creates the `MyChess` folder and looks for engines in it; answers
    /// [`StartMessage::Prepared`].
    PrepareFolder {
        /// The request.
        request: RequestId,
        /// The `MyChess` folder.
        root: PathBuf,
    },
    /// Downloads, verifies and installs the engine under `root/Engine/`;
    /// answers [`StartMessage::EngineDownloaded`]. Started only by the user.
    DownloadEngine {
        /// The request.
        request: RequestId,
        /// The `MyChess` folder.
        root: PathBuf,
        /// Progress and cancellation, shared with the state.
        control: DownloadControl,
    },
}

/// Runs an effect on a blocking thread.
pub(crate) async fn perform(effect: StartEffect) -> Message {
    match effect {
        StartEffect::PrepareFolder { request, root } => {
            let fallback = root.clone();
            let report = tokio::task::spawn_blocking(move || prepare_and_seed(&root))
                .await
                .unwrap_or_else(|_| FolderReport {
                    root: fallback.clone(),
                    created: Vec::new(),
                    existing: Vec::new(),
                    problems: vec![super::FolderProblem::CreateFailed {
                        path: fallback,
                        kind: std::io::ErrorKind::Other,
                    }],
                    engines: Vec::new(),
                    seeds: crate::seed::SeedReport::default(),
                });
            Message::Start(StartMessage::Prepared {
                request,
                report: Box::new(report),
            })
        }
        StartEffect::DownloadEngine {
            request,
            root,
            control,
        } => {
            let result = match engine_source() {
                Some(source) => download_engine(&root, source, &control).await,
                None => Err(EngineDownloadError::Unsupported),
            };
            Message::Start(StartMessage::EngineDownloaded { request, result })
        }
    }
}

/// Creates the folders, then copies the example content of the package into
/// them (when the package has any) and looks for the engines again, so the
/// one just copied is found. A failed copy is in the report, not an error.
fn prepare_and_seed(root: &std::path::Path) -> FolderReport {
    let registry = config_dir().map(|dir| dir.join(REGISTRY_FILE));
    prepare_and_seed_with(root, locate_seeds().as_deref(), registry.as_deref())
}

/// [`prepare_and_seed`] with the seeds directory and the registry given.
fn prepare_and_seed_with(
    root: &std::path::Path,
    seeds: Option<&std::path::Path>,
    registry: Option<&std::path::Path>,
) -> FolderReport {
    let mut report = prepare_user_folder(root);
    let Some(seeds) = seeds.filter(|_| report.is_complete()) else {
        return report;
    };
    report.seeds = install_seeds(root, seeds, registry, SeedMode::FirstRun);
    if !report.seeds.installed.is_empty() {
        report.engines = find_bundled_engines(&engine_folder(root));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeds(base: &std::path::Path, engine_size: usize) -> PathBuf {
        let dir = base.join("seeds");
        std::fs::create_dir_all(dir.join("sf")).expect("mkdir");
        std::fs::write(dir.join("sf").join("stockfish"), vec![b'x'; 5]).expect("write");
        let manifest = format!(
            "format = 1\n[[seed]]\nid = \"stockfish\"\nversion = \"19\"\nkind = \"engine\"\n\
             dest = \"Engine/stockfish\"\nsource = \"sf\"\n[[seed.file]]\nname = \"stockfish\"\n\
             size = {engine_size}\nexecutable = true\n"
        );
        std::fs::write(dir.join("manifest.toml"), manifest).expect("manifest");
        dir
    }

    #[test]
    fn the_copied_engine_is_found_in_the_same_report() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("MyChess");
        let dir = seeds(tmp.path(), 5);
        let registry = tmp.path().join("cfg").join("seed.toml");
        let report = prepare_and_seed_with(&root, Some(&dir), Some(&registry));
        assert!(
            report.is_complete() && report.seeds.problems.is_empty(),
            "{report:?}"
        );
        assert_eq!(report.seeds.installed.len(), 1);
        assert_eq!(report.engines.len(), 1, "{:?}", report.engines);
        assert!(report.engines[0].path.ends_with("stockfish"));
        // Again: nothing new, the engine is still found.
        let again = prepare_and_seed_with(&root, Some(&dir), Some(&registry));
        assert!(again.seeds.is_quiet());
        assert_eq!(again.engines.len(), 1);
    }

    #[test]
    fn a_failed_copy_is_a_warning_and_the_folders_are_still_there() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("MyChess");
        let dir = seeds(tmp.path(), 999);
        let report = prepare_and_seed_with(&root, Some(&dir), None);
        assert!(report.is_complete());
        assert_eq!(report.seeds.problems.len(), 1);
        assert!(root.join("Engine").is_dir() && root.join("Books").is_dir());
    }

    #[test]
    fn without_seeds_it_is_only_the_folders() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("MyChess");
        let report = prepare_and_seed_with(&root, None, None);
        assert!(report.is_complete() && report.seeds.is_quiet());
    }
}
