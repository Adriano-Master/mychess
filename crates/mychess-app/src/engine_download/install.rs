//! The download pipeline (see the module documentation for the safety rules).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use mychess_online::download::{DownloadError, download_file, sha256_file};

use super::control::{DownloadControl, DownloadPhase};
use super::sources::EngineSource;
use super::tar::{TarError, extract_member};
use crate::seed::platform::set_permissions;
use crate::seed::publish_no_clobber;
use crate::start::{SUBFOLDERS, child_dir};

/// Why the engine was not installed. Whatever was written is deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EngineDownloadError {
    /// This system has no engine to offer.
    Unsupported,
    /// No connection, interrupted, or timed out.
    Network(String),
    /// The server answered with an error status.
    Status(u16),
    /// The user cancelled.
    Cancelled,
    /// The size or the SHA-256 is not the expected one: the file was deleted
    /// and **not** used.
    Mismatch,
    /// The archive is damaged or does not hold the program.
    Corrupt,
    /// A folder or file could not be written.
    Io(ErrorKind),
}

impl EngineDownloadError {
    /// The Fluent key of the message for the user.
    #[must_use]
    pub fn message_key(&self) -> &'static str {
        match self {
            EngineDownloadError::Unsupported => "engine-download-error-unsupported",
            EngineDownloadError::Network(_) => "engine-download-error-network",
            EngineDownloadError::Status(_) => "engine-download-error-status",
            EngineDownloadError::Cancelled => "engine-download-error-cancelled",
            EngineDownloadError::Mismatch => "engine-download-error-mismatch",
            EngineDownloadError::Corrupt => "engine-download-error-corrupt",
            EngineDownloadError::Io(_) => "engine-download-error-io",
        }
    }
}

impl From<DownloadError> for EngineDownloadError {
    fn from(error: DownloadError) -> EngineDownloadError {
        match error {
            DownloadError::InsecureUrl => EngineDownloadError::Unsupported,
            DownloadError::Network(why) => EngineDownloadError::Network(why),
            DownloadError::Status(code) => EngineDownloadError::Status(code),
            DownloadError::TooLarge => EngineDownloadError::Mismatch,
            DownloadError::Cancelled => EngineDownloadError::Cancelled,
            DownloadError::Io(kind) => EngineDownloadError::Io(kind),
        }
    }
}

impl From<TarError> for EngineDownloadError {
    fn from(error: TarError) -> EngineDownloadError {
        match error {
            TarError::Corrupt | TarError::NotFound => EngineDownloadError::Corrupt,
            TarError::Cancelled => EngineDownloadError::Cancelled,
            TarError::Io(kind) => EngineDownloadError::Io(kind),
        }
    }
}

fn io(error: &std::io::Error) -> EngineDownloadError {
    EngineDownloadError::Io(error.kind())
}

/// What a successful call leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledEngine {
    /// The program, ready to run.
    pub path: PathBuf,
    /// `true` when it was already there and nothing was downloaded.
    pub already_there: bool,
}

/// Temporaries of one run, deleted when it ends however it ends.
struct Temps(Vec<PathBuf>);

impl Drop for Temps {
    fn drop(&mut self) {
        for path in &self.0 {
            drop(std::fs::remove_file(path));
        }
    }
}

/// Downloads, verifies and installs `source` under `root/Engine/<folder>/`.
///
/// Never overwrites: a program already at the destination is reported as
/// [`InstalledEngine::already_there`] without touching the network.
///
/// # Errors
/// [`EngineDownloadError`]; the folder is left as it was found (a new empty
/// folder may remain).
pub async fn download_engine(
    root: &Path,
    source: &EngineSource,
    control: &DownloadControl,
) -> Result<InstalledEngine, EngineDownloadError> {
    download_engine_from(root, source, source.url, control).await
}

/// [`download_engine`] with the address given (tests point it at a local
/// server; the real one always passes `source.url`).
pub(crate) async fn download_engine_from(
    root: &Path,
    source: &EngineSource,
    url: &str,
    control: &DownloadControl,
) -> Result<InstalledEngine, EngineDownloadError> {
    let dir = child_dir(&child_dir(root, SUBFOLDERS[0]), source.folder);
    let exe = dir.join(source.exe_name);
    if exe.symlink_metadata().is_ok() {
        return Ok(InstalledEngine {
            path: exe,
            already_there: true,
        });
    }
    std::fs::create_dir_all(&dir).map_err(|e| io(&e))?;
    let archive = dir.join(".download.mychess-tmp");
    // A leftover of an interrupted run has our own name.
    drop(std::fs::remove_file(&archive));
    let mut temps = Temps(vec![archive.clone()]);

    control.set_phase(DownloadPhase::Downloading);
    let progress = control.clone();
    let stop = control.clone();
    download_file(
        url,
        &archive,
        source.archive_size,
        move |done, total| progress.set_progress(done, total),
        move || stop.is_cancelled(),
    )
    .await?;

    control.set_phase(DownloadPhase::Verifying);
    let source = *source;
    let control = control.clone();
    tokio::task::spawn_blocking(move || {
        install_from_archive(&dir, &archive, &source, &control, &mut temps)
    })
    .await
    .map_err(|_| EngineDownloadError::Io(ErrorKind::Other))?
}

/// The blocking half: check the archive, take the program out, check it,
/// make it executable, move it into place.
fn install_from_archive(
    dir: &Path,
    archive: &Path,
    source: &EngineSource,
    control: &DownloadControl,
    temps: &mut Temps,
) -> Result<InstalledEngine, EngineDownloadError> {
    let cancelled = || control.is_cancelled();
    // 1. The archive is what we pinned, before any byte of it is read.
    let size = std::fs::metadata(archive).map_err(|e| io(&e))?.len();
    if size != source.archive_size
        || sha256_file(archive).map_err(|e| io(&e))? != source.archive_sha256
    {
        return Err(EngineDownloadError::Mismatch);
    }
    if cancelled() {
        return Err(EngineDownloadError::Cancelled);
    }
    // 2. The program, and its own hash.
    let part = dir.join(format!(".{}.mychess-tmp", source.exe_name));
    drop(std::fs::remove_file(&part));
    temps.0.push(part.clone());
    let (len, hash) = extract_member(
        archive,
        source.member,
        &part,
        source.binary_size,
        &cancelled,
    )?;
    if len != source.binary_size || hash != source.binary_sha256 {
        return Err(EngineDownloadError::Mismatch);
    }
    // 3. Licence, authors and where it came from (covered by the archive hash).
    let mut extras: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (member, name) in source.extras {
        let tmp = dir.join(format!(".{name}.mychess-tmp"));
        drop(std::fs::remove_file(&tmp));
        temps.0.push(tmp.clone());
        match extract_member(archive, member, &tmp, 4 * 1024 * 1024, &cancelled) {
            Ok(_) => extras.push((tmp, dir.join(name))),
            Err(TarError::Cancelled) => return Err(EngineDownloadError::Cancelled),
            // A missing licence file does not make the program unsafe, but
            // the user is told through the SOURCE.txt below.
            Err(_) => {}
        }
    }
    let note = dir.join(".SOURCE.txt.mychess-tmp");
    drop(std::fs::remove_file(&note));
    temps.0.push(note.clone());
    std::fs::write(&note, source_text(source)).map_err(|e| io(&e))?;
    extras.push((note, dir.join("SOURCE.txt")));
    // 4. Only now: permission, then the final name, without replacing.
    set_permissions(&part, true).map_err(|e| io(&e))?;
    let exe = dir.join(source.exe_name);
    publish_no_clobber(&part, &exe).map_err(|e| io(&e))?;
    for (tmp, target) in extras {
        // Best effort: the user may have a file with that name.
        drop(publish_no_clobber(&tmp, &target));
    }
    Ok(InstalledEngine {
        path: exe,
        already_there: false,
    })
}

fn source_text(source: &EngineSource) -> String {
    format!(
        "{name} {version}\n\n\
         Downloaded by MyChess at the request of the user, unmodified.\n\
         License: {license}. Authors: {authors}.\n\
         Project: {home}\n\
         Source code: {src}\n\
         Archive: {url}\n\
         Archive SHA-256 (checked): {archive}\n\
         Program SHA-256 (checked): {binary}\n",
        name = source.name,
        version = source.version,
        license = source.license,
        authors = source.authors,
        home = source.home_url,
        src = source.source_url,
        url = source.url,
        archive = source.archive_sha256,
        binary = source.binary_sha256,
    )
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use mychess_online::download::Sha256;

    use super::super::tar::tests::make_archive;
    use super::*;

    fn hex(data: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(data);
        h.finish_hex()
    }

    /// A source for a fake archive, as leaked statics (tests only).
    fn fake_source(archive: &Path, program: &[u8]) -> EngineSource {
        let bytes = std::fs::read(archive).expect("read");
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        EngineSource {
            id: "fake",
            name: "Fake",
            version: "1",
            authors: "nobody",
            license: "GPL-3.0-or-later",
            home_url: "https://example.org/",
            source_url: "https://example.org/src",
            url: "https://example.org/fake.tar.gz",
            archive_size: bytes.len() as u64,
            archive_sha256: leak(hex(&bytes)),
            member: "fake/prog",
            binary_size: program.len() as u64,
            binary_sha256: leak(hex(program)),
            extras: &[("fake/Copying.txt", "LICENSE-fake.txt")],
            folder: "fake-1",
            exe_name: "fake",
        }
    }

    /// Serves `body` to every connection on a loopback port, from a thread.
    fn serve(body: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut socket) = stream else { return };
                let mut buf = [0u8; 4096];
                drop(socket.read(&mut buf));
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                drop(socket.write_all(head.as_bytes()));
                drop(socket.write_all(&body));
            }
        });
        format!("http://{addr}/fake.tar.gz")
    }

    const PROGRAM: &[u8] = b"#!/bin/sh\necho fake engine\n";

    struct Rig {
        _tmp: tempfile::TempDir,
        root: PathBuf,
        source: EngineSource,
        url: String,
    }

    fn rig(tamper: impl FnOnce(&mut Vec<u8>)) -> Rig {
        let tmp = tempfile::tempdir().expect("tempdir");
        let archive = tmp.path().join("fake.tar.gz");
        make_archive(
            &archive,
            &[("fake/prog", PROGRAM), ("fake/Copying.txt", b"GPL text")],
        );
        let source = fake_source(&archive, PROGRAM);
        let mut served = std::fs::read(&archive).expect("read");
        tamper(&mut served);
        Rig {
            url: serve(served),
            root: tmp.path().join("Meu Usuário").join("MyChess"),
            source,
            _tmp: tmp,
        }
    }

    fn leftovers(root: &Path) -> Vec<PathBuf> {
        let dir = root.join("Engine").join("fake-1");
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().ends_with(".mychess-tmp"))
            .collect()
    }

    #[tokio::test]
    async fn installs_a_verified_executable_with_its_licence_and_note() {
        let rig = rig(|_| {});
        let control = DownloadControl::new();
        let done = download_engine_from(&rig.root, &rig.source, &rig.url, &control)
            .await
            .expect("installed");
        assert!(!done.already_there);
        let dir = rig.root.join("Engine").join("fake-1");
        assert_eq!(done.path, dir.join("fake"));
        assert_eq!(std::fs::read(&done.path).expect("r"), PROGRAM);
        assert_eq!(
            std::fs::read(dir.join("LICENSE-fake.txt")).expect("r"),
            b"GPL text"
        );
        let note = std::fs::read_to_string(dir.join("SOURCE.txt")).expect("note");
        assert!(note.contains("GPL-3.0-or-later") && note.contains(rig.source.binary_sha256));
        assert!(leftovers(&rig.root).is_empty());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&done.path)
                .expect("meta")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o755);
        }
        assert_eq!(control.phase(), DownloadPhase::Verifying);
        assert!(control.done() > 0);
    }

    #[tokio::test]
    async fn a_second_call_does_not_download_again_nor_touch_the_file() {
        let rig = rig(|_| {});
        let control = DownloadControl::new();
        drop(download_engine_from(&rig.root, &rig.source, &rig.url, &control).await);
        let exe = rig.root.join("Engine/fake-1/fake");
        std::fs::write(&exe, b"user changed").expect("edit");
        // A dead address: any network use would fail.
        let again =
            download_engine_from(&rig.root, &rig.source, "http://127.0.0.1:9/x", &control).await;
        assert_eq!(again.map(|i| i.already_there), Ok(true));
        assert_eq!(std::fs::read(&exe).expect("r"), b"user changed");
    }

    #[tokio::test]
    async fn a_tampered_archive_is_deleted_and_nothing_is_installed() {
        // Same length, one byte changed: the size passes, the hash does not.
        let rig = rig(|bytes| {
            let at = bytes.len() / 2;
            bytes[at] ^= 0xff;
        });
        let result =
            download_engine_from(&rig.root, &rig.source, &rig.url, &DownloadControl::new()).await;
        assert_eq!(result, Err(EngineDownloadError::Mismatch));
        let dir = rig.root.join("Engine").join("fake-1");
        assert_eq!(
            std::fs::read_dir(&dir).expect("dir").count(),
            0,
            "nothing left"
        );
    }

    #[tokio::test]
    async fn a_program_whose_own_hash_differs_is_refused() {
        // A good archive (hash pinned) but a pinned program hash that is wrong.
        let mut rig = rig(|_| {});
        rig.source.binary_sha256 = Box::leak("0".repeat(64).into_boxed_str());
        let result =
            download_engine_from(&rig.root, &rig.source, &rig.url, &DownloadControl::new()).await;
        assert_eq!(result, Err(EngineDownloadError::Mismatch));
        let dir = rig.root.join("Engine").join("fake-1");
        assert_eq!(std::fs::read_dir(&dir).expect("dir").count(), 0);
        assert!(!dir.join("fake").exists());
    }

    #[tokio::test]
    async fn cancel_a_dead_server_and_a_file_in_the_way_are_errors_not_panics() {
        let rig = rig(|_| {});
        let control = DownloadControl::new();
        control.cancel();
        assert_eq!(
            download_engine_from(&rig.root, &rig.source, &rig.url, &control).await,
            Err(EngineDownloadError::Cancelled)
        );
        let dead = download_engine_from(
            &rig.root,
            &rig.source,
            "http://127.0.0.1:9/x",
            &DownloadControl::new(),
        )
        .await;
        assert!(
            matches!(dead, Err(EngineDownloadError::Network(_))),
            "{dead:?}"
        );
        assert!(leftovers(&rig.root).is_empty());
        // `Engine` is a file: no folder can be made.
        std::fs::remove_dir_all(rig.root.join("Engine")).expect("remove");
        std::fs::write(rig.root.join("Engine"), b"file").expect("write");
        let blocked =
            download_engine_from(&rig.root, &rig.source, &rig.url, &DownloadControl::new()).await;
        assert!(
            matches!(blocked, Err(EngineDownloadError::Io(_))),
            "{blocked:?}"
        );
    }

    #[tokio::test]
    async fn an_insecure_real_address_is_refused() {
        let rig = rig(|_| {});
        let result = download_engine_from(
            &rig.root,
            &rig.source,
            "http://example.org/fake.tar.gz",
            &DownloadControl::new(),
        )
        .await;
        assert_eq!(result, Err(EngineDownloadError::Unsupported));
    }

    /// Checks the pinned table against the real official archive. Run by hand:
    /// `MYCHESS_SF_ARCHIVE=/path/stockfish-linux-x86-64-universal.tar.gz cargo test -p mychess-app --lib real_archive -- --ignored`
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    #[ignore = "needs the 81 MB official archive (MYCHESS_SF_ARCHIVE)"]
    fn real_archive_matches_the_pinned_table() {
        let Some(path) = std::env::var_os("MYCHESS_SF_ARCHIVE") else {
            panic!("set MYCHESS_SF_ARCHIVE");
        };
        let source = super::super::sources::engine_source().expect("source");
        let tmp = tempfile::tempdir().expect("tempdir");
        let archive = tmp.path().join(".download.mychess-tmp");
        std::fs::copy(path, &archive).expect("copy");
        let mut temps = Temps(Vec::new());
        let installed = install_from_archive(
            tmp.path(),
            &archive,
            source,
            &DownloadControl::new(),
            &mut temps,
        )
        .expect("verified install");
        assert!(installed.path.is_file());
        assert!(tmp.path().join("LICENSE-stockfish.txt").is_file());
        assert!(tmp.path().join("AUTHORS-stockfish.txt").is_file());
    }
}
