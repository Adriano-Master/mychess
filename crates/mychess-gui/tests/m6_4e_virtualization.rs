//! M6-4e (GUI): the grid builds only the columns near the viewport, the
//! knockout is windowed like the rows, and a new table takes the scroll and
//! the selected game back to their initial values (D4830 to D4835).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::format_push_string
)]

mod m6_4d_common;

use m6_4d_common::*;
use mychess_app::crosstable::{CrossFlag, CrossFormat, CrossSort};
use mychess_gui::windows::crosstable_panel::col_window;

/// Width of the cells and of the gap between two of them, as the panel has.
const WIDTH: f32 = 22.0;
const LEAD: f32 = 400.0;

fn round_robin(players: usize) -> String {
    let names: Vec<String> = (0..players).map(|i| format!("P{i:02}")).collect();
    let mut text = String::new();
    for (i, white) in names.iter().enumerate() {
        for black in names.iter().skip(i + 1) {
            text.push_str(&format!(
                "[Event \"Big\"]\n[Site \"S\"]\n[Date \"2020.01.01\"]\n[Round \"1\"]\n[White \"{white}\"]\n[Black \"{black}\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n\n"
            ));
        }
    }
    text
}

/// Every text the window draws, in tree order.
fn texts(sim: &mut Simulator<'_, Message>) -> Vec<String> {
    use iced_test::selector::Candidate;
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = std::sync::Arc::clone(&seen);
    drop(sim.find(move |candidate: Candidate<'_>| -> Option<()> {
        if let Candidate::Text { content, .. } = candidate {
            sink.lock().unwrap().push(content.to_owned());
        }
        None
    }));
    seen.lock().unwrap().clone()
}

fn big_rig(players: usize) -> Rig {
    let mut rig = Rig::new();
    let path = rig.dir.path().join("big.pgn");
    std::fs::write(&path, round_robin(players)).unwrap();
    rig.app(BasesMessage::Open(path));
    let slot = rig.shell.app.bases.current();
    rig.load(slot, 1);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::SetFormat(CrossFormat::AllPlayAll));
    rig.app(CrosstableMessage::Refresh);
    rig
}

#[test]
fn col_window_spaces_stand_for_exactly_the_cells_left_out() {
    for scroll in [0.0, 1.0, 137.0, 900.0, 5000.0, 1.0e9] {
        for count in [1, 2, 7, 60, 300] {
            let (first, n, before, after) = col_window(count, WIDTH, scroll, 800.0, LEAD);
            assert!(n >= 1 && first + n <= count, "{scroll} {count}");
            let step = WIDTH + 6.0;
            // Each space plus its own gap takes as much as the cells it
            // replaces, so the cells that are built keep their x.
            let expect = |cells: usize| {
                if cells == 0 {
                    0.0
                } else {
                    cells as f32 * step - 6.0
                }
            };
            assert!((before - expect(first)).abs() < 0.01);
            assert!((after - expect(count - first - n)).abs() < 0.01);
        }
    }
}

#[test]
fn col_window_is_bounded_by_the_viewport_not_by_the_count() {
    let small = col_window(60, WIDTH, 1000.0, 800.0, LEAD);
    let big = col_window(300, WIDTH, 1000.0, 800.0, LEAD);
    assert_eq!(small.1, big.1);
    assert!(big.1 < 80);
    // Scrolled to the start, the first cell is built; far to the right the
    // last one is.
    assert_eq!(col_window(300, WIDTH, 0.0, 800.0, LEAD).0, 0);
    let (first, n, _, after) = col_window(300, WIDTH, 1.0e9, 800.0, LEAD);
    assert_eq!(first + n, 300);
    assert!(after.abs() < 0.01);
}

#[test]
fn col_window_is_safe_with_odd_input() {
    assert_eq!(col_window(0, WIDTH, 0.0, 800.0, LEAD), (0, 0, 0.0, 0.0));
    assert_eq!(col_window(5, 0.0, 0.0, 800.0, LEAD), (0, 0, 0.0, 0.0));
    let (first, n, _, _) = col_window(5, WIDTH, f32::NAN, f32::NAN, f32::INFINITY);
    assert!(n >= 1 && first + n <= 5);
    // The viewport width is unknown at first: a default is assumed.
    assert!(col_window(300, WIDTH, 0.0, 0.0, LEAD).1 > 5);
}

#[test]
fn the_columns_follow_the_horizontal_scroll() {
    let mut rig = big_rig(60);
    rig.app(CrosstableMessage::SetFlag(CrossFlag::NumberedColumns, true));
    let mut sim = rig.sim(1400.0, 900.0);
    // The columns are numbered: the header of the last one says "60", and
    // neither it nor the row of that player is built yet.
    assert!(sim.find("60").is_err());
    drop(sim);
    rig.settle();
    rig.ui(Message::Panels(DataPanelsMessage::CrossScrolled {
        offset: 0.0,
        height: 600.0,
        offset_x: 1.0e9,
        width: 800.0,
    }));
    let mut sim = rig.sim(1400.0, 900.0);
    assert!(sim.find("60").is_ok(), "the header of the far column");
}

fn small_rig() -> (Rig, SlotId) {
    let mut rig = Rig::new();
    let slot = rig.open_games(&GAMES);
    rig.load(slot, 1);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    rig.ui(Message::Panels(DataPanelsMessage::CrossScrolled {
        offset: 300.0,
        height: 600.0,
        offset_x: 200.0,
        width: 800.0,
    }));
    rig.ui(Message::Panels(DataPanelsMessage::SelectGame(Some(3))));
    (rig, slot)
}

#[test]
fn a_recomputation_of_the_same_tournament_keeps_the_scroll_and_the_selection() {
    let (mut rig, _) = small_rig();
    // A new sort and a new column recompute the table (a new `Arc`) but it
    // is the same tournament (D4836).
    rig.app(CrosstableMessage::SetSort(CrossSort::Name));
    rig.app(CrosstableMessage::SetFlag(CrossFlag::Titles, true));
    rig.settle();
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, Some(3));
    assert!(ui.cross_scroll > 0.0 && ui.cross_scroll_x > 0.0);
}

#[test]
fn another_tournament_takes_the_scroll_and_the_selection_back() {
    let (mut rig, slot) = small_rig();
    // Game 4 is of the "Open" tournament.
    rig.app(CrosstableMessage::OpenGame { slot, game: 4 });
    rig.settle();
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, None);
    assert_eq!(
        (
            ui.cross_scroll,
            ui.cross_view_h,
            ui.cross_scroll_x,
            ui.cross_view_w
        ),
        (0.0, 0.0, 0.0, 0.0)
    );
}

#[test]
fn closing_the_panel_forgets_the_scroll_too() {
    let mut rig = big_rig(12);
    rig.settle();
    rig.ui(Message::Panels(DataPanelsMessage::CrossScrolled {
        offset: 300.0,
        height: 600.0,
        offset_x: 0.0,
        width: 800.0,
    }));
    assert!(rig.shell.ui.dialogs.panels.cross_scroll > 0.0);
    rig.toggle(PaneKind::Crosstable);
    assert_eq!(rig.shell.ui.dialogs.panels.cross_scroll, 0.0);
}

#[test]
fn the_widgets_built_do_not_grow_with_the_number_of_players() {
    let count = |players| {
        let mut rig = big_rig(players);
        rig.app(CrosstableMessage::SetFlag(CrossFlag::NumberedColumns, true));
        rig.settle();
        let mut sim = rig.sim(1400.0, 900.0);
        texts(&mut sim).len()
    };
    let (small, big) = (count(60), count(100));
    assert_eq!(small, big, "the same rows and columns around the viewport");
}

/// `(text, left edge)` of every text the window draws.
fn placed(sim: &mut Simulator<'_, Message>) -> Vec<(String, f32)> {
    use iced_test::selector::Candidate;
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = std::sync::Arc::clone(&seen);
    drop(sim.find(move |candidate: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            content, bounds, ..
        } = candidate
        {
            sink.lock().unwrap().push((content.to_owned(), bounds.x));
        }
        None
    }));
    seen.lock().unwrap().clone()
}

#[test]
fn the_header_stays_over_the_columns_at_any_horizontal_scroll() {
    for scroll_x in [0.0_f32, 777.0, 1234.0, 1.0e9] {
        for optional in [false, true] {
            let mut rig = big_rig(60);
            rig.app(CrosstableMessage::SetFlag(CrossFlag::NumberedColumns, true));
            rig.app(CrosstableMessage::SetFlag(CrossFlag::Tiebreaks, optional));
            rig.app(CrosstableMessage::SetFlag(CrossFlag::Ratings, optional));
            rig.settle();
            // Scroll down to the rows whose diagonal cell is in the columns
            // that are built (the column of player `c` is about 28 px wide).
            let down = if scroll_x < 1.0e8 {
                ((scroll_x - 330.0) / 28.0).max(0.0) * 27.0
            } else {
                0.0
            };
            rig.ui(Message::Panels(DataPanelsMessage::CrossScrolled {
                offset: down,
                height: 600.0,
                offset_x: scroll_x,
                width: 1000.0,
            }));
            let mut sim = rig.sim(1400.0, 900.0);
            let all = placed(&mut sim);
            // The header is what comes before the first row ("1:"). The
            // diagonal of the grid is the only "." the table draws: the cell
            // of player `r` sits under the header that says `r + 1`.
            let end = all.iter().position(|(t, _)| t.ends_with(':')).unwrap();
            let header = &all[..end];
            let mut pairs = 0;
            for (_, x) in all[end..].iter().filter(|(t, _)| t == ".") {
                let under = header
                    .iter()
                    .filter(|(t, hx)| t.parse::<u32>().is_ok() && (hx - x).abs() < 0.5)
                    .count();
                assert!(
                    under == 1,
                    "no header over a cell at {x} (scroll {scroll_x})"
                );
                pairs += 1;
            }
            assert!(pairs > 0 || scroll_x > 1.0e8, "a diagonal cell is built");
        }
    }
}

#[test]
fn the_knockout_builds_only_the_blocks_near_the_viewport() {
    let count = |players| {
        let mut rig = big_rig(players);
        rig.app(CrosstableMessage::SetFormat(CrossFormat::Knockout));
        rig.settle();
        let mut sim = rig.sim(1400.0, 900.0);
        let all = texts(&mut sim);
        assert!(all.iter().any(|t| t == "P00"), "the first block is there");
        all.len()
    };
    // One player meets all the others, so a table has `players - 1` blocks
    // that are 25 px high: only with this many do they pass the viewport.
    assert_eq!(count(100), count(120));
}

/// `(text, top edge, height)` of every text the window draws.
fn boxes(sim: &mut Simulator<'_, Message>) -> Vec<(String, f32, f32)> {
    use iced_test::selector::Candidate;
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = std::sync::Arc::clone(&seen);
    drop(sim.find(move |candidate: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            content, bounds, ..
        } = candidate
        {
            sink.lock()
                .unwrap()
                .push((content.to_owned(), bounds.y, bounds.height));
        }
        None
    }));
    seen.lock().unwrap().clone()
}

#[test]
fn the_fixed_heights_of_the_knockout_blocks_fit_what_the_widgets_take() {
    use mychess_gui::windows::crosstable_panel::{
        KNOCKOUT_GAP, KNOCKOUT_MATCH_H, KNOCKOUT_ROUND_H,
    };
    let mut rig = big_rig(12);
    rig.app(CrosstableMessage::SetFormat(CrossFormat::Knockout));
    rig.settle();
    let mut sim = rig.sim(1400.0, 900.0);
    let all = boxes(&mut sim);
    // The title of the round is a button with 2 px of padding on each side;
    // the result of a game is a button with 1 px.
    let (_, _, title) = all.iter().find(|(t, _, _)| t == "1:").expect("title");
    assert!(title + 4.0 <= KNOCKOUT_ROUND_H + 0.01, "{title}");
    let (_, _, symbol) = all.iter().find(|(t, _, _)| t == "1").expect("symbol");
    assert!(symbol + 2.0 <= KNOCKOUT_MATCH_H + 0.01, "{symbol}");
    // The blocks are laid one under the other at the height of their slot:
    // the sum of the heights of the window is what the column takes.
    let step = KNOCKOUT_MATCH_H + KNOCKOUT_GAP;
    // The score of each match is a text of its own.
    let firsts: Vec<f32> = all
        .iter()
        .filter(|(t, _, _)| t.starts_with(" 1.0 /"))
        .map(|(_, y, _)| *y)
        .collect();
    assert!(firsts.len() > 5);
    for pair in firsts.windows(2) {
        assert!((pair[1] - pair[0] - step).abs() < 0.5, "{pair:?}");
    }
}
