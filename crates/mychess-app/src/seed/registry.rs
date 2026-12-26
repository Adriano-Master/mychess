//! `seed.toml`: what was installed, so that it is never done twice (D4004).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Name of the registry in the configuration directory.
pub const REGISTRY_FILE: &str = "seed.toml";

/// One installed seed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredSeed {
    /// The seed id.
    pub id: String,
    /// Its version when installed.
    pub version: String,
    /// The `MyChess` folder it went to (another folder is another install).
    pub root: String,
    /// The files, relative to `root`, `/`-separated, as they were named
    /// (with the `-mychess` suffix when it was needed).
    pub files: Vec<String>,
}

/// The registry file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedRegistry {
    /// The installed seeds.
    #[serde(default, rename = "installed")]
    pub installed: Vec<RegisteredSeed>,
}

impl SeedRegistry {
    /// Reads the registry. A missing, unreadable or damaged file is an empty
    /// registry (the first-run copy then only adds files that are not
    /// there, so nothing is lost).
    #[must_use]
    pub fn load(path: &Path) -> SeedRegistry {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the registry atomically (temporary file in the same folder,
    /// then rename).
    ///
    /// # Errors
    /// The I/O error of the write.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        use std::io::Write;
        let text = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(text.as_bytes())?;
        tmp.persist(path).map_err(|e| e.error)?;
        Ok(())
    }

    /// The entry of `id` installed into `root`.
    #[must_use]
    pub fn find(&self, id: &str, root: &Path) -> Option<&RegisteredSeed> {
        let root = root.to_string_lossy();
        self.installed.iter().find(|s| s.id == id && s.root == root)
    }

    /// Records `seed`, replacing an entry of the same id and root.
    pub fn record(&mut self, seed: RegisteredSeed) {
        self.installed
            .retain(|s| !(s.id == seed.id && s.root == seed.root));
        self.installed.push(seed);
    }

    /// The absolute paths of the files of `seed`.
    #[must_use]
    pub fn paths_of(seed: &RegisteredSeed) -> Vec<PathBuf> {
        let root = PathBuf::from(&seed.root);
        seed.files
            .iter()
            .map(|f| f.split('/').fold(root.clone(), |p, part| p.join(part)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, root: &str) -> RegisteredSeed {
        RegisteredSeed {
            id: id.to_owned(),
            version: "1".to_owned(),
            root: root.to_owned(),
            files: vec!["Books/a.bin".to_owned()],
        }
    }

    #[test]
    fn save_and_load_round_trip_and_replace() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("conf").join(REGISTRY_FILE);
        let mut registry = SeedRegistry::default();
        registry.record(entry("a", "/r"));
        registry.record(entry("a", "/r"));
        registry.record(entry("a", "/other"));
        registry.save(&path).expect("save");
        let back = SeedRegistry::load(&path);
        assert_eq!(back, registry);
        assert_eq!(back.installed.len(), 2);
        assert!(back.find("a", Path::new("/r")).is_some());
        assert!(back.find("b", Path::new("/r")).is_none());
    }

    #[test]
    fn a_damaged_or_missing_file_is_an_empty_registry() {
        let tmp = tempfile::tempdir().expect("tempdir");
        assert_eq!(
            SeedRegistry::load(&tmp.path().join("none.toml")),
            SeedRegistry::default()
        );
        let bad = tmp.path().join("bad.toml");
        std::fs::write(&bad, "this is [ not toml").expect("write");
        assert_eq!(SeedRegistry::load(&bad), SeedRegistry::default());
    }
}
