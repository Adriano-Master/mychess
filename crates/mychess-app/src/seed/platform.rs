//! The only platform-specific part of the seeds: file permissions (D4007).

use std::io;
use std::path::Path;

/// Gives a copied seed file its final permissions: `0o755` for an executable
/// and `0o644` for data on Unix; nothing on other systems, where the file
/// system has no execute bit.
#[cfg(unix)]
pub(crate) fn set_permissions(path: &Path, executable: bool) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = if executable { 0o755 } else { 0o644 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

/// See the Unix version: nothing to do here.
#[cfg(not(unix))]
pub(crate) fn set_permissions(_path: &Path, _executable: bool) -> io::Result<()> {
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn executables_get_755_and_data_644() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let file = tmp.path().join("f");
        std::fs::write(&file, b"x").expect("write");
        set_permissions(&file, true).expect("exec");
        let mode = std::fs::metadata(&file).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        set_permissions(&file, false).expect("data");
        let mode = std::fs::metadata(&file).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o644);
    }
}
