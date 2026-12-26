//! The part of the shell that serves the Arena tournaments of Lichess: the
//! events of their panel and windows, the flags the application raises
//! (show the panel, ask the password again), the visibility of the panel
//! that the polling follows, the clipboard and the attention of the window
//! when a tournament game starts (spec m8-13, phase c, D3965, D3971).

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use iced::{Task, window};
use mychess_app::Message as AppMessage;
use mychess_app::online::{ArenaMessage, OnlineMessage};

use super::{Message, Shell};
use crate::host;
use crate::windows::arena_ui::{ArenaConfirm, ArenaUiMessage};
use crate::windows::layout::PaneKind;
use crate::windows::online_ui::token_page;

/// The clock of the PC in milliseconds since the Unix epoch, for the
/// creation form: the preview and the absolute start need it and no view
/// reads a clock (D3943). A clock before 1970 counts as zero.
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Asks the window system to call the attention of the user. Replaced in
/// tests (a function pointer, like [`FolderOpener`](super::FolderOpener)).
pub type AttentionRequest = fn() -> Task<Message>;

/// The real request: a discreet one (the taskbar button flashes or the dock
/// icon bounces once; nothing steals the focus). `window::request_user_attention`
/// exists in iced 0.14 (`iced_runtime::window`).
pub fn request_window_attention() -> Task<Message> {
    window::oldest().and_then(|id| {
        window::request_user_attention(id, Some(window::UserAttention::Informational))
    })
}

impl Shell {
    /// An event of the panel or the windows of the tournaments.
    pub(super) fn update_arena(&mut self, message: ArenaUiMessage) -> Task<Message> {
        // The three events of the creation form carry the clock of the PC,
        // and the shell is the only place that reads it: a view that sent a
        // zero gets the real one here (D3943).
        let message = match message {
            ArenaUiMessage::CreateDialog { now_ms: 0 } => {
                ArenaUiMessage::CreateDialog { now_ms: now_ms() }
            }
            ArenaUiMessage::EditDialog { now_ms: 0 } => {
                ArenaUiMessage::EditDialog { now_ms: now_ms() }
            }
            ArenaUiMessage::FormSubmit { .. } => ArenaUiMessage::FormSubmit { now_ms: now_ms() },
            other => other,
        };
        match message {
            ArenaUiMessage::CopyLink => {
                // The box of a tournament just created copies its own link,
                // which is there before the panel has the tournament.
                let link = self
                    .app
                    .arena()
                    .created
                    .as_ref()
                    .map(|created| created.link.clone())
                    .or_else(|| self.app.arena().view().map(|view| view.header.link));
                return match link {
                    Some(link) => host::task(host::HostWork::WriteClipboard(link)),
                    None => Task::none(),
                };
            }
            ArenaUiMessage::ShowCreated => {
                self.ui.show_pane(PaneKind::Arena);
                let layout = self.remember_layout();
                let close = self.update_arena(ArenaUiMessage::DismissCreated);
                return Task::batch([layout, close]);
            }
            ArenaUiMessage::Reauthorize => {
                // The token in use cannot be replaced while the session is
                // open: the link of a token with the fourth scope is given
                // to the user (spec 3.1, decision D3980).
                return host::task(host::HostWork::WriteClipboard(token_page(true).to_owned()));
            }
            ArenaUiMessage::Confirm(true)
                if self.ui.dialogs.arena.confirm == Some(ArenaConfirm::Quit) =>
            {
                self.ui.dialogs.arena.confirm = None;
                return self.quit_after_books();
            }
            ArenaUiMessage::Tick(at) => self.ui.dialogs.arena.now = at,
            _ => {}
        }
        let out = self.ui.dialogs.arena.update(message, &self.app);
        self.run_outcome(out, None)
    }

    /// Opens the window of the link (menu and shortcut).
    pub(super) fn open_arena_dialog(&mut self) -> Task<Message> {
        self.update_arena(ArenaUiMessage::OpenDialog)
    }

    /// Opens the form that creates a tournament (menu and shortcut, D3940).
    pub(super) fn open_arena_create(&mut self) -> Task<Message> {
        self.update_arena(ArenaUiMessage::CreateDialog { now_ms: now_ms() })
    }

    /// Brings the visual state of the tournaments up to date with the
    /// application: the panel appears when a tournament is followed, the
    /// password is asked again, and the application learns whether the
    /// panel is in the layout.
    pub(super) fn sync_arena(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        if self.app.take_arena_show() {
            self.ui.show_pane(PaneKind::Arena);
            self.ui.dialogs.arena.tournament_shown();
            tasks.push(self.remember_layout());
        }
        if self.app.take_arena_ask_code() {
            self.ui.dialogs.arena.ask_code();
        }
        self.ui.dialogs.arena.sync(&self.app);
        let open = self.ui.is_open(PaneKind::Arena);
        if self.app.arena().panel_open != open {
            tasks.push(self.dispatch(AppMessage::Online(OnlineMessage::Arena(
                ArenaMessage::PanelVisible {
                    open,
                    at: Instant::now(),
                },
            ))));
        }
        Task::batch(tasks)
    }

    /// The attention of the window when a tournament game has just started
    /// (the sound of the start is already played by the application).
    pub(super) fn arena_game_attention(&self) -> Task<Message> {
        let tournament = self.app.online.phase.is_live()
            && self
                .app
                .online
                .game
                .as_ref()
                .is_some_and(mychess_app::online::OnlineGame::is_tournament);
        if tournament {
            (self.attention)()
        } else {
            Task::none()
        }
    }
}
