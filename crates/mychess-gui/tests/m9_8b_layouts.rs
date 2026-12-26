//! M9-8 slice b (GUI, spec `docs/specs/m9-8-layouts-de-janelas.md`): the five
//! layout slots in the View menu — saving the arrangement on screen into a
//! slot, putting a slot back, the question that guards a slot that already
//! holds one, "load layout 1 at start-up" and the Full screen item.
//!
//! The rig runs the tasks the shell returns, so saving really goes through
//! the preferences of `mychess-app`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

mod m5_2_gui_common;

use iced::Size;
use m5_2_gui_common::*;
use mychess_app::{Action, LayoutNode, LayoutNotice, LoadedPreferences, Preferences, SlotWindow};
use mychess_gui::i18n::{I18n, Language};
use mychess_gui::windows::dialog_ui::ActiveDialog;
use mychess_gui::windows::menu_bar::{Label, MenuEntry, SlotTitle, label_text, menu_specs};

/// A size the window reports twice: the first report is the size it opened
/// with, so only a second one counts as a change (`on_window_resized`).
const WINDOW: Size = Size::new(1280.0, 800.0);

fn rig() -> TreeRig {
    TreeRig::new()
}

/// The entries of the View menu.
fn view_entries(rig: &TreeRig) -> Vec<MenuEntry> {
    menu_specs(&rig.rig.shell.app, &rig.rig.shell.ui, rig.rig.shell.options)
        .into_iter()
        .find(|spec| spec.label_key == "menu-view")
        .expect("the View menu")
        .entries
}

/// The entries of the submenu `key` of the View menu.
fn submenu(rig: &TreeRig, key: &'static str) -> Vec<MenuEntry> {
    view_entries(rig)
        .into_iter()
        .find_map(|entry| match entry {
            MenuEntry::Submenu { label, entries, .. } if label == Label::Key(key) => Some(entries),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no submenu {key}"))
}

/// An item of the View menu by its key.
fn view_item(rig: &TreeRig, key: &'static str) -> MenuEntry {
    view_entries(rig)
        .into_iter()
        .find(|entry| matches!(entry, MenuEntry::Item { label, .. } if *label == Label::Key(key)))
        .unwrap_or_else(|| panic!("no item {key}"))
}

/// The slot, its name and whether it is enabled, for every item of a submenu.
fn slots(entries: &[MenuEntry]) -> Vec<(u8, SlotTitle, bool, bool)> {
    entries
        .iter()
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
            } => Some((*number, title.clone(), *filled, action.is_some())),
            _ => None,
        })
        .collect()
}

/// What the user reads in the item of the slot.
fn slot_text(rig: &TreeRig, submenu_key: &'static str, number: u8, i18n: &I18n) -> String {
    submenu(rig, submenu_key)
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

/// Puts the window size on the record (the first report is the opening size).
fn size_the_window(rig: &mut TreeRig) {
    rig.ui(UiMessage::WindowResized(WINDOW));
    rig.ui(UiMessage::WindowResized(WINDOW));
}

fn save(rig: &mut TreeRig, slot: u8) {
    rig.ui(UiMessage::SaveLayoutSlot(slot));
}

fn restore(rig: &mut TreeRig, slot: u8) {
    rig.ui(UiMessage::RestoreLayoutSlot(slot));
}

fn dialog(rig: &TreeRig) -> Option<ActiveDialog> {
    ActiveDialog::of(&rig.rig.shell.app, &rig.rig.shell.ui.dialogs)
}

fn notice(rig: &TreeRig) -> Option<LayoutNotice> {
    match rig.rig.shell.ui.status_notice {
        Some(mychess_app::AppNotice::Layout(notice)) => Some(notice),
        _ => None,
    }
}

// --- The two submenus -------------------------------------------------------

#[test]
fn the_two_submenus_list_the_five_slots_in_order() {
    let rig = rig();
    for key in ["menu-view-save-layout", "menu-view-restore-layout"] {
        let numbers: Vec<u8> = slots(&submenu(&rig, key))
            .into_iter()
            .map(|(n, ..)| n)
            .collect();
        assert_eq!(numbers, vec![1, 2, 3, 4, 5], "{key}");
    }
}

#[test]
fn the_factory_slots_are_named_and_the_empty_ones_say_so() {
    let rig = rig();
    let saving = slots(&submenu(&rig, "menu-view-save-layout"));
    assert_eq!(
        saving
            .iter()
            .map(|(_, title, ..)| title.clone())
            .collect::<Vec<_>>(),
        vec![
            SlotTitle::Factory("layout-slot-default"),
            SlotTitle::Factory("layout-slot-analysis"),
            SlotTitle::Factory("layout-slot-database"),
            SlotTitle::Numbered,
            SlotTitle::Numbered,
        ]
    );
    assert_eq!(
        saving
            .iter()
            .map(|(_, _, filled, _)| *filled)
            .collect::<Vec<_>>(),
        vec![true, true, true, false, false],
        "slots 1 to 3 come from the factory, 4 and 5 are empty"
    );

    let en = I18n::new(Language::EnUs);
    let pt = I18n::new(Language::PtBr);
    assert_eq!(
        slot_text(&rig, "menu-view-save-layout", 2, &en),
        "Analysis",
        "a factory slot reads by its translated name"
    );
    assert_eq!(slot_text(&rig, "menu-view-save-layout", 2, &pt), "Análise");
    assert_eq!(
        slot_text(&rig, "menu-view-save-layout", 5, &en),
        "Layout 5 (empty)"
    );
    assert_eq!(
        slot_text(&rig, "menu-view-save-layout", 5, &pt),
        "Layout 5 (vazio)"
    );
}

#[test]
fn an_empty_slot_can_be_saved_into_but_not_restored() {
    let rig = rig();
    let enabled = |key: &'static str| -> Vec<bool> {
        slots(&submenu(&rig, key))
            .into_iter()
            .map(|(.., enabled)| enabled)
            .collect()
    };
    assert_eq!(
        enabled("menu-view-save-layout"),
        vec![true; 5],
        "every slot can be written to"
    );
    assert_eq!(
        enabled("menu-view-restore-layout"),
        vec![true, true, true, false, false],
        "an empty slot has nothing to put on the screen"
    );
}

// --- Saving -----------------------------------------------------------------

#[test]
fn saving_an_empty_slot_stores_the_arrangement_and_the_window_size() {
    let mut rig = rig();
    size_the_window(&mut rig);
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    let shown = rig.rig.shell.ui.layout_to_save();
    save(&mut rig, 4);

    let slot = rig.app().prefs.layouts.slot(4).expect("the slot is filled");
    assert_eq!(slot.panes, shown, "the arrangement on screen was stored");
    assert_eq!(
        slot.window,
        Some(SlotWindow {
            width: 1280,
            height: 800,
            maximized: false,
        })
    );
    assert_eq!(
        notice(&rig),
        Some(LayoutNotice::Saved { slot: 4 }),
        "the status bar says which slot was saved"
    );
    assert_eq!(dialog(&rig), None, "an empty slot asks nothing");
}

#[test]
fn saving_over_a_slot_asks_first_and_refusing_keeps_it() {
    let mut rig = rig();
    let before = rig.app().prefs.layouts.slot(1).expect("factory").clone();
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    save(&mut rig, 1);
    assert_eq!(dialog(&rig), Some(ActiveDialog::LayoutOverwrite));
    assert_eq!(
        rig.app().prefs.layouts.slot(1),
        Some(&before),
        "nothing is written before the answer"
    );

    rig.ui(UiMessage::AnswerLayoutOverwrite(false));
    assert_eq!(dialog(&rig), None, "the question is gone");
    assert_eq!(
        rig.app().prefs.layouts.slot(1),
        Some(&before),
        "refusing leaves the slot intact"
    );
    assert_eq!(notice(&rig), None, "nothing was saved, nothing is said");
}

#[test]
fn accepting_the_question_replaces_the_arrangement() {
    let mut rig = rig();
    let before = rig.app().prefs.layouts.slot(1).expect("factory").clone();
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    let shown = rig.rig.shell.ui.layout_to_save();
    save(&mut rig, 1);
    rig.ui(UiMessage::AnswerLayoutOverwrite(true));

    let slot = rig.app().prefs.layouts.slot(1).expect("still filled");
    assert_ne!(slot.panes, before.panes, "the arrangement changed");
    assert_eq!(slot.panes, shown);
    assert_eq!(notice(&rig), Some(LayoutNotice::Saved { slot: 1 }));
    assert_eq!(dialog(&rig), None);
}

#[test]
fn a_slot_keeps_its_name_when_it_is_written_again() {
    let mut rig = rig();
    let mut prefs = Preferences::default();
    prefs.general.language = mychess_app::LanguagePref::EnUs;
    prefs.layouts.slots[3] = Some(mychess_app::LayoutSlot {
        name: "Study".to_owned(),
        window: None,
        panes: LayoutNode::default_layout(),
    });
    rig.app_msg(AppMessage::PreferencesLoaded(LoadedPreferences {
        prefs: Box::new(prefs),
        issues: Vec::new(),
    }));
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    save(&mut rig, 4);
    rig.ui(UiMessage::AnswerLayoutOverwrite(true));

    assert_eq!(
        rig.app().prefs.layouts.slot(4).map(|s| s.name.as_str()),
        Some("Study"),
        "saving keeps the name the user gave"
    );
    assert_eq!(
        slot_text(
            &rig,
            "menu-view-restore-layout",
            4,
            &I18n::new(Language::EnUs)
        ),
        "Study",
        "the name is what the menus show"
    );
}

// --- Restoring --------------------------------------------------------------

#[test]
fn restoring_a_slot_puts_its_arrangement_on_the_screen() {
    let mut rig = rig();
    let wanted = rig
        .app()
        .prefs
        .layouts
        .slot(3)
        .expect("factory")
        .panes
        .clone();
    assert_ne!(
        rig.rig.shell.ui.layout(),
        wanted,
        "the database arrangement is not the one on screen"
    );

    restore(&mut rig, 3);
    assert_eq!(rig.rig.shell.ui.layout(), wanted);
    assert_eq!(notice(&rig), Some(LayoutNotice::Restored { slot: 3 }));
}

#[test]
fn restoring_an_empty_slot_changes_nothing() {
    let mut rig = rig();
    let before = rig.rig.shell.ui.layout();
    let prefs = rig.app().prefs.clone();
    restore(&mut rig, 5);
    assert_eq!(rig.rig.shell.ui.layout(), before, "the screen is untouched");
    assert_eq!(rig.app().prefs, prefs, "and so are the preferences");
    assert_eq!(notice(&rig), None, "the status bar says nothing");
}

#[test]
fn restoring_the_analysis_arrangement_opens_the_panel_without_an_engine() {
    let mut rig = rig();
    restore(&mut rig, 2);
    assert!(
        rig.rig.shell.ui.is_open(PaneKind::Analysis),
        "the analysis panel is on screen"
    );
    assert!(
        rig.app().engine_runs().is_empty(),
        "restoring an arrangement starts no engine"
    );
}

// --- Start-up ---------------------------------------------------------------

/// The preferences a session is read with: `layout` holds the arrangement of
/// the last session and slot 1 a different one.
fn prefs_with_slot_one(auto_load: bool) -> Preferences {
    let mut prefs = Preferences::default();
    prefs.general.language = mychess_app::LanguagePref::EnUs;
    prefs.layout = Some(LayoutNode::default_layout().open(PaneKind::GameList));
    prefs.layouts.auto_load = auto_load;
    prefs.layouts.slots[0] = Some(mychess_app::LayoutSlot {
        name: String::new(),
        window: None,
        panes: LayoutNode::default_layout().open(PaneKind::Tree),
    });
    prefs
}

fn boot_with(prefs: Preferences) -> TreeRig {
    let mut rig = rig();
    rig.app_msg(AppMessage::PreferencesLoaded(LoadedPreferences {
        prefs: Box::new(prefs),
        issues: Vec::new(),
    }));
    rig
}

#[test]
fn with_the_option_on_the_session_opens_in_slot_one() {
    let rig = boot_with(prefs_with_slot_one(true));
    assert!(
        rig.rig.shell.ui.is_open(PaneKind::Tree),
        "slot 1 was put on the screen"
    );
    assert!(
        !rig.rig.shell.ui.is_open(PaneKind::GameList),
        "not the arrangement of the last session"
    );
    assert_eq!(notice(&rig), None, "a start-up is not news for the user");
}

#[test]
fn with_the_option_off_the_session_opens_in_the_last_arrangement() {
    let rig = boot_with(prefs_with_slot_one(false));
    assert!(rig.rig.shell.ui.is_open(PaneKind::GameList));
    assert!(!rig.rig.shell.ui.is_open(PaneKind::Tree));
}

#[test]
fn with_the_option_on_and_slot_one_empty_the_last_arrangement_opens() {
    let mut prefs = prefs_with_slot_one(true);
    prefs.layouts.slots[0] = None;
    let rig = boot_with(prefs);
    assert!(
        rig.rig.shell.ui.is_open(PaneKind::GameList),
        "an empty slot 1 is no reason to lose the arrangement"
    );
}

#[test]
fn the_start_up_item_follows_the_preference_and_writes_it() {
    let mut rig = rig();
    let item = view_item(&rig, "menu-view-layout-auto-load");
    let MenuEntry::Item {
        checked, action, ..
    } = item
    else {
        panic!("the start-up option is an item");
    };
    assert_eq!(checked, Some(false), "it starts off (spec Q1)");

    rig.msg(action.expect("the item does something"));
    assert!(rig.app().prefs.layouts.auto_load, "the preference is on");
    let MenuEntry::Item { checked, .. } = view_item(&rig, "menu-view-layout-auto-load") else {
        panic!("item");
    };
    assert_eq!(checked, Some(true), "and the check follows");
}

// --- Full screen ------------------------------------------------------------

#[test]
fn the_full_screen_item_shows_f11_and_follows_the_state() {
    let mut rig = rig();
    let MenuEntry::Item {
        shortcut,
        action,
        checked,
        ..
    } = view_item(&rig, "menu-view-full-screen")
    else {
        panic!("Full screen is an item");
    };
    assert_eq!(checked, Some(false), "it starts off");
    assert_eq!(
        shortcut.map(|binding| binding.to_string()),
        Some("F11".to_owned()),
        "the shortcut is shown next to the item"
    );

    rig.msg(action.expect("the item does something"));
    assert!(rig.rig.shell.ui.fullscreen, "the menu turns it on");
    let MenuEntry::Item { checked, .. } = view_item(&rig, "menu-view-full-screen") else {
        panic!("item");
    };
    assert_eq!(checked, Some(true), "and the check follows");

    rig.ui(UiMessage::Action(Action::FullScreen));
    assert!(!rig.rig.shell.ui.fullscreen, "the key turns it off again");
}

#[test]
fn the_keyboard_answers_of_the_question_keep_the_slot() {
    for key in [NamedKey::Escape, NamedKey::Enter] {
        let mut rig = rig();
        let before = rig.app().prefs.layouts.slot(2).expect("factory").clone();
        rig.ui(UiMessage::TogglePane(PaneKind::Tree));
        save(&mut rig, 2);
        assert_eq!(dialog(&rig), Some(ActiveDialog::LayoutOverwrite));

        rig.key(named(key));
        assert_eq!(dialog(&rig), None, "{key:?} closes the question");
        assert_eq!(
            rig.app().prefs.layouts.slot(2),
            Some(&before),
            "{key:?} takes the safe answer and keeps the arrangement"
        );
    }
}

#[test]
fn the_question_is_on_the_screen_with_the_name_of_the_slot() {
    let mut rig = rig();
    rig.ui(UiMessage::TogglePane(PaneKind::Tree));
    save(&mut rig, 3);
    let mut sim = rig.sim();
    assert!(
        sim.find("Replace layout").is_ok(),
        "the question has its title"
    );
    assert!(
        sim.find("Database").is_ok(),
        "and names the slot it would replace"
    );
}

#[test]
fn the_status_bar_names_the_slot_in_both_languages() {
    use mychess_gui::windows::status_bar::app_notice_text;
    let saved = mychess_app::AppNotice::Layout(LayoutNotice::Saved { slot: 2 });
    let restored = mychess_app::AppNotice::Layout(LayoutNotice::Restored { slot: 5 });
    assert_eq!(
        app_notice_text(&I18n::new(Language::EnUs), &saved),
        "Layout 2 saved"
    );
    assert_eq!(
        app_notice_text(&I18n::new(Language::PtBr), &saved),
        "Layout 2 salvo"
    );
    assert_eq!(
        app_notice_text(&I18n::new(Language::EnUs), &restored),
        "Layout 5 restored"
    );
    assert_eq!(
        app_notice_text(&I18n::new(Language::PtBr), &restored),
        "Layout 5 restaurado"
    );
}
