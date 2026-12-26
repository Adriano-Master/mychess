//! The blocking work of the header search (what `perform` runs on a blocking
//! thread; `update` never calls it).

use std::path::Path;

use mychess_db::saved_search::{load_file, save};
use mychess_db::si4::NameKind;
use mychess_db::{
    AnySsoReport, Filter, HeaderSearch, PlayerStats, SavedSearchError, TitleProvider,
    import_any_sso, search_header,
};

use super::message::{
    HeaderDone, HeaderFailure, HeaderSavedCommand, HeaderSavedFailure, HeaderSavedOutcome,
};
use crate::bases::{OpenControl, SharedSource};
use crate::spelling_ui::{Shared, SharedSpelling};
use crate::tree::LockingSource;

/// Runs the search over `source` on a copy of `filter`. The database is locked
/// for each record, never for the whole scan, so the list and the tree can be
/// drawn meanwhile. A stop leaves `report.interrupted` set and the filter as
/// it was (D328, D4720).
///
/// `stats` gives the fallback Elo of the players; without it they are counted
/// here. `spelling` gives the titles of the players (D4709).
pub(crate) fn run_search(
    source: SharedSource,
    mut filter: Filter,
    query: &HeaderSearch,
    stats: Option<&Shared<PlayerStats>>,
    spelling: Option<&SharedSpelling>,
    control: &OpenControl,
) -> Result<HeaderDone, HeaderFailure> {
    let mut db = LockingSource::new(source);
    let own;
    let stats: &PlayerStats = if let Some(shared) = stats {
        shared
    } else {
        own = PlayerStats::from_database(&db);
        &own
    };
    let titles: Option<&dyn TitleProvider> =
        spelling.map(|set| set.checker(NameKind::Player) as &dyn TitleProvider);
    let mut progress = control.reporter();
    let cancel = control.token();
    let report = search_header(
        &mut db,
        query,
        &mut filter,
        stats,
        titles,
        &mut progress,
        &cancel,
    )
    .map_err(HeaderFailure::Search)?;
    Ok(HeaderDone { filter, report })
}

/// Runs one operation on the saved searches (`dir` is the folder to save in).
pub(crate) fn run_saved(
    dir: Option<&Path>,
    command: HeaderSavedCommand,
) -> Result<HeaderSavedOutcome, HeaderSavedFailure> {
    let fail = |e: SavedSearchError| {
        tracing::warn!(error = %e, "header saved search operation failed");
        HeaderSavedFailure::from_error(&e)
    };
    match command {
        HeaderSavedCommand::Save(saved) => {
            let dir = dir.ok_or(HeaderSavedFailure::Io)?;
            save(dir, &saved).map_err(fail)?;
            Ok(HeaderSavedOutcome::Saved(saved.name))
        }
        HeaderSavedCommand::OpenFile(path) => {
            let is_sso = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("sso"));
            if !is_sso {
                let saved = load_file(&path).map_err(fail)?;
                return Ok(HeaderSavedOutcome::Opened {
                    search: Box::new(saved.search),
                    warnings: 0,
                });
            }
            match import_any_sso(&path).map_err(fail)? {
                AnySsoReport::Header(report) => Ok(HeaderSavedOutcome::Opened {
                    warnings: count(report.warnings.len(), report.warnings_dropped),
                    search: Box::new(report.search),
                }),
                AnySsoReport::Material(report) => Ok(HeaderSavedOutcome::Material {
                    warnings: count(report.warnings.len(), report.warnings_dropped),
                    search: Box::new(report.search),
                }),
                _ => Err(HeaderSavedFailure::UnsupportedType),
            }
        }
    }
}

fn count(kept: usize, dropped: u64) -> usize {
    kept.saturating_add(usize::try_from(dropped).unwrap_or(usize::MAX))
}
