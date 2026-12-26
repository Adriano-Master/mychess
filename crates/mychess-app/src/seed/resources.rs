//! Where the seed files are (D4015, D4022).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::manifest::MANIFEST_FILE;

/// Environment variable that names the seeds directory explicitly (used by
/// `cargo xtask seed` and by whoever compiles the program).
pub const SEEDS_ENV: &str = "MYCHESS_SEEDS";

/// The seeds directory for an executable in `exe_dir`: `explicit` (the
/// variable) wins; then `<exe_dir>/share/mychess/seeds` (the `.tar.gz`) and
/// `<exe_dir>/../share/mychess/seeds` (`/usr/bin` of the `.deb`,
/// `$APPDIR/usr/bin` of the `AppImage`). Only a folder that has the manifest
/// counts. Reads the file system for the checks only.
#[must_use]
pub fn seeds_dir(exe_dir: Option<&Path>, explicit: Option<&OsStr>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(explicit) = explicit.filter(|v| !v.is_empty()) {
        candidates.push(PathBuf::from(explicit));
    }
    if let Some(dir) = exe_dir {
        let tail = |base: &Path| base.join("share").join("mychess").join("seeds");
        candidates.push(tail(dir));
        if let Some(parent) = dir.parent() {
            candidates.push(tail(parent));
        }
    }
    candidates
        .into_iter()
        .find(|dir| dir.join(MANIFEST_FILE).is_file())
}

/// [`seeds_dir`] for the running program (the real executable, links
/// resolved, and `$MYCHESS_SEEDS`).
#[must_use]
pub fn locate_seeds() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.canonicalize().ok())
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    seeds_dir(exe_dir.as_deref(), std::env::var_os(SEEDS_ENV).as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_seeds(base: &Path) -> PathBuf {
        let dir = base.join("share").join("mychess").join("seeds");
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::write(dir.join(MANIFEST_FILE), "format = 1\n").expect("write");
        dir
    }

    #[test]
    fn finds_next_to_the_executable_and_one_level_up() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let beside = tmp.path().join("pkg");
        let want = make_seeds(&beside);
        assert_eq!(seeds_dir(Some(&beside), None), Some(want));

        let prefix = tmp.path().join("usr");
        let want = make_seeds(&prefix);
        let bin = prefix.join("bin");
        std::fs::create_dir_all(&bin).expect("mkdir");
        assert_eq!(seeds_dir(Some(&bin), None), Some(want));
    }

    #[test]
    fn the_variable_wins_and_a_folder_without_manifest_does_not_count() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let beside = tmp.path().join("pkg");
        make_seeds(&beside);
        let explicit = tmp.path().join("my seeds é");
        std::fs::create_dir_all(&explicit).expect("mkdir");
        assert_eq!(
            seeds_dir(Some(&beside), Some(explicit.as_os_str())),
            seeds_dir(Some(&beside), None),
            "no manifest there: falls through"
        );
        std::fs::write(explicit.join(MANIFEST_FILE), "format = 1\n").expect("write");
        assert_eq!(
            seeds_dir(Some(&beside), Some(explicit.as_os_str())),
            Some(explicit)
        );
        assert_eq!(seeds_dir(None, None), None);
        assert_eq!(seeds_dir(None, Some(OsStr::new(""))), None);
    }
}
