//! The five layout slots (spec M9-8, slice b): saving the arrangement on
//! screen into a slot, putting a slot back on the screen, and the question
//! that guards a slot that already holds one.
//!
//! The slots live in the preferences ([`mychess_app::LayoutPrefs`]); this
//! module only turns what is on screen into a slot and a slot into what is on
//! screen. Restoring opens the panels of the slot and nothing else: a slot
//! with the analysis panel opens it **without** starting an engine, because
//! the arrangement says where the panel is, never what runs in it.

use iced::{Task, window};
use mychess_app::{AppNotice, LayoutNotice, LayoutRestore, SlotWindow};

use super::{Message, Shell, UiMessage};
use crate::app_api;

impl Shell {
    /// Saves the arrangement on screen into the slot. A slot that already
    /// holds an arrangement asks first (spec M9-8 Q5, provisional).
    pub(super) fn save_layout_slot(&mut self, slot: u8) -> Task<Message> {
        if self.app.prefs.layouts.needs_confirmation(slot) {
            self.ui.dialogs.layout_overwrite = Some(slot);
            return Task::none();
        }
        self.write_layout_slot(slot)
    }

    /// The answer of the question "replace the arrangement of the slot?".
    pub(super) fn answer_layout_overwrite(&mut self, yes: bool) -> Task<Message> {
        let Some(slot) = self.ui.dialogs.layout_overwrite.take() else {
            return Task::none();
        };
        if yes {
            self.write_layout_slot(slot)
        } else {
            Task::none()
        }
    }

    /// Writes the arrangement and the window size into the slot.
    fn write_layout_slot(&mut self, slot: u8) -> Task<Message> {
        let panes = self.ui.layout_to_save();
        if !panes.is_valid() {
            return Task::none();
        }
        let window = self.ui.window_size.map(|size| SlotWindow {
            width: whole(size.width),
            height: whole(size.height),
            maximized: self.ui.window_maximized,
        });
        self.ui.status_notice = Some(AppNotice::Layout(LayoutNotice::Saved { slot }));
        self.dispatch(app_api::save_layout_slot(slot, panes, window))
    }

    /// Puts the slot on the screen. An empty slot (or one out of `1..=5`)
    /// changes nothing at all, as in the Scid.
    pub(super) fn restore_layout_slot(&mut self, slot: u8) -> Task<Message> {
        let Some(restore) = self.app.prefs.layouts.restore(slot) else {
            return Task::none();
        };
        self.apply_layout_restore(restore)
    }

    /// Puts the slot 1 on the screen when "load layout 1 at start-up" is on
    /// (spec M9-8). With the option off, or with the slot empty, nothing
    /// happens and the arrangement saved in `[layout]` is used instead. The
    /// status bar says nothing: the user did not ask for it now.
    pub(super) fn adopt_layout_slot(&mut self) -> Option<Task<Message>> {
        let restore = self.app.prefs.layouts.auto_load_restore()?;
        Some(self.show_layout(restore))
    }

    /// Shows the arrangement of `restore`, asks for its window size and says
    /// so in the status bar.
    fn apply_layout_restore(&mut self, restore: LayoutRestore) -> Task<Message> {
        let slot = restore.slot;
        let shown = self.show_layout(restore);
        self.ui.status_notice = Some(AppNotice::Layout(LayoutNotice::Restored { slot }));
        shown
    }

    /// Shows the arrangement of `restore` and asks for its window size.
    fn show_layout(&mut self, restore: LayoutRestore) -> Task<Message> {
        let LayoutRestore {
            slot: _,
            panes,
            window,
        } = restore;
        let shown = self.change_panes(|ui| ui.set_layout(&panes));
        let resize = window.map_or_else(Task::none, |window| {
            let size = iced::Size::new(logical(window.width), logical(window.height));
            let maximized = window.maximized;
            // A maximized slot maximizes; any other one leaves the maximized
            // state first, or the size would not take (spec M9-8, D4850).
            window::oldest().and_then(move |id| {
                if maximized {
                    window::maximize(id, true)
                } else {
                    window::maximize(id, false).chain(window::resize(id, size))
                }
            })
        });
        Task::batch([shown, resize])
    }

    /// Empties the slot and says so in the status bar. It asks nothing: the
    /// user can save the arrangement again (spec M9-8, slice c).
    pub(super) fn clear_layout_slot(&mut self, slot: u8) -> Task<Message> {
        if self.app.prefs.layouts.slot(slot).is_none() {
            return Task::none();
        }
        self.ui.status_notice = Some(AppNotice::Layout(LayoutNotice::Cleared { slot }));
        self.dispatch(app_api::clear_layout_slot(slot))
    }

    /// Turns "load layout 1 at start-up" on or off.
    pub(super) fn set_layout_auto_load(&mut self, on: bool) -> Task<Message> {
        self.dispatch(app_api::set_layout_auto_load(on))
    }
}

/// The message that saves the arrangement on screen into `slot`.
pub(crate) fn save(slot: u8) -> Message {
    Message::Ui(UiMessage::SaveLayoutSlot(slot))
}

/// The message that puts `slot` on the screen.
pub(crate) fn restore(slot: u8) -> Message {
    Message::Ui(UiMessage::RestoreLayoutSlot(slot))
}

/// The message that empties `slot`.
pub(crate) fn clear(slot: u8) -> Message {
    Message::Ui(UiMessage::ClearLayoutSlot(slot))
}

/// A size in whole logical pixels as a float. The sizes of a slot are
/// sanitized well below `u16::MAX`, so nothing is lost here.
fn logical(pixels: u32) -> f32 {
    u16::try_from(pixels).map_or(f32::from(u16::MAX), f32::from)
}

/// A logical size in whole pixels, bounded to what a `u32` holds.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // bounded below
fn whole(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.round().min(f32::from(u16::MAX)) as u32
    } else {
        0
    }
}
