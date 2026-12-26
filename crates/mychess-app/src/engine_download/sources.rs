//! The one table of downloadable engines: address, sizes and SHA-256.
//!
//! To move to another version, change **this file only**: the entry below,
//! the check list in its comment, and the provenance in
//! `packaging/templates/CREDITS.md`.

/// One engine that can be downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineSource {
    /// Short identifier.
    pub id: &'static str,
    /// Name shown to the user.
    pub name: &'static str,
    /// Version text.
    pub version: &'static str,
    /// Who made it.
    pub authors: &'static str,
    /// License name (SPDX).
    pub license: &'static str,
    /// Project page.
    pub home_url: &'static str,
    /// Where the source code is (GPL offer of the upstream project).
    pub source_url: &'static str,
    /// The archive (`https` only).
    pub url: &'static str,
    /// Size of the archive in bytes; also the most that is accepted.
    pub archive_size: u64,
    /// SHA-256 of the archive, lowercase hex.
    pub archive_sha256: &'static str,
    /// Path of the program inside the archive.
    pub member: &'static str,
    /// Size of the program in bytes.
    pub binary_size: u64,
    /// SHA-256 of the program, lowercase hex.
    pub binary_sha256: &'static str,
    /// Other files of the archive kept beside the program: (path in the
    /// archive, name at the destination). Covered by the archive hash.
    pub extras: &'static [(&'static str, &'static str)],
    /// Folder under `Engine/` (never replaced, so a new version goes beside).
    pub folder: &'static str,
    /// File name of the program at the destination.
    pub exe_name: &'static str,
}

impl EngineSource {
    /// The host the archive comes from (`github.com`), for the message that
    /// tells the user where the download goes.
    #[must_use]
    pub fn host(&self) -> &'static str {
        let rest = self.url.split_once("://").map_or(self.url, |(_, r)| r);
        rest.split('/').next().unwrap_or(rest)
    }
}

/// Stockfish 19, build `linux-x86-64-universal` (chooses the instruction set
/// at run time; the network is inside the program).
///
/// Confirmed on 2026-12-24 against the official release `sf_19` of
/// `github.com/official-stockfish/Stockfish`: the archive was downloaded and
/// its SHA-256 equals the `digest` the GitHub API lists for the asset
/// (published 2026-09-05), and the program extracted from it has the SHA-256
/// below, equal to the file the project owner already had.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const STOCKFISH: EngineSource = EngineSource {
    id: "stockfish",
    name: "Stockfish",
    version: "19",
    authors: "The Stockfish developers",
    license: "GPL-3.0-or-later",
    home_url: "https://stockfishchess.org/",
    source_url: "https://github.com/official-stockfish/Stockfish",
    url: "https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-linux-x86-64-universal.tar.gz",
    archive_size: 81_388_977,
    archive_sha256: "9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f",
    member: "stockfish/stockfish-linux-x86-64-universal",
    binary_size: 103_153_472,
    binary_sha256: "0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19",
    extras: &[
        ("stockfish/Copying.txt", "LICENSE-stockfish.txt"),
        ("stockfish/AUTHORS", "AUTHORS-stockfish.txt"),
    ],
    folder: "stockfish-19",
    exe_name: "stockfish",
};

/// Every engine that can be downloaded on this system.
#[must_use]
pub fn sources() -> &'static [EngineSource] {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        &[STOCKFISH]
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        &[]
    }
}

/// The engine the welcome offers, if this system has one.
#[must_use]
pub fn engine_source() -> Option<&'static EngineSource> {
    sources().first()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_well_formed() {
        for s in sources() {
            assert!(s.url.starts_with("https://"), "{}", s.id);
            for hash in [s.archive_sha256, s.binary_sha256] {
                assert_eq!(hash.len(), 64);
                assert!(hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
            }
            assert!(s.archive_size > 0 && s.binary_size > s.archive_size / 2);
            assert!(s.member.ends_with(s.id) || s.member.contains(s.id));
            // The folder and the names are plain, one component each.
            for name in [s.folder, s.exe_name] {
                assert!(
                    !name.contains(['/', '\\']) && !name.starts_with('.'),
                    "{name}"
                );
            }
            for (_, dest) in s.extras {
                assert!(!dest.contains(['/', '\\']) && !dest.starts_with('.'));
            }
        }
    }

    #[test]
    fn the_host_is_the_site_of_the_address() {
        let mut s = *sources().first().unwrap_or(&FALLBACK);
        s.url = "https://github.com/a/b.tar.gz";
        assert_eq!(s.host(), "github.com");
    }

    /// An entry for tests on systems that offer none.
    const FALLBACK: EngineSource = EngineSource {
        id: "x",
        name: "X",
        version: "1",
        authors: "a",
        license: "l",
        home_url: "h",
        source_url: "s",
        url: "https://x/",
        archive_size: 1,
        archive_sha256: "",
        member: "x",
        binary_size: 1,
        binary_sha256: "",
        extras: &[],
        folder: "x",
        exe_name: "x",
    };

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn linux_offers_stockfish_19() {
        let s = engine_source().expect("an entry");
        assert_eq!(
            (s.id, s.version, s.license),
            ("stockfish", "19", "GPL-3.0-or-later")
        );
    }
}
