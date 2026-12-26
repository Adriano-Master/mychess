//! The part of the shell that serves the header search window: the name of a
//! new saved search and the file dialog of "Open..." (spec M3-10c, D4741).

use iced::Task;
use mychess_app::{HeaderSearchMessage, Message as AppMessage};

use super::{Message, Shell};
use crate::host::SearchFileDialog;
use crate::windows::header_search_dialog::HeaderUiMessage;

impl Shell {
    /// An event of the header search window.
    pub(super) fn update_header_search(&mut self, message: HeaderUiMessage) -> Task<Message> {
        match message {
            HeaderUiMessage::Send(message) => self.dispatch(AppMessage::HeaderSearch(message)),
            HeaderUiMessage::Name(name) => {
                self.ui.dialogs.header_search.set_name(name);
                Task::none()
            }
            HeaderUiMessage::SaveNamed => {
                let name = self.ui.dialogs.header_search.name().trim().to_owned();
                if name.is_empty() {
                    return Task::none();
                }
                self.dispatch(AppMessage::HeaderSearch(HeaderSearchMessage::Save(name)))
            }
            HeaderUiMessage::PickFile => {
                let directory = self
                    .app
                    .header_search_view()
                    .and_then(|view| view.saved_dir);
                let dialog = SearchFileDialog::new(&self.i18n, directory);
                Task::perform(dialog.run(), |path| {
                    Message::HeaderUi(HeaderUiMessage::FilePicked(path))
                })
            }
            HeaderUiMessage::FilePicked(Some(path)) => self.dispatch(AppMessage::HeaderSearch(
                HeaderSearchMessage::OpenFile(path),
            )),
            HeaderUiMessage::FilePicked(None) => Task::none(),
        }
    }
}
