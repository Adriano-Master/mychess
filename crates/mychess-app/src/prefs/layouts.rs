//! The five saved arrangements of the panels (spec M9-8, slice a; Scid:
//! `tcl/utils/win.tcl`, `::docking::layout_save` / `layout_restore`).
//!
//! The current arrangement lives in the `layout` key of the preferences and is
//! saved and restored by itself. This module holds the **named slots** the
//! user fills on purpose, in the `[layouts]` table:
//!
//! ```toml
//! [layouts]
//! auto_load = false
//!
//! [layouts.slots.1]
//! name = "Study"
//! window = { width = 1280, height = 800, maximized = false }
//! panes = { layout_version = 2, axis = "horizontal", ratio = 0.6, a = { pane = "board" }, b = { pane = "notation" } }
//! ```
//!
//! Everything here is pure data and pure functions; the front-end only
//! converts a [`LayoutNode`] to its pane grid.

use serde::{Serialize, Serializer};
use toml::{Table, Value};

use super::{
    LayoutNode, MAX_WINDOW_SIZE, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, PaneKind, SplitAxis,
};

/// How many slots there are, numbered `1..=5`.
pub const LAYOUT_SLOTS: usize = 5;
/// Longest slot name, in characters (longer names are cut when read).
pub const MAX_SLOT_NAME_CHARS: usize = 40;

/// Size of the window saved with a slot, in **logical** pixels. The position
/// is deliberately not saved: the window manager decides it, and a slot saved
/// on one monitor must not push the window off another.
///
/// The front-end may ignore it (spec M9-8 Q6, provisional): the arrangement of
/// the panels does not depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotWindow {
    /// Width, limited to `MIN_WINDOW_WIDTH..=MAX_WINDOW_SIZE`.
    pub width: u32,
    /// Height, limited to `MIN_WINDOW_HEIGHT..=MAX_WINDOW_SIZE`.
    pub height: u32,
    /// Whether the window was maximised.
    pub maximized: bool,
}

impl SlotWindow {
    /// The same size moved into the accepted limits.
    #[must_use]
    pub fn sanitized(self) -> SlotWindow {
        SlotWindow {
            width: self.width.clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_SIZE),
            height: self.height.clamp(MIN_WINDOW_HEIGHT, MAX_WINDOW_SIZE),
            maximized: self.maximized,
        }
    }
}

/// A saved arrangement.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutSlot {
    /// The name given by the user; empty means "the default label of the
    /// slot". At most [`MAX_SLOT_NAME_CHARS`] characters, no control
    /// characters, trimmed.
    pub name: String,
    /// The window size at the time of saving, if it is to be restored.
    pub window: Option<SlotWindow>,
    /// The panels, with the active tab of each group. Always valid
    /// ([`LayoutNode::is_valid`]).
    pub panes: LayoutNode,
}

/// What to call a slot in the menus, as data: the front-end translates it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotLabel<'a> {
    /// The user's own name.
    Named(&'a str),
    /// The slot still holds its factory arrangement: the Fluent key of its
    /// name.
    Factory(&'static str),
    /// No name: "Layout N".
    Numbered,
}

impl LayoutSlot {
    /// How the slot `number` (`1..=5`) is called.
    pub fn label(&self, number: u8) -> SlotLabel<'_> {
        if !self.name.is_empty() {
            return SlotLabel::Named(&self.name);
        }
        match factory_panes(usize::from(number)) {
            Some((key, panes)) if panes == self.panes => SlotLabel::Factory(key),
            _ => SlotLabel::Numbered,
        }
    }
}

/// A slot asked to be put on the screen.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutRestore {
    /// The slot number, `1..=5`.
    pub slot: u8,
    /// The arrangement to show.
    pub panes: LayoutNode,
    /// The window size the slot asks for; the front-end may ignore it.
    pub window: Option<SlotWindow>,
}

/// A remark about the layout slots, shown in the status bar (spec M9-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutNotice {
    /// The arrangement was saved into the slot.
    Saved {
        /// The slot, `1..=5`.
        slot: u8,
    },
    /// The slot was put on the screen.
    Restored {
        /// The slot, `1..=5`.
        slot: u8,
    },
    /// The slot was emptied.
    Cleared {
        /// The slot, `1..=5`.
        slot: u8,
    },
}

impl LayoutNotice {
    /// The Fluent key of the message (the front-end sets the `slot`
    /// argument).
    pub fn message_key(self) -> &'static str {
        match self {
            LayoutNotice::Saved { .. } => "layout-notice-saved",
            LayoutNotice::Restored { .. } => "layout-notice-restored",
            LayoutNotice::Cleared { .. } => "layout-notice-cleared",
        }
    }

    /// The slot the remark is about.
    pub fn slot(self) -> u8 {
        match self {
            LayoutNotice::Saved { slot }
            | LayoutNotice::Restored { slot }
            | LayoutNotice::Cleared { slot } => slot,
        }
    }
}

/// The `[layouts]` preferences: the five slots and the start-up option.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPrefs {
    /// Restore slot 1 when the program starts. Off by default (spec M9-8 Q1,
    /// provisional: the current arrangement is already saved and restored by
    /// itself, so turning this on would override the one the user closed
    /// with).
    pub auto_load: bool,
    /// The slots; index 0 is slot 1. `None` is an empty slot.
    pub slots: [Option<LayoutSlot>; LAYOUT_SLOTS],
}

impl Default for LayoutPrefs {
    /// Slots 1 to 3 hold the factory arrangements, 4 and 5 are empty.
    fn default() -> LayoutPrefs {
        LayoutPrefs {
            auto_load: false,
            slots: std::array::from_fn(|i| {
                factory_panes(i + 1).map(|(_, panes)| LayoutSlot {
                    name: String::new(),
                    window: None,
                    panes,
                })
            }),
        }
    }
}

/// Index in `slots` of the slot `number`, or `None` outside `1..=5`.
fn index(number: u8) -> Option<usize> {
    let i = usize::from(number).checked_sub(1)?;
    (i < LAYOUT_SLOTS).then_some(i)
}

impl LayoutPrefs {
    /// The slot `number` (`1..=5`); `None` when empty or out of range.
    pub fn slot(&self, number: u8) -> Option<&LayoutSlot> {
        self.slots.get(index(number)?)?.as_ref()
    }

    /// Whether saving into the slot would replace an arrangement: the
    /// front-end asks before doing it (spec M9-8 Q5, provisional).
    pub fn needs_confirmation(&self, number: u8) -> bool {
        self.slot(number).is_some()
    }

    /// What restoring the slot shows; `None` when it is empty or out of range
    /// (the Scid does nothing in that case, `win.tcl:867`).
    pub fn restore(&self, number: u8) -> Option<LayoutRestore> {
        let slot = self.slot(number)?;
        Some(LayoutRestore {
            slot: number,
            panes: slot.panes.clone(),
            window: slot.window,
        })
    }

    /// What to show at start-up: slot 1 when `auto_load` is on and the slot is
    /// filled.
    pub fn auto_load_restore(&self) -> Option<LayoutRestore> {
        if self.auto_load {
            self.restore(1)
        } else {
            None
        }
    }

    /// Fills the slot, replacing its content but keeping its name. An invalid
    /// arrangement or a number outside `1..=5` changes nothing.
    pub(super) fn save(&mut self, number: u8, panes: LayoutNode, window: Option<SlotWindow>) {
        let Some(i) = index(number) else { return };
        if !panes.is_valid() {
            return;
        }
        let name = self.slots[i]
            .as_ref()
            .map(|s| s.name.clone())
            .unwrap_or_default();
        self.slots[i] = Some(LayoutSlot {
            name,
            window: window.map(SlotWindow::sanitized),
            panes,
        });
    }

    /// Empties the slot.
    pub(super) fn clear(&mut self, number: u8) {
        if let Some(i) = index(number) {
            self.slots[i] = None;
        }
    }

    /// Renames a filled slot; an empty name goes back to the default label.
    pub(super) fn rename(&mut self, number: u8, name: &str) {
        if let Some(slot) = index(number).and_then(|i| self.slots[i].as_mut()) {
            slot.name = sanitize_name(name);
        }
    }

    /// The saved form: only the filled slots are written.
    fn to_value(&self) -> Value {
        let mut slots = Table::new();
        for (i, slot) in self.slots.iter().enumerate() {
            let Some(slot) = slot else { continue };
            let mut table = Table::new();
            if !slot.name.is_empty() {
                table.insert("name".to_owned(), Value::String(slot.name.clone()));
            }
            if let Some(window) = slot.window {
                let mut w = Table::new();
                w.insert("width".to_owned(), Value::Integer(i64::from(window.width)));
                w.insert(
                    "height".to_owned(),
                    Value::Integer(i64::from(window.height)),
                );
                w.insert("maximized".to_owned(), Value::Boolean(window.maximized));
                table.insert("window".to_owned(), Value::Table(w));
            }
            table.insert("panes".to_owned(), slot.panes.to_value());
            slots.insert((i + 1).to_string(), Value::Table(table));
        }
        let mut root = Table::new();
        root.insert("auto_load".to_owned(), Value::Boolean(self.auto_load));
        root.insert("slots".to_owned(), Value::Table(slots));
        Value::Table(root)
    }

    /// Whether these are the factory preferences (nothing to write).
    pub(super) fn is_default(&self) -> bool {
        *self == LayoutPrefs::default()
    }
}

impl Serialize for LayoutPrefs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

/// A slot name as it is kept: control characters removed, trimmed, cut to
/// [`MAX_SLOT_NAME_CHARS`] characters.
pub(super) fn sanitize_name(name: &str) -> String {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    let cut: String = clean.trim().chars().take(MAX_SLOT_NAME_CHARS).collect();
    cut.trim().to_owned()
}

// ---------------------------------------------------------------------------
// Factory arrangements (spec M9-8 Q2, **open question to the owner**: the
// names and the panels below are the implementer's proposal). Changing what a
// slot comes with means changing this table only.
// ---------------------------------------------------------------------------

/// How many slots come filled from the factory (slots `1..=FACTORY_SLOTS`).
const FACTORY_SLOTS: usize = 3;

/// A split with the usual 0.5 handling of `a` and `b`.
fn split(axis: SplitAxis, ratio: f32, a: LayoutNode, b: LayoutNode) -> LayoutNode {
    LayoutNode::Split {
        axis,
        ratio,
        a: Box::new(a),
        b: Box::new(b),
    }
}

/// The Fluent key of the name and the arrangement of the factory slot
/// `number`, if it has one.
fn factory_panes(number: usize) -> Option<(&'static str, LayoutNode)> {
    use PaneKind::{
        Analysis, Board, Comment, Crosstable, FilterStats, GameList, Graph, Info, Notation, Tree,
    };
    use SplitAxis::{Horizontal, Vertical};
    let group = |tabs: Vec<PaneKind>| LayoutNode::group(tabs, 0);
    match number {
        // Board and notation: the default arrangement.
        1 => Some(("layout-slot-default", LayoutNode::default_layout())),
        // Analysis: the engine and the tree above, the notation below.
        2 => Some((
            "layout-slot-analysis",
            split(
                Horizontal,
                0.55,
                LayoutNode::pane(Board),
                split(
                    Vertical,
                    0.5,
                    group(vec![Analysis, Tree, Graph]),
                    group(vec![Notation, Info, Comment]),
                ),
            ),
        )),
        // Database: the notation above, the game list and its tools below.
        3 => Some((
            "layout-slot-database",
            split(
                Horizontal,
                0.45,
                LayoutNode::pane(Board),
                split(
                    Vertical,
                    0.45,
                    group(vec![Notation, Info, Comment]),
                    group(vec![GameList, Crosstable, FilterStats]),
                ),
            ),
        )),
        _ => None,
    }
}

const _: () = assert!(FACTORY_SLOTS <= LAYOUT_SLOTS);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::{PrefChange, Preferences, PrefsIssue, load_preferences, render_preferences};

    fn study() -> LayoutNode {
        LayoutNode::default_layout().open(PaneKind::Tree)
    }

    fn save(slot: u8) -> PrefChange {
        PrefChange::SaveLayoutSlot {
            slot,
            panes: study(),
            window: Some(SlotWindow {
                width: 1000,
                height: 700,
                maximized: false,
            }),
        }
    }

    fn apply(prefs: &mut Preferences, change: PrefChange) {
        change.apply(prefs);
    }

    #[test]
    fn there_are_five_slots_and_the_first_three_come_from_the_factory() {
        let layouts = LayoutPrefs::default();
        assert_eq!(layouts.slots.len(), 5);
        assert!(!layouts.auto_load, "Q1 (provisional): off by default");
        for n in 1..=3 {
            assert!(layouts.slot(n).is_some(), "slot {n}");
        }
        assert!(layouts.slot(4).is_none() && layouts.slot(5).is_none());
        assert_eq!(
            layouts.slot(1).map(|s| &s.panes),
            Some(&LayoutNode::default_layout())
        );
    }

    #[test]
    fn every_factory_arrangement_is_valid_and_keeps_the_board_alone() {
        for n in 1..=3u8 {
            let slot = LayoutPrefs::default().slot(n).cloned().expect("filled");
            assert!(slot.panes.is_valid(), "slot {n}");
            assert!(slot.window.is_none(), "factory slots do not resize");
            assert!(matches!(slot.label(n), SlotLabel::Factory(_)), "slot {n}");
        }
    }

    #[test]
    fn labels_are_named_factory_or_numbered() {
        let mut layouts = LayoutPrefs::default();
        assert_eq!(
            layouts.slot(2).map(|s| s.label(2)),
            Some(SlotLabel::Factory("layout-slot-analysis"))
        );
        layouts.rename(2, "  Study ");
        assert_eq!(
            layouts.slot(2).map(|s| s.label(2)),
            Some(SlotLabel::Named("Study"))
        );
        layouts.rename(2, "   ");
        assert_eq!(
            layouts.slot(2).map(|s| s.label(2)),
            Some(SlotLabel::Factory("layout-slot-analysis"))
        );
        layouts.save(2, study(), None);
        assert_eq!(
            layouts.slot(2).map(|s| s.label(2)),
            Some(SlotLabel::Numbered)
        );
    }

    #[test]
    fn saving_fills_the_slot_and_keeps_the_name() {
        let mut prefs = Preferences::default();
        apply(&mut prefs, save(5));
        assert_eq!(prefs.layouts.slot(5).map(|s| &s.panes), Some(&study()));
        apply(
            &mut prefs,
            PrefChange::RenameLayoutSlot {
                slot: 5,
                name: "Mine".to_owned(),
            },
        );
        apply(&mut prefs, save(5));
        assert_eq!(prefs.layouts.slot(5).map(|s| s.name.as_str()), Some("Mine"));
    }

    #[test]
    fn saving_asks_for_confirmation_only_over_a_filled_slot() {
        let layouts = LayoutPrefs::default();
        assert!(layouts.needs_confirmation(1));
        assert!(!layouts.needs_confirmation(4));
        assert!(!layouts.needs_confirmation(0));
        assert!(!layouts.needs_confirmation(6));
    }

    #[test]
    fn bad_saves_change_nothing() {
        let mut prefs = Preferences::default();
        let before = prefs.layouts.clone();
        for slot in [0, 6, 255] {
            apply(&mut prefs, save(slot));
        }
        // No board: not a valid arrangement.
        apply(
            &mut prefs,
            PrefChange::SaveLayoutSlot {
                slot: 4,
                panes: LayoutNode::pane(PaneKind::Info),
                window: None,
            },
        );
        assert_eq!(prefs.layouts, before);
    }

    #[test]
    fn the_saved_window_is_limited() {
        let mut prefs = Preferences::default();
        apply(
            &mut prefs,
            PrefChange::SaveLayoutSlot {
                slot: 4,
                panes: study(),
                window: Some(SlotWindow {
                    width: 1,
                    height: u32::MAX,
                    maximized: true,
                }),
            },
        );
        assert_eq!(
            prefs.layouts.slot(4).and_then(|s| s.window),
            Some(SlotWindow {
                width: MIN_WINDOW_WIDTH,
                height: MAX_WINDOW_SIZE,
                maximized: true
            })
        );
    }

    #[test]
    fn clearing_empties_the_slot_and_drops_it_from_the_file() {
        let mut prefs = Preferences::default();
        apply(&mut prefs, PrefChange::ClearLayoutSlot(2));
        assert!(prefs.layouts.slot(2).is_none());
        apply(&mut prefs, PrefChange::ClearLayoutSlot(9));
        let text = render_preferences(&prefs);
        assert!(!text.contains("[layouts.slots.2]"), "{text}");
        let loaded = load_preferences(&text);
        assert!(loaded.prefs.layouts.slot(2).is_none());
        assert!(loaded.prefs.layouts.slot(1).is_some());
        assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
    }

    #[test]
    fn renaming_cuts_trims_and_ignores_empty_slots() {
        let mut prefs = Preferences::default();
        let long = "x".repeat(100);
        apply(
            &mut prefs,
            PrefChange::RenameLayoutSlot {
                slot: 1,
                name: format!("a\nb{long}"),
            },
        );
        let name = &prefs
            .layouts
            .slot(1)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        assert_eq!(name.chars().count(), MAX_SLOT_NAME_CHARS);
        assert!(name.starts_with("ab"));
        apply(
            &mut prefs,
            PrefChange::RenameLayoutSlot {
                slot: 5,
                name: "Nothing".to_owned(),
            },
        );
        assert!(prefs.layouts.slot(5).is_none());
    }

    #[test]
    fn restoring_returns_the_arrangement_and_the_size_or_nothing() {
        let mut prefs = Preferences::default();
        apply(&mut prefs, save(4));
        let restore = prefs.layouts.restore(4).expect("filled");
        assert_eq!(restore.slot, 4);
        assert_eq!(restore.panes, study());
        assert_eq!(
            restore.window.map(|w| (w.width, w.height)),
            Some((1000, 700))
        );
        assert_eq!(prefs.layouts.restore(5), None);
        assert_eq!(prefs.layouts.restore(0), None);
        assert_eq!(prefs.layouts.restore(6), None);
    }

    #[test]
    fn auto_load_restores_slot_one_only_when_on_and_filled() {
        let mut prefs = Preferences::default();
        assert_eq!(prefs.layouts.auto_load_restore(), None);
        apply(&mut prefs, PrefChange::LayoutAutoLoad(true));
        assert_eq!(prefs.layouts.auto_load_restore().map(|r| r.slot), Some(1));
        apply(&mut prefs, PrefChange::ClearLayoutSlot(1));
        assert_eq!(prefs.layouts.auto_load_restore(), None);
    }

    #[test]
    fn the_slots_survive_a_round_trip_with_the_active_tab() {
        let mut prefs = Preferences::default();
        let active = LayoutNode::default_layout().select(PaneKind::Comment);
        apply(
            &mut prefs,
            PrefChange::SaveLayoutSlot {
                slot: 4,
                panes: active.clone(),
                window: Some(SlotWindow {
                    width: 900,
                    height: 600,
                    maximized: true,
                }),
            },
        );
        apply(
            &mut prefs,
            PrefChange::RenameLayoutSlot {
                slot: 4,
                name: "Mine".to_owned(),
            },
        );
        apply(&mut prefs, PrefChange::LayoutAutoLoad(true));
        let text = render_preferences(&prefs);
        assert!(text.contains("layout_version = 2"), "{text}");
        assert!(
            !text
                .lines()
                .any(|line| line.starts_with("x = ") || line.starts_with("y = ")),
            "no window position: {text}"
        );
        let loaded = load_preferences(&text);
        assert!(loaded.issues.is_empty(), "{:?}", loaded.issues);
        assert_eq!(loaded.prefs.layouts, prefs.layouts);
        assert_eq!(
            loaded.prefs.layouts.slot(4).map(|s| &s.panes),
            Some(&active)
        );
    }

    #[test]
    fn factory_preferences_write_nothing_and_old_files_load() {
        let text = render_preferences(&Preferences::default());
        assert!(!text.contains("layouts"), "{text}");
        let loaded = load_preferences("[board]\nanimation_ms = 100\n");
        assert_eq!(*loaded.prefs.layouts, LayoutPrefs::default());
        assert!(loaded.issues.is_empty());
    }

    #[test]
    fn the_current_layout_is_not_touched_by_the_slots() {
        let mut prefs = Preferences {
            layout: Some(LayoutNode::default_layout()),
            ..Preferences::default()
        };
        apply(&mut prefs, save(4));
        assert_eq!(prefs.layout, Some(LayoutNode::default_layout()));
    }

    #[test]
    fn a_corrupt_panes_value_makes_the_slot_empty_and_reports_it() {
        let loaded = load_preferences(
            "[layouts.slots.1]\npanes = \"x\"\n\
             [layouts.slots.2]\npanes = { pane = \"info\" }\n\
             [layouts.slots.3]\nname = \"ok\"\n\
             [layouts.slots.4]\npanes = { axis = \"horizontal\", ratio = 0.5, a = { pane = \"board\" }, b = { pane = \"board\" } }\n",
        );
        let layouts = &loaded.prefs.layouts;
        assert!(layouts.slots.iter().all(Option::is_none));
        for n in 1..=4 {
            assert!(
                loaded.issues.contains(&PrefsIssue::InvalidValue {
                    key: format!("layouts.slots.{n}.panes")
                }),
                "slot {n}: {:?}",
                loaded.issues
            );
        }
    }

    #[test]
    fn an_unknown_pane_is_dropped_and_the_rest_is_kept() {
        let loaded = load_preferences(
            "[layouts.slots.1]\npanes = { layout_version = 2, axis = \"horizontal\", ratio = 0.6, \
             a = { pane = \"board\" }, b = { tabs = [\"notation\", \"hologram\", \"info\"], active = 2 } }\n",
        );
        let panes = loaded.prefs.layouts.slot(1).map(|s| s.panes.clone());
        let panes = panes.expect("kept");
        assert_eq!(
            panes.group_of(PaneKind::Info),
            Some((&[PaneKind::Notation, PaneKind::Info][..], 1))
        );
    }

    #[test]
    fn keys_outside_one_to_five_are_ignored_with_an_issue() {
        for key in ["0", "6", "-1", "01", "x", "1.5"] {
            let text = format!("[layouts.slots.\"{key}\"]\npanes = {{ pane = \"board\" }}\n");
            let loaded = load_preferences(&text);
            assert!(
                loaded.prefs.layouts.slots.iter().all(Option::is_none),
                "{key}"
            );
            assert!(
                loaded.issues.contains(&PrefsIssue::InvalidValue {
                    key: format!("layouts.slots.{key}")
                }),
                "{key}: {:?}",
                loaded.issues
            );
        }
    }

    #[test]
    fn wrong_types_never_panic_and_give_the_defaults() {
        for text in [
            "layouts = 3\n",
            "[layouts]\nslots = 3\n",
            "[layouts]\nauto_load = \"yes\"\n",
            "[layouts.slots]\n1 = 4\n",
            "[layouts.slots.1]\nname = 4\nwindow = 3\npanes = { pane = \"board\" }\n",
            "[layouts.slots.1]\nwindow = { width = \"a\", height = 5 }\npanes = { pane = \"board\" }\n",
        ] {
            let loaded = load_preferences(text);
            assert!(!loaded.issues.is_empty(), "{text}");
            assert!(!loaded.prefs.layouts.auto_load, "{text}");
        }
    }

    #[test]
    fn a_huge_name_and_a_wild_window_are_limited_when_read() {
        let long = "y".repeat(5000);
        let loaded = load_preferences(&format!(
            "[layouts.slots.4]\nname = \"{long}\"\nwindow = {{ width = 99999999, height = 1 }}\n\
             panes = {{ pane = \"board\" }}\n"
        ));
        let slot = loaded.prefs.layouts.slot(4).expect("kept");
        assert_eq!(slot.name.chars().count(), MAX_SLOT_NAME_CHARS);
        assert_eq!(
            slot.window,
            Some(SlotWindow {
                width: MAX_WINDOW_SIZE,
                height: MIN_WINDOW_HEIGHT,
                maximized: false
            })
        );
        assert!(
            loaded
                .issues
                .iter()
                .any(|i| matches!(i, PrefsIssue::Clamped { .. })),
            "{:?}",
            loaded.issues
        );
    }

    #[test]
    fn a_window_without_both_sizes_is_not_restored() {
        let loaded = load_preferences(
            "[layouts.slots.4]\nwindow = { width = 900 }\npanes = { pane = \"board\" }\n",
        );
        let slot = loaded.prefs.layouts.slot(4).expect("kept");
        assert_eq!(slot.window, None);
    }

    #[test]
    fn a_file_with_only_auto_load_keeps_the_factory_slots() {
        let loaded = load_preferences("[layouts]\nauto_load = true\n");
        assert!(loaded.prefs.layouts.auto_load);
        assert!(loaded.prefs.layouts.slot(1).is_some());
        assert!(loaded.issues.is_empty());
    }
}
