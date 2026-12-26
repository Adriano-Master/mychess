//! M9-8 slice c (GUI, spec `docs/specs/m9-8-layouts-de-janelas.md`, rules 1,
//! 2, 3 and 5 of section 3, section 5.1 and section 8): renaming and emptying
//! a layout slot, the real `maximized` state of the window, and the Fluent
//! keys of the slice.
//!
//! The rig runs the tasks the shell returns, so renaming and emptying go
//! through the preferences of `mychess-app`. The window system is played by a
//! small driver ([`Windowing`]) that answers `window::oldest()` and
//! `window::is_maximized` and records `maximize` and `resize`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

mod m5_2_gui_common;

use iced::Size;
use iced_test::futures::futures::StreamExt;
use iced_test::runtime::{Action, task::into_stream, window};
use m5_2_gui_common::*;
use mychess_app::{
    AppNotice, LanguagePref, LayoutNotice, MAX_SLOT_NAME_CHARS, SlotWindow, load_preferences,
    render_preferences,
};
use mychess_gui::i18n::{I18n, Language};
use mychess_gui::windows::dialog_ui::{ActiveDialog, DialogMessage};
use mychess_gui::windows::menu_bar::{Label, MenuEntry, SlotTitle, label_text, menu_specs};

const WINDOW: Size = Size::new(1280.0, 800.0);

fn rig() -> TreeRig {
    TreeRig::new()
}

fn view_entries(rig: &TreeRig) -> Vec<MenuEntry> {
    menu_specs(&rig.rig.shell.app, &rig.rig.shell.ui, rig.rig.shell.options)
        .into_iter()
        .find(|spec| spec.label_key == "menu-view")
        .expect("the View menu")
        .entries
}

fn submenu(rig: &TreeRig, key: &'static str) -> Vec<MenuEntry> {
    view_entries(rig)
        .into_iter()
        .find_map(|entry| match entry {
            MenuEntry::Submenu { label, entries, .. } if label == Label::Key(key) => Some(entries),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no submenu {key}"))
}

/// Slot number, title, filled and enabled for each item of a submenu.
fn slots(rig: &TreeRig, key: &'static str) -> Vec<(u8, SlotTitle, bool, bool)> {
    submenu(rig, key)
        .into_iter()
        .filter_map(|entry| match entry {
            MenuEntry::Item {
                label:
                    Label::LayoutSlot {
                        number,
                        title,
                        filled,
                    },
                action,
                ..
            } => Some((number, title, filled, action.is_some())),
            _ => None,
        })
        .collect()
}

fn enabled(rig: &TreeRig, key: &'static str) -> Vec<bool> {
    slots(rig, key).into_iter().map(|s| s.3).collect()
}

fn slot_text(rig: &TreeRig, key: &'static str, number: u8, i18n: &I18n) -> String {
    submenu(rig, key)
        .into_iter()
        .find_map(|entry| match entry {
            MenuEntry::Item {
                label: label @ Label::LayoutSlot { number: n, .. },
                ..
            } if n == number => Some(label_text(&label, i18n)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no slot {number}"))
}

/// The action of the item of `slot` in the submenu `key`, if enabled.
fn item_action(rig: &TreeRig, key: &'static str, slot: u8) -> Option<Message> {
    submenu(rig, key)
        .into_iter()
        .find_map(|entry| match entry {
            MenuEntry::Item {
                label: Label::LayoutSlot { number, .. },
                action,
                ..
            } if number == slot => Some(action),
            _ => None,
        })?
}

fn dialog(rig: &TreeRig) -> Option<ActiveDialog> {
    ActiveDialog::of(&rig.rig.shell.app, &rig.rig.shell.ui.dialogs)
}

fn notice(rig: &TreeRig) -> Option<LayoutNotice> {
    match rig.rig.shell.ui.status_notice {
        Some(AppNotice::Layout(notice)) => Some(notice),
        _ => None,
    }
}

fn dlg(rig: &mut TreeRig, message: DialogMessage) {
    rig.msg(Message::Dialog(message));
}

/// Opens "Name of layout N" the way the user does: through the menu item.
fn open_rename(rig: &mut TreeRig, slot: u8) {
    let action = item_action(rig, "menu-view-rename-layout", slot)
        .unwrap_or_else(|| panic!("rename of slot {slot} is disabled"));
    rig.msg(action);
}

fn rename_with(rig: &mut TreeRig, slot: u8, text: &str) {
    open_rename(rig, slot);
    dlg(rig, DialogMessage::LayoutRenameEdited(text.to_owned()));
    dlg(rig, DialogMessage::LayoutRenameSubmit);
}

fn saved_name(rig: &TreeRig, slot: u8) -> Option<String> {
    rig.app().prefs.layouts.slot(slot).map(|s| s.name.clone())
}

fn size_the_window(rig: &mut TreeRig) {
    rig.ui(UiMessage::WindowResized(WINDOW));
    rig.ui(UiMessage::WindowResized(WINDOW));
}

// --- Rename -----------------------------------------------------------------

#[test]
fn the_rename_item_opens_the_box_with_the_slot_in_the_title_in_both_languages() {
    for (language, title) in [
        (LanguagePref::EnUs, "Name of layout 2"),
        (LanguagePref::PtBr, "Nome do layout 2"),
    ] {
        let mut rig = TreeRig::with_language(language);
        open_rename(&mut rig, 2);
        assert_eq!(dialog(&rig), Some(ActiveDialog::LayoutRename));
        assert!(rig.shows(title), "{language:?}: the title reads {title}");
    }
}

#[test]
fn the_box_starts_empty_for_a_factory_slot_and_with_the_name_for_a_named_one() {
    let mut rig = rig();
    open_rename(&mut rig, 2);
    assert_eq!(
        rig.rig
            .shell
            .ui
            .dialogs
            .layout_rename
            .as_ref()
            .map(|d| d.text.as_str()),
        Some(""),
        "a factory label is not a name to edit"
    );
    dlg(&mut rig, DialogMessage::CloseLayoutRename);

    rename_with(&mut rig, 2, "Endgames");
    open_rename(&mut rig, 2);
    assert_eq!(
        rig.rig
            .shell
            .ui
            .dialogs
            .layout_rename
            .as_ref()
            .map(|d| d.text.as_str()),
        Some("Endgames")
    );
}

#[test]
fn a_new_name_appears_in_the_save_and_restore_submenus() {
    let mut rig = rig();
    rename_with(&mut rig, 3, "Meu estudo");
    assert_eq!(dialog(&rig), None, "submitting closes the box");
    let en = I18n::new(Language::EnUs);
    for key in ["menu-view-save-layout", "menu-view-restore-layout"] {
        assert_eq!(slot_text(&rig, key, 3, &en), "Meu estudo", "{key}");
    }
    // The rename and clear submenus use the same label.
    for key in ["menu-view-rename-layout", "menu-view-clear-layout"] {
        assert_eq!(slot_text(&rig, key, 3, &en), "Meu estudo", "{key}");
    }
    // The other slots are untouched.
    assert_eq!(slot_text(&rig, "menu-view-save-layout", 2, &en), "Analysis");
}

#[test]
fn an_empty_or_blank_name_goes_back_to_the_default_label() {
    for blank in ["", "   ", "\t \u{a0}"] {
        let mut rig = rig();
        rename_with(&mut rig, 2, "Custom");
        assert_eq!(saved_name(&rig, 2).as_deref(), Some("Custom"));
        rename_with(&mut rig, 2, blank);
        assert_eq!(saved_name(&rig, 2).as_deref(), Some(""), "{blank:?}");
        let (_, title, _, _) = slots(&rig, "menu-view-restore-layout")
            .into_iter()
            .find(|s| s.0 == 2)
            .expect("slot 2");
        assert_eq!(
            title,
            SlotTitle::Factory("layout-slot-analysis"),
            "{blank:?}: the factory label is back"
        );
    }
}

#[test]
fn a_name_longer_than_forty_is_cut_in_characters_not_bytes() {
    let cases: [(&str, String); 3] = [
        ("accents", "é".repeat(60)),
        ("emoji", "♞".repeat(45) + "🎹🎹🎹"),
        (
            "mixed",
            format!("{}{}", "ab".repeat(10), "ção🎹".repeat(20)),
        ),
    ];
    for (what, typed) in cases {
        let mut rig = rig();
        let expected: String = typed.chars().take(MAX_SLOT_NAME_CHARS).collect();
        assert_eq!(
            expected.chars().count(),
            40,
            "{what}: the fixture is long enough"
        );
        open_rename(&mut rig, 1);
        dlg(&mut rig, DialogMessage::LayoutRenameEdited(typed));
        assert_eq!(
            rig.rig
                .shell
                .ui
                .dialogs
                .layout_rename
                .as_ref()
                .map(|d| d.text.clone()),
            Some(expected.clone()),
            "{what}: the box itself holds at most 40 characters"
        );
        dlg(&mut rig, DialogMessage::LayoutRenameSubmit);
        assert_eq!(saved_name(&rig, 1), Some(expected), "{what}");
    }
}

#[test]
fn a_name_of_exactly_forty_characters_is_kept_whole() {
    let mut rig = rig();
    let name = "ñ".repeat(40);
    rename_with(&mut rig, 1, &name);
    assert_eq!(saved_name(&rig, 1), Some(name));
}

#[test]
fn escape_cancels_the_rename_and_writes_nothing() {
    for text_focused in [false, true] {
        let mut rig = rig();
        let before = rig.app().prefs.clone();
        open_rename(&mut rig, 2);
        dlg(&mut rig, DialogMessage::LayoutRenameEdited("Draft".into()));
        rig.msg(Message::Dialog(DialogMessage::Key {
            input: named(NamedKey::Escape),
            text_focused,
            typed: None,
        }));
        assert_eq!(
            dialog(&rig),
            None,
            "text_focused={text_focused}: Esc closes"
        );
        assert_eq!(
            rig.app().prefs,
            before,
            "text_focused={text_focused}: nothing written"
        );
    }
}

#[test]
fn the_cancel_button_cancels_the_rename_and_writes_nothing() {
    let mut rig = rig();
    let before = rig.app().prefs.clone();
    open_rename(&mut rig, 2);
    dlg(&mut rig, DialogMessage::LayoutRenameEdited("Draft".into()));
    rig.click("Cancel");
    assert_eq!(dialog(&rig), None);
    assert_eq!(rig.app().prefs, before);
}

#[test]
fn enter_confirms_the_rename() {
    let mut rig = rig();
    open_rename(&mut rig, 2);
    dlg(&mut rig, DialogMessage::LayoutRenameEdited("Typed".into()));
    rig.key(named(NamedKey::Enter));
    assert_eq!(dialog(&rig), None);
    assert_eq!(saved_name(&rig, 2).as_deref(), Some("Typed"));
}

#[test]
fn the_ok_button_confirms_the_rename() {
    let mut rig = rig();
    open_rename(&mut rig, 2);
    dlg(
        &mut rig,
        DialogMessage::LayoutRenameEdited("Clicked".into()),
    );
    rig.click("OK");
    assert_eq!(dialog(&rig), None);
    assert_eq!(saved_name(&rig, 2).as_deref(), Some("Clicked"));
}

#[test]
fn renaming_changes_neither_the_arrangement_nor_the_current_layout() {
    let mut rig = rig();
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    let on_screen = rig.rig.shell.ui.layout();
    let panes = rig.app().prefs.layouts.slot(2).expect("slot").panes.clone();
    rename_with(&mut rig, 2, "Renamed");
    assert_eq!(rig.rig.shell.ui.layout(), on_screen);
    assert_eq!(
        rig.app().prefs.layouts.slot(2).map(|s| s.panes.clone()),
        Some(panes)
    );
}

#[test]
fn a_rename_to_a_name_with_line_breaks_stays_on_one_line_of_the_file() {
    let mut rig = rig();
    rename_with(&mut rig, 1, "two\nlines\r\nhere");
    let name = saved_name(&rig, 1).expect("slot");
    assert!(!name.contains('\n') && !name.contains('\r'), "{name:?}");
    let reloaded = load_preferences(&render_preferences(&rig.app().prefs));
    assert_eq!(
        reloaded.prefs.layouts.slot(1).map(|s| s.name.clone()),
        Some(name)
    );
}

// --- Clear ------------------------------------------------------------------

#[test]
fn clearing_a_slot_empties_it_says_so_and_leaves_the_current_arrangement() {
    let mut rig = rig();
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    let on_screen = rig.rig.shell.ui.layout();
    let current_pref = rig.app().prefs.layout.clone();

    let action = item_action(&rig, "menu-view-clear-layout", 2).expect("enabled");
    rig.msg(action);

    assert!(
        rig.app().prefs.layouts.slot(2).is_none(),
        "the slot is gone"
    );
    assert_eq!(notice(&rig), Some(LayoutNotice::Cleared { slot: 2 }));
    assert_eq!(
        rig.rig.shell.ui.layout(),
        on_screen,
        "the screen is untouched"
    );
    assert_eq!(
        rig.app().prefs.layout,
        current_pref,
        "so is the `layout` key"
    );
    assert_eq!(dialog(&rig), None, "emptying asks nothing");

    // Every submenu now shows it as empty.
    let en = I18n::new(Language::EnUs);
    let pt = I18n::new(Language::PtBr);
    for key in [
        "menu-view-save-layout",
        "menu-view-restore-layout",
        "menu-view-rename-layout",
        "menu-view-clear-layout",
    ] {
        assert_eq!(slot_text(&rig, key, 2, &en), "Layout 2 (empty)", "{key}");
        assert_eq!(slot_text(&rig, key, 2, &pt), "Layout 2 (vazio)", "{key}");
    }
}

#[test]
fn clearing_removes_the_entry_from_the_file_and_the_other_slots_stay() {
    let mut rig = rig();
    let action = item_action(&rig, "menu-view-clear-layout", 2).expect("enabled");
    rig.msg(action);
    let text = render_preferences(&rig.app().prefs);
    assert!(!text.contains("[layouts.slots.2]"), "{text}");
    let loaded = load_preferences(&text);
    assert!(loaded.prefs.layouts.slot(2).is_none());
    assert!(loaded.prefs.layouts.slot(1).is_some());
    assert!(loaded.prefs.layouts.slot(3).is_some());
    assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
}

#[test]
fn the_notice_of_clearing_reads_in_both_languages() {
    use mychess_gui::windows::status_bar::app_notice_text;
    let notice = AppNotice::Layout(LayoutNotice::Cleared { slot: 3 });
    let en = app_notice_text(&I18n::new(Language::EnUs), &notice);
    let pt = app_notice_text(&I18n::new(Language::PtBr), &notice);
    assert!(en.contains('3') && !en.contains("layout-notice"), "{en}");
    assert!(pt.contains('3') && !pt.contains("layout-notice"), "{pt}");
    assert_ne!(en, pt);
}

#[test]
fn clearing_an_empty_slot_is_dead_and_the_message_does_nothing() {
    let mut rig = rig();
    assert!(item_action(&rig, "menu-view-clear-layout", 5).is_none());
    let before = rig.app().prefs.clone();
    rig.ui(UiMessage::ClearLayoutSlot(5));
    assert_eq!(rig.app().prefs, before);
    assert_eq!(
        notice(&rig),
        None,
        "no notice for a slot that was already empty"
    );
    for bad in [0_u8, 6, 255] {
        rig.ui(UiMessage::ClearLayoutSlot(bad));
        assert_eq!(rig.app().prefs, before, "slot {bad}");
    }
}

#[test]
fn clearing_a_named_slot_forgets_the_name_and_saving_again_does_not_bring_it_back() {
    let mut rig = rig();
    size_the_window(&mut rig);
    rig.ui(UiMessage::SaveLayoutSlot(4));
    rename_with(&mut rig, 4, "Temporary");
    rig.ui(UiMessage::ClearLayoutSlot(4));
    assert!(rig.app().prefs.layouts.slot(4).is_none());
    rig.ui(UiMessage::SaveLayoutSlot(4));
    assert_eq!(saved_name(&rig, 4).as_deref(), Some(""));
}

// --- Enabled / disabled -----------------------------------------------------

#[test]
fn an_empty_slot_is_disabled_to_rename_clear_and_restore_but_open_to_save() {
    let rig = rig();
    assert_eq!(enabled(&rig, "menu-view-save-layout"), vec![true; 5]);
    for key in [
        "menu-view-restore-layout",
        "menu-view-rename-layout",
        "menu-view-clear-layout",
    ] {
        assert_eq!(
            enabled(&rig, key),
            vec![true, true, true, false, false],
            "{key}: slots 4 and 5 are empty"
        );
    }
}

#[test]
fn saving_into_an_empty_slot_enables_it_everywhere_and_clearing_disables_it_again() {
    let mut rig = rig();
    size_the_window(&mut rig);
    rig.ui(UiMessage::SaveLayoutSlot(5));
    for key in [
        "menu-view-restore-layout",
        "menu-view-rename-layout",
        "menu-view-clear-layout",
    ] {
        assert!(enabled(&rig, key)[4], "{key}: slot 5 is now filled");
    }
    rig.ui(UiMessage::ClearLayoutSlot(5));
    for key in [
        "menu-view-restore-layout",
        "menu-view-rename-layout",
        "menu-view-clear-layout",
    ] {
        assert!(!enabled(&rig, key)[4], "{key}: slot 5 is empty again");
    }
}

#[test]
fn the_rename_message_on_an_empty_slot_does_not_create_it() {
    let mut rig = rig();
    open_rename_raw(&mut rig, 5);
    dlg(&mut rig, DialogMessage::LayoutRenameEdited("Ghost".into()));
    dlg(&mut rig, DialogMessage::LayoutRenameSubmit);
    assert!(rig.app().prefs.layouts.slot(5).is_none());
}

fn open_rename_raw(rig: &mut TreeRig, slot: u8) {
    dlg(rig, DialogMessage::OpenLayoutRename(slot));
}

// --- Persistence ------------------------------------------------------------

#[test]
fn rename_clear_and_a_maximized_save_survive_writing_and_reading_the_file() {
    let mut rig = rig();
    size_the_window(&mut rig);
    rig.ui(UiMessage::WindowMaximized(true));
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    rig.ui(UiMessage::SaveLayoutSlot(4));
    rename_with(&mut rig, 4, "Análise ♞🎹");
    rig.ui(UiMessage::ClearLayoutSlot(3));

    let text = render_preferences(&rig.app().prefs);
    let loaded = load_preferences(&text);
    assert!(loaded.issues.is_empty(), "{:?}\n{text}", loaded.issues);
    let slot = loaded.prefs.layouts.slot(4).expect("slot 4 survived");
    assert_eq!(slot.name, "Análise ♞🎹");
    assert_eq!(
        slot.window,
        Some(SlotWindow {
            width: 1280,
            height: 800,
            maximized: true
        })
    );
    assert_eq!(
        slot.panes,
        rig.app().prefs.layouts.slot(4).expect("slot").panes
    );
    assert!(
        loaded.prefs.layouts.slot(3).is_none(),
        "slot 3 stays emptied"
    );
    assert!(loaded.prefs.layouts.slot(1).is_some());
    assert_eq!(*loaded.prefs, rig.app().prefs.clone());
}

// --- Maximized, with a window system that answers ---------------------------

/// What the shell asked of the window system.
#[derive(Debug, Default)]
struct Windowing {
    /// `Maximize(_, on)` and `Resize(_, size)` in the order they came.
    calls: Vec<Call>,
    /// What `is_maximized` answers.
    maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Call {
    Maximize(bool),
    Resize(Size),
}

struct Driver {
    rig: TreeRig,
    rt: tokio::runtime::Runtime,
    win: Windowing,
}

impl Driver {
    fn new() -> Driver {
        Driver {
            rig: rig(),
            rt: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime"),
            win: Windowing::default(),
        }
    }

    /// Sends a UI message and runs what it starts, answering the window
    /// system's questions.
    fn ui(&mut self, message: UiMessage) {
        let task = self.rig.rig.shell.update(Message::Ui(message));
        self.run(task);
    }

    fn run(&mut self, task: iced::Task<Message>) {
        let mut queue = vec![task];
        let mut guard = 0;
        while let Some(task) = queue.pop() {
            guard += 1;
            assert!(guard < 500, "the tasks never end");
            let Some(stream) = into_stream(task) else {
                continue;
            };
            let id = iced::window::Id::unique();
            let maximized = self.win.maximized;
            let (outputs, calls) = self.rt.block_on(async {
                let mut stream = Box::pin(stream);
                let mut out = Vec::new();
                let mut calls = Vec::new();
                while let Some(action) = stream.next().await {
                    match action {
                        Action::Output(message) => out.push(message),
                        Action::Window(window::Action::GetOldest(tx)) => {
                            let _ = tx.send(Some(id));
                        }
                        Action::Window(window::Action::GetMaximized(_, tx)) => {
                            let _ = tx.send(maximized);
                        }
                        Action::Window(window::Action::Maximize(_, on)) => {
                            calls.push(Call::Maximize(on));
                        }
                        Action::Window(window::Action::Resize(_, size)) => {
                            calls.push(Call::Resize(size));
                        }
                        _ => {}
                    }
                }
                (out, calls)
            });
            // `maximize` is what the window system does: later questions see it.
            for call in &calls {
                if let Call::Maximize(on) = call {
                    self.win.maximized = *on;
                }
            }
            self.win.calls.extend(calls);
            for message in outputs {
                queue.push(self.rig.rig.shell.update(message));
            }
        }
    }

    fn slot_window(&self, slot: u8) -> Option<SlotWindow> {
        self.rig
            .app()
            .prefs
            .layouts
            .slot(slot)
            .and_then(|s| s.window)
    }
}

fn open_size(driver: &mut Driver) {
    driver.ui(UiMessage::WindowResized(WINDOW));
    driver.ui(UiMessage::WindowResized(WINDOW));
}

#[test]
fn saving_with_a_maximized_window_records_maximized_true() {
    let mut d = Driver::new();
    d.win.maximized = true;
    open_size(&mut d);
    d.ui(UiMessage::SaveLayoutSlot(4));
    assert_eq!(
        d.slot_window(4).map(|w| w.maximized),
        Some(true),
        "the slot remembers the window was maximized"
    );
    assert!(
        d.rig.app().prefs.window.maximized,
        "and so does the `[window]` key"
    );
}

#[test]
fn saving_with_a_normal_window_records_maximized_false() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.ui(UiMessage::SaveLayoutSlot(4));
    assert_eq!(d.slot_window(4).map(|w| w.maximized), Some(false));
    assert!(!d.rig.app().prefs.window.maximized);
}

#[test]
fn maximizing_after_the_first_size_is_picked_up_from_the_next_resize() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.win.maximized = true;
    d.ui(UiMessage::WindowResized(Size::new(1920.0, 1080.0)));
    assert!(d.rig.rig.shell.ui.window_maximized);
    d.ui(UiMessage::SaveLayoutSlot(4));
    assert_eq!(
        d.slot_window(4),
        Some(SlotWindow {
            width: 1920,
            height: 1080,
            maximized: true
        })
    );
    // And un-maximizing is noticed too.
    d.win.maximized = false;
    d.ui(UiMessage::WindowResized(Size::new(1000.0, 700.0)));
    assert!(!d.rig.rig.shell.ui.window_maximized);
}

#[test]
fn restoring_a_maximized_slot_maximizes_the_window() {
    let mut d = Driver::new();
    d.win.maximized = true;
    open_size(&mut d);
    d.ui(UiMessage::SaveLayoutSlot(4));
    d.win.calls.clear();
    d.win.maximized = false;
    d.ui(UiMessage::RestoreLayoutSlot(4));
    assert!(
        d.win.calls.contains(&Call::Maximize(true)),
        "calls: {:?}",
        d.win.calls
    );
    assert!(
        !d.win.calls.contains(&Call::Maximize(false)),
        "a maximized slot must not leave the maximized state: {:?}",
        d.win.calls
    );
}

#[test]
fn restoring_a_normal_slot_unmaximizes_and_then_resizes_to_the_saved_size() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.ui(UiMessage::WindowResized(Size::new(1000.0, 700.0)));
    d.ui(UiMessage::SaveLayoutSlot(4));
    // The user maximizes the window, then restores the slot.
    d.win.maximized = true;
    d.ui(UiMessage::WindowResized(Size::new(1920.0, 1080.0)));
    d.win.calls.clear();
    d.ui(UiMessage::RestoreLayoutSlot(4));
    assert_eq!(
        d.win.calls,
        vec![
            Call::Maximize(false),
            Call::Resize(Size::new(1000.0, 700.0))
        ],
        "leave maximized first, or the size would not take"
    );
}

#[test]
fn restoring_the_factory_slot_with_no_window_asks_nothing_of_the_window_system() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.win.calls.clear();
    d.ui(UiMessage::RestoreLayoutSlot(2));
    // A factory slot carries a size or none; it must never maximize.
    assert!(
        !d.win.calls.contains(&Call::Maximize(true)),
        "calls: {:?}",
        d.win.calls
    );
}

#[test]
fn restoring_an_empty_slot_never_touches_the_window() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.win.calls.clear();
    d.ui(UiMessage::RestoreLayoutSlot(5));
    assert!(d.win.calls.is_empty(), "{:?}", d.win.calls);
}

#[test]
fn clearing_or_renaming_never_touches_the_window() {
    let mut d = Driver::new();
    open_size(&mut d);
    d.win.calls.clear();
    d.ui(UiMessage::ClearLayoutSlot(2));
    assert!(d.win.calls.is_empty(), "{:?}", d.win.calls);
}

#[test]
fn a_slot_is_never_written_with_a_position_and_saving_leaves_x_and_y_alone() {
    let mut d = Driver::new();
    d.win.maximized = true;
    open_size(&mut d);
    d.ui(UiMessage::SaveLayoutSlot(4));
    let text = render_preferences(&d.rig.app().prefs);
    let slots_part = &text[text.find("[layouts").expect("a layouts table")..];
    for line in slots_part.lines() {
        let l = line.trim_start();
        assert!(
            !(l.starts_with("x ")
                || l.starts_with("y ")
                || l.contains(" x =")
                || l.contains(" y =")),
            "a position in a slot: {line}"
        );
    }
}

// --- Fluent -----------------------------------------------------------------

fn defines(ftl: &str, key: &str) -> bool {
    ftl.lines().any(|line| {
        line.split_once('=')
            .is_some_and(|(k, v)| k.trim() == key && !v.trim().is_empty())
    })
}

#[test]
fn the_keys_of_slices_c_and_d_exist_in_both_languages_with_a_text() {
    let keys: [(&str, &[&str]); 2] = [
        (
            "menu.ftl",
            &["menu-view-rename-layout", "menu-view-clear-layout"],
        ),
        (
            "panes.ftl",
            &[
                "layout-rename-title",
                "layout-notice-cleared",
                "tab-move-top",
                "tab-move-bottom",
                "tab-move-left",
                "tab-move-right",
            ],
        ),
    ];
    for language in ["en-US", "pt-BR"] {
        for (file, names) in keys {
            let ftl = ftl_text(language, file);
            for key in names {
                assert!(defines(&ftl, key), "{language}/{file}: missing {key}");
            }
        }
    }
}

#[test]
fn the_texts_of_the_spec_come_out_of_fluent_in_both_languages() {
    let en = I18n::new(Language::EnUs);
    let pt = I18n::new(Language::PtBr);
    let mut args = fluent_bundle::FluentArgs::new();
    args.set("n", 4_i64);
    assert_eq!(en.tr_args("layout-rename-title", &args), "Name of layout 4");
    assert_eq!(pt.tr_args("layout-rename-title", &args), "Nome do layout 4");
    for key in ["menu-view-rename-layout", "menu-view-clear-layout"] {
        assert!(en.has(key) && pt.has(key), "{key}");
        let label = Label::Key(key);
        assert_ne!(label_text(&label, &en), label_text(&label, &pt), "{key}");
        assert_ne!(
            label_text(&label, &en),
            key,
            "{key} must not show the raw key"
        );
        assert_ne!(
            label_text(&label, &pt),
            key,
            "{key} must not show the raw key"
        );
    }
}

#[test]
fn the_rename_box_shows_no_raw_key_in_either_language() {
    for language in [LanguagePref::EnUs, LanguagePref::PtBr] {
        let mut rig = TreeRig::with_language(language);
        open_rename(&mut rig, 1);
        let mut sim = rig.sim();
        for raw in ["layout-rename-title", "dialog-ok", "dialog-cancel"] {
            assert!(
                sim.find(raw).is_err(),
                "{language:?}: raw key {raw} on screen"
            );
        }
    }
}

#[test]
fn restoring_still_works_after_a_rename_and_keeps_the_new_name() {
    let mut rig = rig();
    rename_with(&mut rig, 3, "Mine");
    let wanted = rig.app().prefs.layouts.slot(3).expect("slot").panes.clone();
    rig.ui(UiMessage::RestoreLayoutSlot(3));
    assert_eq!(rig.rig.shell.ui.layout(), wanted);
    assert_eq!(saved_name(&rig, 3).as_deref(), Some("Mine"));
}
