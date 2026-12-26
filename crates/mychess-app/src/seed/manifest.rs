//! `manifest.toml`: what the package carries (D4003).

use serde::Deserialize;

/// Name of the manifest inside the seeds directory.
pub const MANIFEST_FILE: &str = "manifest.toml";

/// What kind of content a seed is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeedKind {
    /// A chess engine.
    Engine,
    /// A database (`.si4` with its `.sg4` and `.sn4`).
    Database,
    /// A Polyglot opening book.
    Book,
}

/// One file of a seed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SeedFile {
    /// File name, the same in the source folder and at the destination.
    pub name: String,
    /// Size in bytes; a source of another size is refused.
    pub size: u64,
    /// Whether the file is a program (permission `0o755` on Unix).
    #[serde(default)]
    pub executable: bool,
}

/// One seed: a set of files installed together.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SeedEntry {
    /// Stable identifier (`stockfish`); the registry is keyed by it.
    pub id: String,
    /// Version text, kept in the registry.
    pub version: String,
    /// Kind of content.
    pub kind: SeedKind,
    /// Destination folder relative to `MyChess/` (`Engine/stockfish`).
    pub dest: String,
    /// Folder of the files inside the seeds directory.
    pub source: String,
    /// The files.
    #[serde(rename = "file")]
    pub files: Vec<SeedFile>,
}

/// The parsed manifest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SeedManifest {
    /// Format number; only 1 exists.
    pub format: u32,
    /// The seeds, in installation order.
    #[serde(default, rename = "seed")]
    pub seeds: Vec<SeedEntry>,
}

/// Why a manifest was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SeedManifestError {
    /// Not valid TOML for the format.
    #[error("manifest is not valid: {0}")]
    Parse(String),
    /// A format number this program does not know.
    #[error("manifest format {0} is not supported")]
    Format(u32),
    /// A path that could leave its folder, or an empty one.
    #[error("unsafe path in the manifest: {0:?}")]
    UnsafePath(String),
    /// Two seeds with the same id, or an empty seed.
    #[error("invalid seed {0:?}")]
    InvalidSeed(String),
}

/// A single plain component: no separators, no `.`/`..`, not empty, nothing
/// the file systems of Windows reject.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.chars().any(|c| {
            matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        })
}

impl SeedManifest {
    /// Parses and validates a manifest. Every path in it is made of plain
    /// components, so a hostile manifest cannot write outside `MyChess/`.
    ///
    /// # Errors
    /// [`SeedManifestError`] for bad TOML, an unknown format or unsafe names.
    pub fn parse(text: &str) -> Result<SeedManifest, SeedManifestError> {
        let manifest: SeedManifest =
            toml::from_str(text).map_err(|e| SeedManifestError::Parse(e.to_string()))?;
        if manifest.format != 1 {
            return Err(SeedManifestError::Format(manifest.format));
        }
        let mut ids: Vec<&str> = Vec::new();
        for seed in &manifest.seeds {
            if seed.id.is_empty() || seed.files.is_empty() || ids.contains(&seed.id.as_str()) {
                return Err(SeedManifestError::InvalidSeed(seed.id.clone()));
            }
            ids.push(&seed.id);
            if !is_plain_name(&seed.source) {
                return Err(SeedManifestError::UnsafePath(seed.source.clone()));
            }
            // `dest` is `/`-separated: the first folder is one of the three
            // fixed ones of `MyChess/`, the others plain names.
            let mut parts = seed.dest.split('/');
            let first = parts.next().unwrap_or("");
            if !crate::start::SUBFOLDERS.contains(&first) || !parts.all(is_plain_name) {
                return Err(SeedManifestError::UnsafePath(seed.dest.clone()));
            }
            if let Some(bad) = seed.files.iter().find(|f| !is_plain_name(&f.name)) {
                return Err(SeedManifestError::UnsafePath(bad.name.clone()));
            }
        }
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
format = 1
[[seed]]
id = "stockfish"
version = "19"
kind = "engine"
dest = "Engine/stockfish"
source = "stockfish"
[[seed.file]]
name = "stockfish"
size = 10
executable = true
[[seed.file]]
name = "SOURCE.txt"
size = 4
"#;

    #[test]
    fn a_good_manifest_parses() {
        let manifest = SeedManifest::parse(GOOD).expect("parse");
        assert_eq!(manifest.seeds.len(), 1);
        let seed = &manifest.seeds[0];
        assert_eq!(seed.kind, SeedKind::Engine);
        assert_eq!(seed.files.len(), 2);
        assert!(seed.files[0].executable && !seed.files[1].executable);
    }

    #[test]
    fn unsafe_paths_and_bad_formats_are_refused() {
        for (from, to) in [
            ("dest = \"Engine/stockfish\"", "dest = \"Engine/../x\""),
            ("dest = \"Engine/stockfish\"", "dest = \"Other/x\""),
            ("dest = \"Engine/stockfish\"", "dest = \"/etc\""),
            ("source = \"stockfish\"", "source = \"../x\""),
            ("name = \"SOURCE.txt\"", "name = \"a/b\""),
            ("name = \"SOURCE.txt\"", "name = \"a\\\\b\""),
        ] {
            let text = GOOD.replace(from, to);
            assert!(
                matches!(
                    SeedManifest::parse(&text),
                    Err(SeedManifestError::UnsafePath(_))
                ),
                "{to}"
            );
        }
        assert_eq!(
            SeedManifest::parse(&GOOD.replace("format = 1", "format = 2")),
            Err(SeedManifestError::Format(2))
        );
        assert!(matches!(
            SeedManifest::parse("not toml ["),
            Err(SeedManifestError::Parse(_))
        ));
        let twice = format!("{GOOD}{}", GOOD.replace("format = 1", ""));
        assert!(matches!(
            SeedManifest::parse(&twice),
            Err(SeedManifestError::InvalidSeed(_))
        ));
    }
}
