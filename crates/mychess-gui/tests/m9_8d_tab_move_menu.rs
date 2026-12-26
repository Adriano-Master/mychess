//! M9-8 slice d (GUI, spec `docs/specs/m9-8-layouts-de-janelas.md`, rules 14
//! and 16, section 5, section 8): the context menu of a tab offers "Detach to
//! a new panel" and the four directions of the Scid (top, bottom, left,
//! right), in that order, all disabled when the group holds one panel.
//!
//! Everything goes through the real window in the simulator: a right click on
//! the tab, a click on the text of the item, and the arrangement read back.
#![allow(
    unused_qualifications,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::float_cmp,
    clippy::large_stack_arrays
)]

mod m2_6_gui_common;

use iced::{Point, mouse};
use m2_6_gui_common::*;
use mychess_app::{DockSide, NamedKey};
use mychess_gui::i18n::{I18n, Language};
use pretty_assertions::assert_eq;

const FAMILY: [PaneKind; 3] = [PaneKind::Notation, PaneKind::Info, PaneKind::Comment];

/// The five items in the order of the spec (section 5 and the Scid).
const EN: [&str; 5] = [
    "Detach to a new panel",
    "Move to top",
    "Move to bottom",
    "Move to left",
    "Move to right",
];
const PT: [&str; 5] = [
    "Separar em um painel novo",
    "Mover para cima",
    "Mover para o final",
    "Mover para a esquerda",
    "Mover para a direita",
];

fn open_menu(rig: &mut Rig, kind: PaneKind) {
    let b = bounds(rig, tab_id(kind));
    let at = Point::new(b.x + 12.0, b.y + 10.0);
    let mut s = sim(rig);
    s.point_at(at);
    s.simulate([
        mouse_event(mouse::Event::CursorMoved { position: at }),
        mouse_event(mouse::Event::ButtonPressed(mouse::Button::Right)),
        mouse_event(mouse::Event::ButtonReleased(mouse::Button::Right)),
    ]);
    let messages: Vec<Message> = s.into_messages().collect();
    rig.feed(messages);
}

fn text_y(rig: &Rig, text: &str) -> f32 {
    sim(rig)
        .find(text)
        .unwrap_or_else(|e| panic!("{text}: {e:?}"))
        .bounds()
        .y
}

fn side_text(side: DockSide) -> &'static str {
    match side {
        DockSide::Top => EN[1],
        DockSide::Bottom => EN[2],
        DockSide::Left => EN[3],
        DockSide::Right => EN[4],
    }
}

/// The split of `layout` that has `kind` alone on one side and the rest of
/// its old group on the other: `(axis, moved_is_first, other_side)`.
fn parent_of_lone(node: &LayoutNode, kind: PaneKind) -> Option<(SplitAxis, bool, LayoutNode)> {
    let LayoutNode::Split { axis, a, b, .. } = node else {
        return None;
    };
    let lone = |n: &LayoutNode| matches!(n, LayoutNode::Group { tabs, .. } if tabs == &[kind]);
    if lone(a) {
        return Some((*axis, true, (**b).clone()));
    }
    if lone(b) {
        return Some((*axis, false, (**a).clone()));
    }
    parent_of_lone(a, kind).or_else(|| parent_of_lone(b, kind))
}

#[test]
fn the_tab_menu_lists_detach_and_the_four_directions_in_the_order_of_the_scid() {
    for (mut rig, labels) in [(rig(), EN), (rig_pt(), PT)] {
        open_menu(&mut rig, PaneKind::Info);
        let ys: Vec<f32> = labels.iter().map(|l| text_y(&rig, l)).collect();
        assert!(
            ys.windows(2).all(|w| w[0] < w[1]),
            "{labels:?} must be listed top to bottom in this order: {ys:?}"
        );
    }
}

#[test]
fn each_direction_gives_the_moved_panel_a_group_of_its_own_on_the_right_side() {
    for kind in FAMILY {
        for side in DockSide::ALL {
            let mut rig = rig();
            let before = layout(&rig);
            open_menu(&mut rig, kind);
            click_text(&mut rig, side_text(side));

            let after = layout(&rig);
            assert!(after.is_valid(), "{kind:?} {side:?}: layout stays valid");
            assert!(
                rig.shell.ui.tab_menu.is_none(),
                "{kind:?} {side:?}: menu closes"
            );
            // The moved panel is alone in its group, selected.
            assert_eq!(tabs(&rig, kind), [kind], "{kind:?} {side:?}");
            assert_eq!(group(&rig, kind).map(|(_, a)| a), Some(0));
            assert_eq!(shown_in(&rig, kind), Some(kind));
            // The old group lost the tab and kept the others.
            let rest: Vec<PaneKind> = FAMILY.into_iter().filter(|k| *k != kind).collect();
            let (old_tabs, old_active) = group(&rig, rest[0]).expect("old group");
            assert_eq!(
                old_tabs, rest,
                "{kind:?} {side:?}: order of the others kept"
            );
            assert!(
                old_active < old_tabs.len(),
                "{kind:?} {side:?}: active in range"
            );
            // The board still stands alone and every other panel is where it was.
            assert_eq!(tabs(&rig, PaneKind::Board), [PaneKind::Board]);
            assert_eq!(pane_count(&rig), 3);
            // Axis and order of the new split.
            let (axis, moved_first, other) =
                parent_of_lone(&after, kind).expect("the moved panel has a split");
            let (want_axis, want_first) = match side {
                DockSide::Top => (SplitAxis::Vertical, true),
                DockSide::Bottom => (SplitAxis::Vertical, false),
                DockSide::Left => (SplitAxis::Horizontal, true),
                DockSide::Right => (SplitAxis::Horizontal, false),
            };
            assert_eq!(axis, want_axis, "{kind:?} {side:?}");
            assert_eq!(moved_first, want_first, "{kind:?} {side:?}");
            assert_eq!(other.groups().len(), 1, "{kind:?} {side:?}");
            assert_ne!(after, before);
        }
    }
}

#[test]
fn each_direction_puts_the_moved_panel_on_that_side_of_the_old_group_on_screen() {
    for side in DockSide::ALL {
        let mut rig = rig();
        open_menu(&mut rig, PaneKind::Info);
        click_text(&mut rig, side_text(side));
        let me = bounds(&rig, close_id(PaneKind::Info));
        let them = bounds(&rig, tab_id(PaneKind::Notation));
        match side {
            DockSide::Top => assert!(me.y < them.y, "above: {me:?} vs {them:?}"),
            DockSide::Bottom => assert!(me.y > them.y, "below: {me:?} vs {them:?}"),
            DockSide::Left => assert!(me.x < them.x, "left: {me:?} vs {them:?}"),
            DockSide::Right => assert!(me.x > them.x, "right: {me:?} vs {them:?}"),
        }
    }
}

#[test]
fn moving_a_tab_is_remembered_in_the_preferences() {
    let mut rig = rig();
    open_menu(&mut rig, PaneKind::Comment);
    click_text(&mut rig, "Move to top");
    assert_eq!(rig.shell.app.prefs.layout, Some(layout(&rig)));
}

#[test]
fn the_labels_are_translated_in_both_languages_with_the_spec_texts() {
    let en = I18n::new(Language::EnUs);
    let pt = I18n::new(Language::PtBr);
    for (key, e, p) in [
        ("tab-move-top", "Move to top", "Mover para cima"),
        ("tab-move-bottom", "Move to bottom", "Mover para o final"),
        ("tab-move-left", "Move to left", "Mover para a esquerda"),
        ("tab-move-right", "Move to right", "Mover para a direita"),
    ] {
        assert_eq!(en.tr(key), e, "{key} en-US");
        assert_eq!(pt.tr(key), p, "{key} pt-BR");
    }
}

#[test]
fn every_item_is_disabled_when_the_group_holds_one_panel() {
    let mut rig = rig();
    toggle(&mut rig, PaneKind::GameList);
    ui(
        &mut rig,
        UiMessage::OpenTabMenu {
            kind: PaneKind::GameList,
            position: Point::new(400.0, 400.0),
        },
    );
    assert!(rig.shell.ui.tab_menu.is_some());
    for label in EN {
        assert!(has_text(&rig, label), "{label} is still listed");
    }
    let before = layout(&rig);
    for label in EN {
        let messages = {
            let mut s = sim(&rig);
            if s.click(label).is_ok() {
                s.into_messages().collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        };
        let bad = messages.iter().any(|m| {
            let d = dbg(m);
            d.contains("MoveTab") || d.contains("DetachTab")
        });
        assert!(!bad, "{label} must not act on a lone panel: {messages:?}");
        rig.feed(messages);
    }
    assert_eq!(layout(&rig), before, "the arrangement did not change");
}

#[test]
fn the_menu_of_the_board_group_changes_nothing() {
    let mut rig = rig();
    ui(
        &mut rig,
        UiMessage::OpenTabMenu {
            kind: PaneKind::Board,
            position: Point::new(300.0, 300.0),
        },
    );
    let before = layout(&rig);
    for label in EN {
        let messages = {
            let mut s = sim(&rig);
            if s.click(label).is_ok() {
                s.into_messages().collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        };
        rig.feed(messages);
    }
    assert_eq!(layout(&rig), before);
}

#[test]
fn a_move_message_for_a_lone_closed_or_board_panel_is_a_no_op() {
    for kind in [PaneKind::Board, PaneKind::Tournament, PaneKind::Epd] {
        for side in DockSide::ALL {
            let mut rig = rig();
            let before = layout(&rig);
            ui(&mut rig, UiMessage::MoveTab(kind, side));
            assert_eq!(layout(&rig), before, "{kind:?} {side:?}");
        }
    }
    // A lone panel (not the board) also stays put.
    let mut rig = rig();
    toggle(&mut rig, PaneKind::GameList);
    let before = layout(&rig);
    for side in DockSide::ALL {
        ui(&mut rig, UiMessage::MoveTab(PaneKind::GameList, side));
        assert_eq!(layout(&rig), before, "{side:?}");
    }
}

#[test]
fn escape_closes_the_menu_without_moving() {
    let mut rig = rig();
    let before = layout(&rig);
    open_menu(&mut rig, PaneKind::Info);
    rig.press(common::named(NamedKey::Escape));
    assert!(rig.shell.ui.tab_menu.is_none());
    assert_eq!(layout(&rig), before);
}

#[test]
fn moving_tabs_around_again_and_again_keeps_the_layout_valid_and_the_board_alone() {
    let mut rig = rig();
    toggle(&mut rig, PaneKind::Tree);
    toggle(&mut rig, PaneKind::Analysis);
    toggle(&mut rig, PaneKind::GameList);
    let kinds = [
        PaneKind::Notation,
        PaneKind::Info,
        PaneKind::Comment,
        PaneKind::Tree,
        PaneKind::Analysis,
        PaneKind::GameList,
    ];
    for step in 0..40_usize {
        let kind = kinds[step % kinds.len()];
        let side = DockSide::ALL[(step / 2) % 4];
        ui(&mut rig, UiMessage::MoveTab(kind, side));
        let now = layout(&rig);
        assert!(now.is_valid(), "step {step}: {kind:?} {side:?}");
        assert_eq!(tabs(&rig, PaneKind::Board), [PaneKind::Board]);
        for k in kinds {
            assert!(is_open(&rig, k), "step {step}: {k:?} was lost");
        }
    }
}
