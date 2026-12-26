//! M9-8 slices c and d (`mychess-app`, spec
//! `docs/specs/m9-8-layouts-de-janelas.md`, sections 3, 4.2, 6 and 8): what a
//! rename, an emptying and a save with the maximized state do to the
//! `preferences.toml` text, and the pure rules of "move to a side".
//!
//! Only the public surface: `PrefChange::apply`, `render_preferences`,
//! `load_preferences` and `LayoutNode`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mychess_app::{
    AppState, DockSide, LayoutNode, MAX_SLOT_NAME_CHARS, Message, PaneKind, PrefChange,
    Preferences, PrefsMessage, SlotLabel, SlotWindow, load_preferences, render_preferences, update,
};

#[allow(clippy::field_reassign_with_default)] // `AppState` has private fields
/// Applies a change the way the application does: through `update`.
fn apply(prefs: &mut Preferences, change: PrefChange) {
    let mut state = AppState::default();
    state.prefs = prefs.clone();
    let _effects = update(&mut state, Message::Prefs(PrefsMessage::Set(change)));
    *prefs = state.prefs;
}

fn study() -> LayoutNode {
    LayoutNode::default_layout().open(PaneKind::Tree)
}

fn save(prefs: &mut Preferences, slot: u8, maximized: bool) {
    apply(
        prefs,
        PrefChange::SaveLayoutSlot {
            slot,
            panes: study(),
            window: Some(SlotWindow {
                width: 1100,
                height: 720,
                maximized,
            }),
        },
    );
}

fn rename(prefs: &mut Preferences, slot: u8, name: &str) {
    apply(
        prefs,
        PrefChange::RenameLayoutSlot {
            slot,
            name: name.to_owned(),
        },
    );
}

fn file_value(prefs: &Preferences) -> toml::Table {
    render_preferences(prefs).parse().expect("valid toml")
}

#[test]
fn a_saved_slot_writes_only_width_height_and_maximized_never_a_position() {
    let mut prefs = Preferences::default();
    save(&mut prefs, 4, true);
    // Even if the general window preferences hold a position, the slot has none.
    prefs.window.x = Some(300);
    prefs.window.y = Some(200);
    let root = file_value(&prefs);
    let slot = root["layouts"]["slots"]["4"].as_table().expect("slot 4");
    let window = slot["window"].as_table().expect("window table");
    let mut keys: Vec<&str> = window.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["height", "maximized", "width"]);
    assert_eq!(window["maximized"].as_bool(), Some(true));
    assert_eq!(window["width"].as_integer(), Some(1100));
    for (n, other) in root["layouts"]["slots"].as_table().expect("slots") {
        let w = other.get("window").and_then(toml::Value::as_table);
        assert!(
            w.is_none_or(|w| !w.contains_key("x") && !w.contains_key("y")),
            "slot {n} has a position"
        );
    }
}

#[test]
fn maximized_true_and_false_both_survive_a_round_trip() {
    for maximized in [true, false] {
        let mut prefs = Preferences::default();
        save(&mut prefs, 5, maximized);
        let loaded = load_preferences(&render_preferences(&prefs));
        assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
        assert_eq!(
            loaded
                .prefs
                .layouts
                .slot(5)
                .and_then(|s| s.window)
                .map(|w| w.maximized),
            Some(maximized)
        );
    }
}

#[test]
fn a_name_is_cut_by_characters_when_applied_and_again_when_read() {
    let typed = format!("{}{}", "é".repeat(30), "🎹".repeat(30));
    let mut prefs = Preferences::default();
    rename(&mut prefs, 1, &typed);
    let name = prefs.layouts.slot(1).expect("slot").name.clone();
    assert_eq!(
        name,
        typed.chars().take(MAX_SLOT_NAME_CHARS).collect::<String>()
    );

    // A hand-edited file with a longer name is cut on reading, not rejected.
    let mut text = render_preferences(&prefs);
    text = text.replace(&name, &typed);
    let loaded = load_preferences(&text);
    assert_eq!(
        loaded.prefs.layouts.slot(1).map(|s| s.name.chars().count()),
        Some(MAX_SLOT_NAME_CHARS),
        "{text}"
    );
}

#[test]
fn a_blank_name_returns_the_slot_to_its_default_label_and_leaves_no_name_key() {
    let mut prefs = Preferences::default();
    rename(&mut prefs, 2, "Custom");
    assert!(render_preferences(&prefs).contains("Custom"));
    rename(&mut prefs, 2, "  \t ");
    let slot = prefs.layouts.slot(2).expect("slot");
    assert_eq!(slot.label(2), SlotLabel::Factory("layout-slot-analysis"));
    let root = file_value(&prefs);
    // The factory arrangement is the default, so nothing is written at all.
    assert!(root.get("layouts").is_none(), "{root:?}");
}

#[test]
fn clearing_a_slot_removes_its_table_and_a_second_clear_changes_nothing() {
    let mut prefs = Preferences::default();
    save(&mut prefs, 4, false);
    apply(&mut prefs, PrefChange::ClearLayoutSlot(4));
    let once = prefs.clone();
    apply(&mut prefs, PrefChange::ClearLayoutSlot(4));
    assert_eq!(prefs, once);
    let root = file_value(&prefs);
    let slots = root.get("layouts").and_then(|l| l.get("slots"));
    assert!(slots.and_then(|s| s.get("4")).is_none(), "{root:?}");
}

#[test]
fn clearing_every_slot_writes_a_file_that_loads_with_no_slots_and_no_issue() {
    let mut prefs = Preferences::default();
    for n in 1..=5 {
        apply(&mut prefs, PrefChange::ClearLayoutSlot(n));
    }
    let loaded = load_preferences(&render_preferences(&prefs));
    assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
    for n in 1..=5 {
        assert!(loaded.prefs.layouts.slot(n).is_none(), "slot {n}");
    }
}

#[test]
fn out_of_range_slots_are_ignored_by_every_slot_change() {
    for bad in [0_u8, 6, 200] {
        let mut prefs = Preferences::default();
        let before = prefs.clone();
        save(&mut prefs, bad, true);
        rename(&mut prefs, bad, "x");
        apply(&mut prefs, PrefChange::ClearLayoutSlot(bad));
        assert_eq!(prefs, before, "slot {bad}");
    }
}

#[test]
fn renaming_or_clearing_leaves_the_current_layout_key_alone() {
    let mut prefs = Preferences {
        layout: Some(study()),
        ..Preferences::default()
    };
    save(&mut prefs, 4, false);
    rename(&mut prefs, 4, "x");
    apply(&mut prefs, PrefChange::ClearLayoutSlot(4));
    assert_eq!(prefs.layout, Some(study()));
}

// --- Rule 16 and the shape of "move to" -----------------------------------

#[test]
fn moving_to_each_side_never_loses_or_duplicates_a_panel() {
    let base = LayoutNode::default_layout().open(PaneKind::Tree);
    let all = |n: &LayoutNode| -> Vec<PaneKind> {
        n.groups()
            .into_iter()
            .flat_map(|(t, _)| t.iter().copied())
            .collect()
    };
    let before = all(&base);
    for kind in [PaneKind::Notation, PaneKind::Info, PaneKind::Comment] {
        for side in DockSide::ALL {
            let moved = base.move_to(kind, side);
            assert!(moved.is_valid(), "{kind:?} {side:?}");
            let mut now = all(&moved);
            let mut was = before.clone();
            now.sort_by_key(|k| format!("{k:?}"));
            was.sort_by_key(|k| format!("{k:?}"));
            assert_eq!(now, was, "{kind:?} {side:?}");
        }
    }
}

#[test]
fn a_lone_panel_cannot_be_moved_to_any_side() {
    let base = LayoutNode::default_layout();
    for side in DockSide::ALL {
        assert_eq!(base.move_to(PaneKind::Board, side), base);
    }
    let moved = base.move_to(PaneKind::Info, DockSide::Left);
    for side in DockSide::ALL {
        assert!(!moved.can_move(PaneKind::Info));
        assert_eq!(moved.move_to(PaneKind::Info, side), moved);
    }
}

#[test]
fn moving_the_active_tab_makes_the_moved_panel_active_and_keeps_the_old_group_selected() {
    let base = LayoutNode::default_layout().select(PaneKind::Comment);
    let moved = base.move_to(PaneKind::Comment, DockSide::Bottom);
    let (tabs, active) = moved.group_of(PaneKind::Comment).expect("group");
    assert_eq!((tabs.to_vec(), active), (vec![PaneKind::Comment], 0));
    let (rest, active) = moved.group_of(PaneKind::Notation).expect("old group");
    assert_eq!(rest, [PaneKind::Notation, PaneKind::Info]);
    assert!(active < rest.len());
}

#[test]
fn a_moved_arrangement_survives_the_slot_round_trip_with_its_active_tabs() {
    let panes = LayoutNode::default_layout()
        .open(PaneKind::Tree)
        .move_to(PaneKind::Info, DockSide::Top)
        .select(PaneKind::Notation);
    let mut prefs = Preferences::default();
    apply(
        &mut prefs,
        PrefChange::SaveLayoutSlot {
            slot: 4,
            panes: panes.clone(),
            window: None,
        },
    );
    let loaded = load_preferences(&render_preferences(&prefs));
    assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
    assert_eq!(
        loaded.prefs.layouts.slot(4).map(|s| s.panes.clone()),
        Some(panes)
    );
}
