//! The blocking copy of the seeds (D4004-D4007).

use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use super::manifest::{MANIFEST_FILE, SeedEntry, SeedKind, SeedManifest};
use super::platform::set_permissions;
use super::registry::{RegisteredSeed, SeedRegistry};
use crate::start::child_dir;

/// Suffix of the stem of a seed file whose name the user already has
/// (`exemplo.si4` becomes `exemplo-mychess.si4`, D4004).
const SUFFIX: &str = "-mychess";

/// What the call is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMode {
    /// The first run: a seed already in the registry is left alone.
    FirstRun,
    /// "Restore example files" (D4005): the registered files that are gone
    /// are made again under their old names; nothing that exists is touched.
    Restore,
}

/// A seed that was installed (or restored) by this call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledSeed {
    /// The seed id.
    pub id: String,
    /// What it is.
    pub kind: SeedKind,
    /// The files written, in manifest order.
    pub files: Vec<PathBuf>,
}

/// Why a seed was not installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedProblemKind {
    /// The manifest is unreadable or invalid.
    Manifest,
    /// A source file is missing or has another size than the manifest says.
    MissingSource,
    /// A copy was not identical to its source.
    Mismatch,
    /// The user has files with the names of the seed and with the suffixed
    /// ones too.
    Conflict,
    /// An I/O error (read-only folder, no space, a file in the way...).
    Io(ErrorKind),
    /// The registry could not be written.
    Registry(ErrorKind),
}

/// A seed that could not be installed. The app opens anyway (D4008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedProblem {
    /// The seed id (empty for the manifest).
    pub id: String,
    /// The path the problem is about, when known.
    pub path: Option<PathBuf>,
    /// What happened.
    pub kind: SeedProblemKind,
}

/// What [`install_seeds`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeedReport {
    /// Seeds written now.
    pub installed: Vec<InstalledSeed>,
    /// Ids of the seeds that needed nothing.
    pub already: Vec<String>,
    /// Seeds that failed; the others were still tried.
    pub problems: Vec<SeedProblem>,
}

impl SeedReport {
    /// Whether nothing was written and nothing failed.
    #[must_use]
    pub fn is_quiet(&self) -> bool {
        self.installed.is_empty() && self.problems.is_empty()
    }
}

fn problem(id: &str, path: Option<PathBuf>, kind: SeedProblemKind) -> SeedProblem {
    SeedProblem {
        id: id.to_owned(),
        path,
        kind,
    }
}

fn io_problem(id: &str, path: &Path, error: &std::io::Error) -> SeedProblem {
    problem(
        id,
        Some(path.to_path_buf()),
        SeedProblemKind::Io(error.kind()),
    )
}

/// Copies the seeds of `seeds_dir` into the `MyChess` folder `root`, never
/// over an existing file (see the module documentation). `registry_path` is
/// where `seed.toml` lives; `None` installs without remembering.
///
/// Never panics and never returns an error: each failure is a
/// [`SeedProblem`], the seed is left as if it had not been tried (no file, no
/// temporary, no registry entry) and the next seed goes on.
#[must_use]
pub fn install_seeds(
    root: &Path,
    seeds_dir: &Path,
    registry_path: Option<&Path>,
    mode: SeedMode,
) -> SeedReport {
    let mut report = SeedReport::default();
    let manifest_path = seeds_dir.join(MANIFEST_FILE);
    let text = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(error) => {
            report.problems.push(io_problem("", &manifest_path, &error));
            return report;
        }
    };
    let Ok(manifest) = SeedManifest::parse(&text) else {
        report
            .problems
            .push(problem("", Some(manifest_path), SeedProblemKind::Manifest));
        return report;
    };
    let mut registry = registry_path.map(SeedRegistry::load).unwrap_or_default();
    for seed in &manifest.seeds {
        let known = registry.find(&seed.id, root).cloned();
        let outcome = match (known, mode) {
            (Some(_), SeedMode::FirstRun) => {
                report.already.push(seed.id.clone());
                continue;
            }
            (Some(known), SeedMode::Restore) => restore_seed(seeds_dir, seed, &known),
            (None, _) => install_seed(root, seeds_dir, seed),
        };
        match outcome {
            Ok(None) => report.already.push(seed.id.clone()),
            Ok(Some((files, record))) => {
                registry.record(record);
                if let Some(path) = registry_path
                    && let Err(error) = registry.save(path)
                {
                    report.problems.push(problem(
                        &seed.id,
                        Some(path.to_path_buf()),
                        SeedProblemKind::Registry(error.kind()),
                    ));
                }
                report.installed.push(InstalledSeed {
                    id: seed.id.clone(),
                    kind: seed.kind,
                    files,
                });
            }
            Err(failure) => report.problems.push(failure),
        }
    }
    report
}

type Outcome = Result<Option<(Vec<PathBuf>, RegisteredSeed)>, SeedProblem>;

/// Installs a seed that is not in the registry.
fn install_seed(root: &Path, seeds_dir: &Path, seed: &SeedEntry) -> Outcome {
    let mut dir = root.to_path_buf();
    for part in seed.dest.split('/') {
        dir = child_dir(&dir, part);
    }
    let names = choose_names(seed, &dir)?;
    let targets: Vec<(usize, PathBuf)> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (i, dir.join(name)))
        .collect();
    place_files(seeds_dir, seed, &targets)?;
    let rel = |path: &Path| -> String {
        path.strip_prefix(root)
            .unwrap_or(path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    };
    let files: Vec<PathBuf> = targets.into_iter().map(|(_, p)| p).collect();
    let record = RegisteredSeed {
        id: seed.id.clone(),
        version: seed.version.clone(),
        root: root.to_string_lossy().into_owned(),
        files: files.iter().map(|p| rel(p)).collect(),
    };
    Ok(Some((files, record)))
}

/// Remakes the registered files that are gone, under the same names.
fn restore_seed(seeds_dir: &Path, seed: &SeedEntry, known: &RegisteredSeed) -> Outcome {
    let paths = SeedRegistry::paths_of(known);
    let targets: Vec<(usize, PathBuf)> = paths
        .into_iter()
        .enumerate()
        .filter(|(i, path)| *i < seed.files.len() && !path.exists())
        .collect();
    if targets.is_empty() {
        return Ok(None);
    }
    place_files(seeds_dir, seed, &targets)?;
    let files = targets.into_iter().map(|(_, p)| p).collect();
    Ok(Some((files, known.clone())))
}

/// `(stem, extension with the dot)` of a file name.
fn split_name(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(at) if at > 0 => name.split_at(at),
        _ => (name, ""),
    }
}

/// Whether `dir` has an entry called `name`, in any letter case (the file
/// systems of Windows and macOS do not tell them apart, `multiplataforma`).
fn is_taken(dir: &Path, name: &str) -> bool {
    if dir.join(name).symlink_metadata().is_ok() {
        return true;
    }
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
    })
}

/// The destination names: the ones of the manifest, or, if the user has any
/// of them, every file that shares a stem with one of those gets the suffix
/// (`exemplo.si4`, `.sg4` and `.sn4` move together).
fn choose_names(seed: &SeedEntry, dir: &Path) -> Result<Vec<String>, SeedProblem> {
    let taken_stems: Vec<&str> = seed
        .files
        .iter()
        .filter(|f| is_taken(dir, &f.name))
        .map(|f| split_name(&f.name).0)
        .collect();
    let names: Vec<String> = seed
        .files
        .iter()
        .map(|f| {
            let (stem, ext) = split_name(&f.name);
            if taken_stems.contains(&stem) {
                format!("{stem}{SUFFIX}{ext}")
            } else {
                f.name.clone()
            }
        })
        .collect();
    if taken_stems.is_empty() {
        return Ok(names);
    }
    match names
        .iter()
        .zip(&seed.files)
        .find(|(name, file)| **name != file.name && is_taken(dir, name))
    {
        Some((name, _)) => Err(problem(
            &seed.id,
            Some(dir.join(name)),
            SeedProblemKind::Conflict,
        )),
        None => Ok(names),
    }
}

/// Copies the listed files of `seed` (all of them or none): temporaries in
/// the destination folders first, checked against the sources, then
/// published without replacing anything (D4006).
fn place_files(
    seeds_dir: &Path,
    seed: &SeedEntry,
    targets: &[(usize, PathBuf)],
) -> Result<(), SeedProblem> {
    // Everything that can be checked before touching the disk.
    let mut sources: Vec<PathBuf> = Vec::new();
    for (index, _) in targets {
        let file = &seed.files[*index];
        let src = seeds_dir.join(&seed.source).join(&file.name);
        match std::fs::metadata(&src) {
            Ok(meta) if meta.is_file() && meta.len() == file.size => sources.push(src),
            _ => {
                return Err(problem(&seed.id, Some(src), SeedProblemKind::MissingSource));
            }
        }
    }
    let mut temps: Vec<PathBuf> = Vec::new();
    let mut published: Vec<PathBuf> = Vec::new();
    let result = copy_and_publish(seed, targets, &sources, &mut temps, &mut published);
    if result.is_err() {
        for path in temps.iter().chain(&published) {
            drop(std::fs::remove_file(path));
        }
    }
    result
}

fn copy_and_publish(
    seed: &SeedEntry,
    targets: &[(usize, PathBuf)],
    sources: &[PathBuf],
    temps: &mut Vec<PathBuf>,
    published: &mut Vec<PathBuf>,
) -> Result<(), SeedProblem> {
    for ((index, target), src) in targets.iter().zip(sources) {
        let parent = target.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent).map_err(|e| io_problem(&seed.id, parent, &e))?;
        let name = target.file_name().map(|n| n.to_string_lossy().into_owned());
        let tmp = parent.join(format!(".{}.mychess-tmp", name.unwrap_or_default()));
        // A leftover of an interrupted run has our own name: replace it.
        drop(std::fs::remove_file(&tmp));
        temps.push(tmp.clone());
        copy_file(src, &tmp).map_err(|e| io_problem(&seed.id, &tmp, &e))?;
        if !same_content(src, &tmp).map_err(|e| io_problem(&seed.id, &tmp, &e))? {
            return Err(problem(&seed.id, Some(tmp), SeedProblemKind::Mismatch));
        }
        set_permissions(&tmp, seed.files[*index].executable)
            .map_err(|e| io_problem(&seed.id, &tmp, &e))?;
    }
    for ((_, target), tmp) in targets.iter().zip(temps.iter()) {
        publish_no_clobber(tmp, target).map_err(|e| {
            if e.kind() == ErrorKind::AlreadyExists {
                problem(&seed.id, Some(target.clone()), SeedProblemKind::Conflict)
            } else {
                io_problem(&seed.id, target, &e)
            }
        })?;
        published.push(target.clone());
    }
    for tmp in temps.iter() {
        drop(std::fs::remove_file(tmp));
    }
    temps.clear();
    Ok(())
}

/// Copies `src` to the new file `dst`.
fn copy_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(File::open(src)?);
    let out = OpenOptions::new().write(true).create_new(true).open(dst)?;
    let mut writer = BufWriter::new(out);
    std::io::copy(&mut reader, &mut writer)?;
    writer.flush()
}

/// Whether two files have the same bytes.
fn same_content(a: &Path, b: &Path) -> std::io::Result<bool> {
    let mut a = BufReader::new(File::open(a)?);
    let mut b = BufReader::new(File::open(b)?);
    let (mut buf_a, mut buf_b) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let n = a.read(&mut buf_a)?;
        if n == 0 {
            return Ok(b.read(&mut buf_b)? == 0);
        }
        b.read_exact(&mut buf_b[..n]).map_or_else(
            |e| {
                if e.kind() == ErrorKind::UnexpectedEof {
                    Ok(())
                } else {
                    Err(e)
                }
            },
            Ok,
        )?;
        if buf_a[..n] != buf_b[..n] {
            return Ok(false);
        }
    }
}

/// Moves `tmp` to `dst` unless `dst` exists. A hard link fails when the
/// target exists on every system, so it cannot overwrite; where links are not
/// available (some network or FAT file systems) the check-then-rename
/// fallback is used.
pub(crate) fn publish_no_clobber(tmp: &Path, dst: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(tmp, dst) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(e),
        Err(_) => {
            if dst.symlink_metadata().is_ok() {
                return Err(ErrorKind::AlreadyExists.into());
            }
            std::fs::rename(tmp, dst)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seeds directory with an engine and a three-file database.
    fn make_seeds(base: &Path) -> PathBuf {
        let dir = base.join("seeds");
        let sf = dir.join("stockfish");
        let db = dir.join("exemplo");
        std::fs::create_dir_all(&sf).expect("mkdir");
        std::fs::create_dir_all(&db).expect("mkdir");
        std::fs::write(sf.join("stockfish"), b"#!engine").expect("write");
        std::fs::write(sf.join("SOURCE.txt"), b"src").expect("write");
        for ext in ["si4", "sg4", "sn4"] {
            std::fs::write(db.join(format!("exemplo.{ext}")), format!("data-{ext}")).expect("w");
        }
        let manifest = r#"
format = 1
[[seed]]
id = "stockfish"
version = "19"
kind = "engine"
dest = "Engine/stockfish"
source = "stockfish"
[[seed.file]]
name = "stockfish"
size = 8
executable = true
[[seed.file]]
name = "SOURCE.txt"
size = 3
[[seed]]
id = "exemplo"
version = "1"
kind = "database"
dest = "Databases"
source = "exemplo"
[[seed.file]]
name = "exemplo.si4"
size = 8
[[seed.file]]
name = "exemplo.sg4"
size = 8
[[seed.file]]
name = "exemplo.sn4"
size = 8
"#;
        std::fs::write(dir.join(MANIFEST_FILE), manifest).expect("manifest");
        dir
    }

    struct Rig {
        _tmp: tempfile::TempDir,
        root: PathBuf,
        seeds: PathBuf,
        registry: PathBuf,
    }

    fn rig() -> Rig {
        let tmp = tempfile::tempdir().expect("tempdir");
        let seeds = make_seeds(tmp.path());
        let root = tmp.path().join("Usuário com espaço").join("MyChess");
        let registry = tmp.path().join("config").join("seed.toml");
        Rig {
            _tmp: tmp,
            root,
            seeds,
            registry,
        }
    }

    impl Rig {
        fn run(&self, mode: SeedMode) -> SeedReport {
            install_seeds(&self.root, &self.seeds, Some(&self.registry), mode)
        }
    }

    fn leftovers(root: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.to_string_lossy().ends_with(".mychess-tmp") {
                    found.push(path);
                }
            }
        }
        found
    }

    #[test]
    fn the_first_run_copies_everything_and_registers_it() {
        let rig = rig();
        let report = rig.run(SeedMode::FirstRun);
        assert!(report.problems.is_empty(), "{report:?}");
        assert_eq!(report.installed.len(), 2);
        let sf = rig.root.join("Engine").join("stockfish");
        assert_eq!(std::fs::read(sf.join("stockfish")).expect("r"), b"#!engine");
        assert_eq!(std::fs::read(sf.join("SOURCE.txt")).expect("r"), b"src");
        for ext in ["si4", "sg4", "sn4"] {
            let file = rig.root.join("Databases").join(format!("exemplo.{ext}"));
            assert_eq!(
                std::fs::read_to_string(file).expect("r"),
                format!("data-{ext}")
            );
        }
        assert!(leftovers(&rig.root).is_empty());
        let registry = SeedRegistry::load(&rig.registry);
        assert_eq!(registry.installed.len(), 2);
        assert_eq!(registry.installed[0].files[0], "Engine/stockfish/stockfish");
    }

    #[cfg(unix)]
    #[test]
    fn the_engine_is_executable_and_the_data_is_not() {
        use std::os::unix::fs::PermissionsExt;
        let rig = rig();
        drop(rig.run(SeedMode::FirstRun));
        let mode = |p: PathBuf| std::fs::metadata(p).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode(rig.root.join("Engine/stockfish/stockfish")), 0o755);
        assert_eq!(mode(rig.root.join("Engine/stockfish/SOURCE.txt")), 0o644);
        assert_eq!(mode(rig.root.join("Databases/exemplo.si4")), 0o644);
    }

    #[test]
    fn a_second_run_does_nothing() {
        let rig = rig();
        drop(rig.run(SeedMode::FirstRun));
        let mine = rig.root.join("Databases").join("exemplo.si4");
        std::fs::write(&mine, b"edited by the user").expect("edit");
        let second = rig.run(SeedMode::FirstRun);
        assert!(second.is_quiet(), "{second:?}");
        assert_eq!(second.already, ["stockfish", "exemplo"]);
        assert_eq!(std::fs::read(&mine).expect("r"), b"edited by the user");
    }

    #[test]
    fn user_files_with_the_same_name_are_kept_and_the_seed_gets_a_suffix() {
        let rig = rig();
        let dbs = rig.root.join("Databases");
        std::fs::create_dir_all(&dbs).expect("mkdir");
        std::fs::write(dbs.join("exemplo.si4"), b"mine").expect("write");
        let report = rig.run(SeedMode::FirstRun);
        assert!(report.problems.is_empty(), "{report:?}");
        assert_eq!(std::fs::read(dbs.join("exemplo.si4")).expect("r"), b"mine");
        assert!(!dbs.join("exemplo.sg4").exists(), "the trio moves together");
        for ext in ["si4", "sg4", "sn4"] {
            let file = dbs.join(format!("exemplo-mychess.{ext}"));
            assert_eq!(
                std::fs::read_to_string(file).expect("r"),
                format!("data-{ext}")
            );
        }
    }

    #[test]
    fn a_name_taken_in_another_letter_case_counts_as_taken() {
        let rig = rig();
        let dbs = rig.root.join("databases");
        std::fs::create_dir_all(&dbs).expect("mkdir");
        std::fs::write(dbs.join("EXEMPLO.SI4"), b"mine").expect("write");
        let report = rig.run(SeedMode::FirstRun);
        assert!(report.problems.is_empty(), "{report:?}");
        assert_eq!(std::fs::read(dbs.join("EXEMPLO.SI4")).expect("r"), b"mine");
        assert!(
            dbs.join("exemplo-mychess.si4").is_file(),
            "reuses databases/"
        );
        assert!(!rig.root.join("Databases").exists());
    }

    #[test]
    fn both_names_taken_is_a_conflict_that_installs_nothing_of_that_seed() {
        let rig = rig();
        let dbs = rig.root.join("Databases");
        std::fs::create_dir_all(&dbs).expect("mkdir");
        std::fs::write(dbs.join("exemplo.si4"), b"a").expect("write");
        std::fs::write(dbs.join("exemplo-mychess.si4"), b"b").expect("write");
        let report = rig.run(SeedMode::FirstRun);
        assert_eq!(report.problems.len(), 1, "{report:?}");
        assert_eq!(report.problems[0].kind, SeedProblemKind::Conflict);
        assert_eq!(report.installed.len(), 1, "the engine still went in");
        assert!(!dbs.join("exemplo.sg4").exists());
        assert!(
            SeedRegistry::load(&rig.registry)
                .find("exemplo", &rig.root)
                .is_none()
        );
    }

    #[test]
    fn a_deleted_seed_is_not_recreated_but_restore_makes_it_again() {
        let rig = rig();
        drop(rig.run(SeedMode::FirstRun));
        let gone = rig.root.join("Databases").join("exemplo.sg4");
        let kept = rig.root.join("Databases").join("exemplo.si4");
        std::fs::remove_file(&gone).expect("remove");
        std::fs::write(&kept, b"my edits").expect("edit");
        assert!(rig.run(SeedMode::FirstRun).is_quiet());
        assert!(!gone.exists(), "no resurrection on a normal start");
        let restored = rig.run(SeedMode::Restore);
        assert!(restored.problems.is_empty(), "{restored:?}");
        assert_eq!(restored.installed.len(), 1);
        assert_eq!(restored.installed[0].files, vec![gone.clone()]);
        assert_eq!(std::fs::read(&gone).expect("r"), b"data-sg4");
        assert_eq!(
            std::fs::read(&kept).expect("r"),
            b"my edits",
            "never overwritten"
        );
        assert!(
            rig.run(SeedMode::Restore).is_quiet(),
            "nothing left to restore"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_second_file_leaves_no_file_no_temporary_and_no_record() {
        use std::os::unix::fs::PermissionsExt;
        let rig = rig();
        let bad = rig.seeds.join("exemplo").join("exemplo.sg4");
        std::fs::set_permissions(&bad, std::fs::Permissions::from_mode(0o000)).expect("chmod");
        if File::open(&bad).is_ok() {
            return; // running as root: permissions do not apply
        }
        let report = rig.run(SeedMode::FirstRun);
        let failed: Vec<_> = report.problems.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(failed, ["exemplo"], "{report:?}");
        let dbs = rig.root.join("Databases");
        assert_eq!(
            std::fs::read_dir(&dbs).expect("dir").count(),
            0,
            "all or nothing"
        );
        assert!(leftovers(&rig.root).is_empty());
        assert!(
            SeedRegistry::load(&rig.registry)
                .find("exemplo", &rig.root)
                .is_none()
        );
        assert!(rig.root.join("Engine/stockfish/stockfish").is_file());
    }

    #[test]
    fn a_source_with_the_wrong_size_or_missing_is_refused_before_any_write() {
        let rig = rig();
        std::fs::write(rig.seeds.join("exemplo/exemplo.sn4"), b"short").expect("write");
        std::fs::remove_file(rig.seeds.join("stockfish/SOURCE.txt")).expect("remove");
        let report = rig.run(SeedMode::FirstRun);
        assert_eq!(report.problems.len(), 2, "{report:?}");
        assert!(
            report
                .problems
                .iter()
                .all(|p| p.kind == SeedProblemKind::MissingSource)
        );
        assert!(report.installed.is_empty());
        assert!(!rig.root.join("Engine").exists());
        assert!(!rig.root.join("Databases").exists());
    }

    #[test]
    fn the_root_as_a_file_is_a_problem_not_a_panic() {
        let rig = rig();
        std::fs::create_dir_all(rig.root.parent().expect("parent")).expect("mkdir");
        std::fs::write(&rig.root, b"i am a file").expect("write");
        let report = rig.run(SeedMode::FirstRun);
        assert_eq!(report.problems.len(), 2, "{report:?}");
        assert!(
            report
                .problems
                .iter()
                .all(|p| matches!(p.kind, SeedProblemKind::Io(_)))
        );
        assert_eq!(std::fs::read(&rig.root).expect("r"), b"i am a file");
        assert!(!rig.registry.exists());
    }

    #[test]
    fn a_missing_or_invalid_manifest_is_a_problem() {
        let rig = rig();
        std::fs::write(rig.seeds.join(MANIFEST_FILE), "format = 7").expect("write");
        let bad = rig.run(SeedMode::FirstRun);
        assert_eq!(bad.problems.len(), 1);
        assert_eq!(bad.problems[0].kind, SeedProblemKind::Manifest);
        std::fs::remove_file(rig.seeds.join(MANIFEST_FILE)).expect("remove");
        let none = rig.run(SeedMode::FirstRun);
        assert!(matches!(none.problems[0].kind, SeedProblemKind::Io(_)));
        assert!(!rig.root.exists());
    }

    #[test]
    fn a_stale_temporary_of_an_interrupted_run_does_not_block_the_copy() {
        let rig = rig();
        let dir = rig.root.join("Databases");
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::write(dir.join(".exemplo.si4.mychess-tmp"), b"half").expect("write");
        let report = rig.run(SeedMode::FirstRun);
        assert!(report.problems.is_empty(), "{report:?}");
        assert!(leftovers(&rig.root).is_empty());
    }

    #[test]
    fn publishing_never_replaces_an_existing_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (src, dst) = (tmp.path().join("a"), tmp.path().join("b"));
        std::fs::write(&src, b"new").expect("write");
        std::fs::write(&dst, b"old").expect("write");
        let error = publish_no_clobber(&src, &dst).expect_err("exists");
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&dst).expect("r"), b"old");
    }

    #[test]
    fn split_name_handles_dots_and_dotfiles() {
        assert_eq!(split_name("a.si4"), ("a", ".si4"));
        assert_eq!(split_name("stockfish"), ("stockfish", ""));
        assert_eq!(split_name(".hidden"), (".hidden", ""));
        assert_eq!(split_name("a.b.txt"), ("a.b", ".txt"));
    }

    /// The seeds folder built by `cargo xtask seed` installs cleanly and the
    /// copies open: `MYCHESS_SEEDS=packaging/work/seeds cargo test -p
    /// mychess-app --lib real_seeds -- --ignored`.
    #[test]
    #[ignore = "needs the folder built by `cargo xtask seed` (MYCHESS_SEEDS)"]
    fn real_seeds_install_and_open() {
        let seeds = PathBuf::from(std::env::var_os("MYCHESS_SEEDS").expect("set MYCHESS_SEEDS"));
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("MyChess");
        let report = install_seeds(&root, &seeds, None, SeedMode::FirstRun);
        assert!(report.problems.is_empty(), "{report:?}");
        assert_eq!(report.installed.len(), 2);
        let base = root.join("Databases").join("exemplo");
        let mut db = mychess_db::si4::Si4Database::open(&base).expect("opens");
        assert!(db.len() > 1000);
        assert!(db.game(1).is_ok());
        let book = mychess_book::Book::open_readonly(root.join("Books").join("exemplo.bin"))
            .expect("book");
        assert!(!book.moves(&mychess_core::Position::new()).is_empty());
    }
}
