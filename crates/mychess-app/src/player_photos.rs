//! Player photos outside the information window (spec M9-9, slice d):
//! the strip, the tournament table and the player report.
//!
//! The application does not decode pictures. It only offers the front-end a
//! [`PhotoLoader`], a cheap handle on the photo library and the spelling
//! file as they are now, so the front-end can resolve a batch of names to
//! image bytes **off the UI thread** (a loose photo is a file read).
//! Whether the photos are wanted is [`AppState::show_player_photos`].

use crate::player_info_ui::PlayerPhoto;
use crate::spelling_ui::{SharedPhotos, SharedSpelling};
use crate::state::AppState;

/// Resolves player names to photos. Cloning is cheap (two `Arc`s); two
/// loaders are equal when they look at the same library and the same
/// spelling file, so a front-end can drop what it resolved when they differ.
#[derive(Clone, PartialEq)]
pub struct PhotoLoader {
    photos: SharedPhotos,
    set: Option<SharedSpelling>,
}

impl std::fmt::Debug for PhotoLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhotoLoader")
            .field("photos", &self.photos.len())
            .field("spelling", &self.set.is_some())
            .finish()
    }
}

impl PhotoLoader {
    /// A loader over `photos`, with `set` as the checker that finds the
    /// other names of a player (the spelling file, when one is loaded).
    /// [`AppState::photo_loader`] builds the one of the application.
    pub fn new(photos: SharedPhotos, set: Option<SharedSpelling>) -> PhotoLoader {
        PhotoLoader { photos, set }
    }

    /// The photo of `name`, with its bytes read. `None` when there is none
    /// (no library entry, an unreadable or oversized file, not a GIF, PNG or
    /// JPEG). May read a file: never call it from `update` or `view`.
    pub fn load(&self, name: &str) -> Option<PlayerPhoto> {
        crate::player_info_ui::read_photo(&self.photos, self.set.as_ref(), name)
    }

    /// Whether the library has no photo at all (nothing to resolve).
    pub fn is_empty(&self) -> bool {
        self.photos.is_empty()
    }
}

impl AppState {
    /// The loader of the photos of players, `None` when no photo was found
    /// (so the front-end does not even start a thread).
    pub fn photo_loader(&self) -> Option<PhotoLoader> {
        let loader = PhotoLoader::new(self.spelling.photos.clone(), self.spelling.set.clone());
        (!loader.is_empty()).then_some(loader)
    }

    /// Whether the photos are drawn in the strips, in the tournament table
    /// and in the player report: the Scid's `gameInfo(photos)` preference
    /// (`[players] show_photos`, off by default as in the Scid). The player
    /// information window shows its photo regardless (M6-3e).
    pub fn show_player_photos(&self) -> bool {
        self.prefs.players.show_photos
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mychess_db::spelling::photo::PhotoSource;

    #[test]
    fn loader_is_none_without_photos() {
        let state = AppState::default();
        assert!(state.photo_loader().is_none());
        assert!(!state.show_player_photos());
    }

    #[test]
    fn loader_reads_a_photo_of_the_library() {
        let mut library = mychess_db::spelling::photo::PhotoLibrary::new();
        // GIF signature.
        let gif: std::sync::Arc<[u8]> = std::sync::Arc::from(&b"GIF89a\x01\x00\x01\x00"[..]);
        library.insert("Carlsen, Magnus", PhotoSource::Bytes(gif.clone()));
        let mut state = AppState::default();
        state.spelling.photos = crate::spelling_ui::Shared::new(library);
        let loader = state.photo_loader().expect("a library with a photo");
        let photo = loader.load("Carlsen, Magnus").expect("found");
        assert_eq!(photo.bytes, gif);
        assert!(loader.load("Nobody, At All").is_none());
        // Same library and spelling: equal.
        assert_eq!(Some(loader), state.photo_loader());
    }
}
