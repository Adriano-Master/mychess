//! The photos of players (spec M6-3e for the information window, M9-9d for
//! the strips, the tournament table and the player report; D4772, D4800 to
//! D4803).
//!
//! A photo takes two steps, both off the UI thread, and both started here,
//! after every update, next to `sync_tree`:
//!
//! 1. the name of a player is resolved to the bytes of an image file
//!    (`NamePhotos`, through the application's `PhotoLoader`: a loose
//!    photo is a file read);
//! 2. the bytes are decoded into pixels ([`PhotoCache`], keyed by content).
//!
//! `view` only looks the answers up, never reads a file and never decodes.
//! The information window is the exception to step 1: the application hands
//! its photo over already read, as part of the view of the window.

use std::sync::Arc;

use iced::Task;
use mychess_app::{PhotoLoader, PlayerPhoto};

use super::{Message, Shell, UiMessage};
use crate::photo::{self, MAX_IN_FLIGHT, MAX_WANTED, PhotoCache, PhotoDecoded};
use crate::player_photos::PhotoLookup;

/// The answer of a batch of name resolutions (step 1).
#[derive(Debug, Clone)]
pub struct PhotosResolved {
    /// The library the names were looked up in; an answer of another one is
    /// dropped (the spelling file or the photo folder changed meanwhile).
    pub loader: PhotoLoader,
    /// The photo of each name of the batch, `None` when it has none.
    pub found: Vec<(String, Option<PlayerPhoto>)>,
}

/// Runs `work` on a thread of its own and answers with `message`, which is
/// given `None` when the thread died without an answer (it panicked): the
/// caller then records a photo without a picture, so a broken one is not
/// asked for again and again.
///
/// A thread plus a `oneshot`, instead of tokio's `spawn_blocking` (the
/// project's usual choice): tokio is only a dev-dependency of this crate,
/// the runtime is the one of iced. Neither reading a photo file nor decoding
/// one may hold a worker of the executor (nor `update`). `None` when the
/// thread could not start; the caller then records nothing, so a passing
/// failure does not become a photo that is never tried again.
fn off_thread<T: Send + 'static>(
    name: &'static str,
    work: impl FnOnce() -> T + Send + 'static,
    message: impl FnOnce(Option<T>) -> Message + Send + 'static,
) -> Option<Task<Message>> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            // The receiver is gone when the shell went away.
            drop(sender.send(work()));
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, thread = name, "a photo worker could not start");
        return None;
    }
    Some(Task::future(async move { message(receiver.await.ok()) }))
}

impl Shell {
    /// Starts what the photos on screen still need: the resolution of the
    /// names that were never looked up, and the decoding of the bytes that
    /// are not in the cache. Does nothing once everything on screen is
    /// decoded, so it is cheap to call after every message.
    pub(super) fn sync_photos(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        // The library as it is now: another one forgets every name.
        let loader = self.app.photo_loader();
        self.ui.names.follow(loader.as_ref());
        let wanted_names = self.photo_names();
        // Step 1: resolve the names that are neither resolved nor running.
        if let Some(loader) = loader {
            let missing = self.ui.names.missing(&wanted_names);
            if !missing.is_empty() {
                self.ui.names.mark_resolving(&missing);
                let task = off_thread(
                    "photo-loader",
                    {
                        let (names, loader) = (missing.clone(), loader.clone());
                        move || {
                            names
                                .into_iter()
                                .map(|name| {
                                    let photo = loader.load(&name);
                                    (name, photo)
                                })
                                .collect::<Vec<_>>()
                        }
                    },
                    {
                        let lost = missing.clone();
                        move |found: Option<Vec<(String, Option<PlayerPhoto>)>>| {
                            let found = found.unwrap_or_else(|| {
                                lost.into_iter().map(|name| (name, None)).collect()
                            });
                            Message::Ui(UiMessage::PhotosResolved(PhotosResolved { loader, found }))
                        }
                    },
                );
                match task {
                    Some(task) => tasks.push(task),
                    None => self.ui.names.unmark_resolving(&missing),
                }
            }
        }
        // Step 2: the bytes on screen, the information window first (the
        // application gives that one already read).
        let mut wanted: Vec<Arc<[u8]>> = Vec::new();
        if let Some(photo) = self.app.player_info_photo() {
            wanted.push(Arc::clone(&photo.bytes));
        }
        for name in &wanted_names {
            if let Some(bytes) = self.ui.names.bytes_of(name) {
                let fresh = !wanted.iter().any(|b| Arc::ptr_eq(b, bytes));
                if fresh {
                    wanted.push(Arc::clone(bytes));
                }
            }
        }
        wanted.truncate(MAX_WANTED);
        tasks.extend(start_decodings(&mut self.ui.photos, &wanted));
        Task::batch(tasks)
    }

    /// The photos of players for `view`: `None` while the preference is
    /// off, and then nothing is drawn and nothing is decoded (spec M9-9,
    /// F4; the information window has its photo regardless, M6-3e).
    pub(crate) fn player_photos(&self) -> Option<PhotoLookup<'_>> {
        self.app
            .show_player_photos()
            .then(|| PhotoLookup::new(&self.ui.names, &self.ui.photos))
    }

    /// Stores a batch of resolved names. The next synchronization starts the
    /// decodings of the photos that came with it.
    pub(super) fn photos_resolved(&mut self, answer: PhotosResolved) {
        let on_screen = self.photo_names();
        self.ui
            .names
            .store(&answer.loader, answer.found, &on_screen);
    }

    /// The names whose photo is on screen, the most visible first and at
    /// most [`MAX_WANTED`] of them: the two strips, the player report and
    /// the visible rows of the tournament table. Empty when the preference
    /// is off (the information window does not go through a name).
    fn photo_names(&self) -> Vec<String> {
        if !self.app.show_player_photos() {
            return Vec::new();
        }
        let mut names = Vec::new();
        names.extend(self.strip_names());
        if let Some(name) = self.report_name() {
            names.push(name);
        }
        self.crosstable_names(&mut names);
        names.truncate(MAX_WANTED);
        names
    }

    /// The names of the two players of the strips on screen, which are the
    /// ones the board panel draws (a game against an engine, on Lichess or
    /// on FICS replaces them).
    fn strip_names(&self) -> Vec<String> {
        let d = &self.ui.dialogs;
        let strips = d
            .play
            .strips
            .as_ref()
            .or(d.online.strips.as_ref())
            .or(d.fics.strips.as_ref())
            .unwrap_or_else(|| crate::app_api::player_strips(&self.app));
        [&strips.white, &strips.black]
            .into_iter()
            .filter_map(|strip| strip.name.clone())
            .collect()
    }

    /// The name of the player of the report, while its window is open.
    fn report_name(&self) -> Option<String> {
        let view = self.app.player_report_view();
        view.open
            .then_some(view.report)
            .flatten()
            .map(|report| report.name.clone())
    }

    /// Adds the names of the rows of the tournament table that are built
    /// now. A table of hundreds of players only asks for what is on screen
    /// (the knockout has no photo column, so it asks for nothing).
    fn crosstable_names(&self, out: &mut Vec<String>) {
        let Some(table) = self.app.crosstable_table_view() else {
            return;
        };
        if table.mode == mychess_app::crosstable::CrossMode::Knockout {
            return;
        }
        let panels = &self.ui.dialogs.panels;
        let layout = match panels.cross_layout.as_ref() {
            Some(layout) if layout.is_of(&table, true) => Arc::clone(layout),
            // Only reached with the preference on, so the rows are the tall
            // ones that make room for a thumbnail.
            _ => Arc::new(crate::windows::crosstable_panel::CrossLayout::new(
                &table, true,
            )),
        };
        let (first, count, _, _) = crate::windows::crosstable_panel::row_window(
            layout.heights(),
            panels.cross_scroll,
            panels.cross_view_h,
        );
        out.extend(
            table
                .rows
                .iter()
                .skip(first)
                .take(count)
                .map(|row| row.name.clone()),
        );
    }
}

/// Starts the decodings of `wanted` that the cache does not know, at most
/// [`MAX_IN_FLIGHT`] running at a time (D4801): a table of two dozen rows
/// would otherwise start two dozen threads at once. The rest wait their
/// turn; each answer synchronizes again, which starts the next ones.
///
/// A hit by content only is turned into a hit by pointer here, in `update`,
/// so the lookups of `view` stay O(1).
fn start_decodings(cache: &mut PhotoCache, wanted: &[Arc<[u8]>]) -> Vec<Task<Message>> {
    let mut tasks = Vec::new();
    for bytes in wanted {
        if cache.touch(bytes) {
            continue;
        }
        if cache.in_flight() >= MAX_IN_FLIGHT {
            break;
        }
        let for_decoder = Arc::clone(bytes);
        let answer = Arc::clone(bytes);
        let task = off_thread(
            "photo-decoder",
            move || photo::decode(&for_decoder),
            move |handle| {
                Message::Ui(UiMessage::PhotoDecoded(PhotoDecoded {
                    bytes: answer,
                    handle: handle.flatten(),
                }))
            },
        );
        if let Some(task) = task {
            cache.start_keeping(bytes, wanted);
            tasks.push(task);
        }
    }
    tasks
}
