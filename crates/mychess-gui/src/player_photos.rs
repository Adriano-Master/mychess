//! Photos of players in the strips, the tournament table and the player
//! report (spec M9-9, slice d).
//!
//! The photo of a name has two steps, both off the UI thread: the name is
//! resolved to the bytes of an image file ([`NamePhotos`], through the
//! application's [`PhotoLoader`]), and the bytes are decoded into pixels
//! ([`PhotoCache`], keyed by content). `view`
//! only looks the answers up with [`PhotoLookup`]: it never reads a file and
//! never decodes (D4772).

use std::sync::Arc;

use iced::widget::image::Handle;
use mychess_app::{PhotoLoader, PlayerPhoto};

use crate::photo::PhotoCache;

/// How many resolved names are kept. A name holds the bytes of its photo, so
/// this also bounds the memory of loose photo files (each is at most 4 MiB);
/// photos of a `.spf` are shared with the library and cost nothing extra.
/// More than the photos asked for at once ([`crate::photo::MAX_WANTED`]), so
/// asking for what is on screen never evicts something that is on screen.
pub(crate) const MAX_NAMES: usize = crate::photo::MAX_WANTED + 8;

/// Names already resolved to a photo (or to the fact that there is none).
#[derive(Debug, Default)]
pub struct NamePhotos {
    /// The library the entries were resolved in.
    source: Option<PhotoLoader>,
    /// Oldest first.
    entries: Vec<(String, Option<PlayerPhoto>)>,
    /// Names whose resolution runs.
    resolving: Vec<String>,
}

impl NamePhotos {
    /// Follows the library of the application: when it is another one (the
    /// spelling file or the photo folder changed) everything resolved is
    /// forgotten, so a new photo shows up.
    pub fn follow(&mut self, loader: Option<&PhotoLoader>) {
        if self.source.as_ref() != loader {
            self.source = loader.cloned();
            self.entries.clear();
            self.resolving.clear();
        }
    }

    /// The names of `wanted` that are neither resolved nor being resolved
    /// (each once, in order).
    pub fn missing(&self, wanted: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for name in wanted {
            let known = self.entries.iter().any(|(n, _)| n == name)
                || self.resolving.contains(name)
                || out.contains(name);
            if !known {
                out.push(name.clone());
            }
        }
        out
    }

    /// Records that the resolution of `names` started.
    pub fn mark_resolving(&mut self, names: &[String]) {
        self.resolving.extend(names.iter().cloned());
    }

    /// Forgets that `names` were being resolved (the thread did not start).
    pub fn unmark_resolving(&mut self, names: &[String]) {
        self.resolving.retain(|n| !names.contains(n));
    }

    /// Stores the answer of a resolution made with `loader`. An answer for
    /// another library is dropped. When the table is full the oldest names
    /// that are not in `keep` leave first.
    pub fn store(
        &mut self,
        loader: &PhotoLoader,
        found: Vec<(String, Option<PlayerPhoto>)>,
        keep: &[String],
    ) {
        if self.source.as_ref() != Some(loader) {
            return;
        }
        for (name, photo) in found {
            self.resolving.retain(|n| *n != name);
            // The same picture under two names shares one buffer, so the
            // decoded cache hits by pointer for both.
            let photo = photo.map(|mut p| {
                if let Some(same) = self.entries.iter().find_map(|(_, other)| {
                    other
                        .as_ref()
                        .filter(|o| o.bytes.len() == p.bytes.len() && o.bytes[..] == p.bytes[..])
                }) {
                    p.bytes = Arc::clone(&same.bytes);
                }
                p
            });
            if let Some(slot) = self.entries.iter_mut().find(|(n, _)| *n == name) {
                slot.1 = photo;
                continue;
            }
            if self.entries.len() >= MAX_NAMES {
                let victim = self
                    .entries
                    .iter()
                    .position(|(n, _)| !keep.contains(n))
                    .unwrap_or(0);
                self.entries.remove(victim);
            }
            self.entries.push((name, photo));
        }
    }

    /// The bytes of the photo of `name`, when it has one.
    pub fn bytes_of(&self, name: &str) -> Option<&Arc<[u8]>> {
        self.entries
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, p)| p.as_ref())
            .map(|p| &p.bytes)
    }

    /// Number of names kept (tests).
    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// What `view` needs to draw the photo of a name: the resolved names and the
/// decoded pictures. Two borrows; nothing is read or decoded here.
#[derive(Debug, Clone, Copy)]
pub struct PhotoLookup<'a> {
    names: &'a NamePhotos,
    pictures: &'a PhotoCache,
}

impl<'a> PhotoLookup<'a> {
    /// A lookup over the shell's two stores.
    pub fn new(names: &'a NamePhotos, pictures: &'a PhotoCache) -> PhotoLookup<'a> {
        PhotoLookup { names, pictures }
    }

    /// The decoded picture of the player `name`; `None` when there is no
    /// photo or it is not decoded yet (the caller draws the avatar or
    /// nothing, never a gap that blinks, spec F1).
    pub fn handle(&self, name: &str) -> Option<&'a Handle> {
        self.pictures.get(self.names.bytes_of(name)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A loader over a library with one photo per name.
    fn loader_with(names: &[&str]) -> PhotoLoader {
        let mut library = mychess_db::spelling::photo::PhotoLibrary::new();
        for (i, name) in names.iter().enumerate() {
            let mut gif = b"GIF89a\x01\x00\x01\x00".to_vec();
            gif.push(u8::try_from(i).unwrap_or(0));
            library.insert(
                name,
                mychess_db::spelling::photo::PhotoSource::Bytes(Arc::from(gif)),
            );
        }
        PhotoLoader::new(mychess_app::Shared::new(library), None)
    }

    fn found(loader: &PhotoLoader, name: &str) -> (String, Option<PlayerPhoto>) {
        (name.to_owned(), loader.load(name))
    }

    #[test]
    fn missing_lists_each_unknown_name_once() {
        let loader = loader_with(&["A"]);
        let mut names = NamePhotos::default();
        names.follow(Some(&loader));
        let wanted: Vec<String> = ["A", "B", "A", "C"].map(String::from).to_vec();
        assert_eq!(names.missing(&wanted), ["A", "B", "C"]);
        names.mark_resolving(&["A".to_owned()]);
        assert_eq!(names.missing(&wanted), ["B", "C"]);
        names.store(&loader, vec![found(&loader, "A")], &[]);
        assert_eq!(names.missing(&wanted), ["B", "C"]);
        assert!(names.bytes_of("A").is_some());
        // A name without photo is resolved too: it is not asked again.
        names.store(&loader, vec![found(&loader, "B")], &[]);
        assert!(names.bytes_of("B").is_none());
        assert_eq!(names.missing(&wanted), ["C"]);
    }

    #[test]
    fn another_library_forgets_everything_and_drops_late_answers() {
        let one = loader_with(&["A"]);
        let other = loader_with(&["A"]);
        let mut names = NamePhotos::default();
        names.follow(Some(&one));
        names.store(&one, vec![found(&one, "A")], &[]);
        assert!(names.bytes_of("A").is_some());
        names.follow(Some(&other));
        assert!(names.bytes_of("A").is_none());
        // The answer of the old library arrives late.
        names.store(&one, vec![found(&one, "A")], &[]);
        assert!(names.bytes_of("A").is_none());
        names.follow(None);
        assert_eq!(names.len(), 0);
    }

    #[test]
    fn the_table_is_bounded_and_keeps_what_is_on_screen() {
        let loader = loader_with(&["A"]);
        let mut names = NamePhotos::default();
        names.follow(Some(&loader));
        let keep = vec!["n0".to_owned()];
        for i in 0..MAX_NAMES + 10 {
            names.store(&loader, vec![(format!("n{i}"), None)], &keep);
        }
        assert_eq!(names.len(), MAX_NAMES);
        assert!(names.entries.iter().any(|(n, _)| n == "n0"), "kept");
        assert!(!names.entries.iter().any(|(n, _)| n == "n1"), "oldest left");
    }

    #[test]
    fn equal_pictures_under_two_names_share_one_buffer() {
        let loader = loader_with(&["A"]);
        let mut names = NamePhotos::default();
        names.follow(Some(&loader));
        let (_, first) = found(&loader, "A");
        let (_, again) = found(&loader, "A");
        let mut again = again;
        // A fresh copy of the same bytes, as a reread loose file gives.
        if let Some(p) = again.as_mut() {
            p.bytes = Arc::from(p.bytes.to_vec());
        }
        names.store(&loader, vec![("A".to_owned(), first)], &[]);
        names.store(&loader, vec![("A2".to_owned(), again)], &[]);
        let (a, b) = (
            names.bytes_of("A").expect("a"),
            names.bytes_of("A2").expect("a2"),
        );
        assert!(Arc::ptr_eq(a, b));
    }

    #[test]
    fn lookup_finds_a_picture_only_when_decoded() {
        let loader = loader_with(&["A"]);
        let mut names = NamePhotos::default();
        names.follow(Some(&loader));
        names.store(&loader, vec![found(&loader, "A")], &[]);
        let mut cache = PhotoCache::default();
        assert!(PhotoLookup::new(&names, &cache).handle("A").is_none());
        let bytes = Arc::clone(names.bytes_of("A").expect("bytes"));
        cache.start_keeping(&bytes, &[]);
        assert!(PhotoLookup::new(&names, &cache).handle("A").is_none());
        cache.finish(crate::photo::PhotoDecoded {
            bytes,
            handle: Some(Handle::from_rgba(1, 1, vec![0, 0, 0, 255])),
        });
        assert!(PhotoLookup::new(&names, &cache).handle("A").is_some());
        assert!(PhotoLookup::new(&names, &cache).handle("B").is_none());
    }
}
