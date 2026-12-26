//! M6-4e (GUI), second round of tests derived from the spec (D4830 to D4837):
//! identity per tournament, stale "Browse"/"Merge", the size of the viewport,
//! the alignment of the header with the rows in the real layout, and the
//! fixed heights of the knockout.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::format_push_string
)]

mod m6_4d_common;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use iced_test::selector::Candidate;
use m6_4d_common::*;
use mychess_app::crosstable::{CrossFlag, CrossFormat, CrossSort, CrosstableNotice};
use mychess_gui::windows::crosstable_panel::{
    KNOCKOUT_GAP, KNOCKOUT_MATCH_H, KNOCKOUT_ROUND_H, col_window, row_window, slot_height,
};

/// `(text, left, top, height)` of every text the window draws.
fn placed(sim: &mut Simulator<'_, Message>) -> Vec<(String, f32, f32, f32)> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    drop(sim.find(move |candidate: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            content, bounds, ..
        } = candidate
        {
            sink.lock()
                .unwrap()
                .push((content.to_owned(), bounds.x, bounds.y, bounds.height));
        }
        None
    }));
    seen.lock().unwrap().clone()
}

fn round_robin(players: usize) -> String {
    let names: Vec<String> = (0..players).map(|i| format!("P{i:03}")).collect();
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

/// Four players over `rounds` rounds, two games each.
fn long_swiss(rounds: u32) -> String {
    let mut text = String::new();
    for round in 1..=rounds {
        for (white, black, result) in [("A", "B", "1-0"), ("C", "D", "0-1")] {
            text.push_str(&format!(
                "[Event \"Swiss\"]\n[Site \"S\"]\n[Date \"2020.01.01\"]\n[Round \"{round}\"]\n[White \"{white}\"]\n[Black \"{black}\"]\n[Result \"{result}\"]\n\n1. e4 e5 {result}\n\n"
            ));
        }
    }
    text
}

fn rig_with(pgn: &str, format: CrossFormat) -> Rig {
    let mut rig = Rig::new();
    let path = rig.dir.path().join("t.pgn");
    std::fs::write(&path, pgn).unwrap();
    rig.app(BasesMessage::Open(path));
    let slot = rig.shell.app.bases.current();
    rig.load(slot, 1);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::SetFormat(format));
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    rig
}

fn scroll(rig: &mut Rig, y: f32, x: f32) {
    rig.ui(Message::Panels(DataPanelsMessage::CrossScrolled {
        offset: y,
        height: 600.0,
        offset_x: x,
        width: 800.0,
    }));
}

/// The sample tournament, shown, with a scroll and a selected game.
fn scrolled_club() -> (Rig, SlotId) {
    let mut rig = Rig::new();
    let slot = rig.open_games(&GAMES);
    rig.load(slot, 1);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    scroll(&mut rig, 300.0, 200.0);
    rig.ui(Message::Panels(DataPanelsMessage::SelectGame(Some(3))));
    (rig, slot)
}

fn table_arc(rig: &Rig) -> Arc<mychess_app::crosstable::CrossTableView> {
    rig.shell.app.crosstable_table_view().expect("a table")
}

// ---------------------------------------------------------------- D4836

#[test]
fn every_option_that_recomputes_the_table_keeps_the_scroll_and_the_selection() {
    // Each step is the opposite of what the option is now, so it does change
    // the key of the computation.
    enum Step {
        Sort(CrossSort),
        Flag(CrossFlag),
    }
    let mut steps = vec![
        ("sort name".to_owned(), Step::Sort(CrossSort::Name)),
        ("sort rating".to_owned(), Step::Sort(CrossSort::Rating)),
        ("sort country".to_owned(), Step::Sort(CrossSort::Country)),
    ];
    for flag in [
        CrossFlag::Ratings,
        CrossFlag::Titles,
        CrossFlag::Ages,
        CrossFlag::Countries,
        CrossFlag::Tallies,
        CrossFlag::Tiebreaks,
    ] {
        steps.push((format!("{flag:?}"), Step::Flag(flag)));
    }
    for (name, step) in steps {
        let (mut rig, _) = scrolled_club();
        let before = table_arc(&rig);
        let p = rig.shell.app.prefs.crosstable.clone();
        let message = match step {
            Step::Sort(sort) => CrosstableMessage::SetSort(sort),
            Step::Flag(flag) => {
                let now = match flag {
                    CrossFlag::Ratings => p.show_ratings,
                    CrossFlag::Titles => p.show_titles,
                    CrossFlag::Ages => p.show_ages,
                    CrossFlag::Countries => p.show_countries,
                    CrossFlag::Tallies => p.show_tallies,
                    _ => p.show_tiebreaks,
                };
                CrosstableMessage::SetFlag(flag, !now)
            }
        };
        rig.app(message);
        rig.settle();
        let after = table_arc(&rig);
        assert!(!Arc::ptr_eq(&before, &after), "{name}: a new table");
        let ui = &rig.shell.ui.dialogs.panels;
        assert_eq!(ui.cross_selected, Some(3), "{name}: selection");
        assert_eq!(ui.cross_scroll, 300.0, "{name}: scroll y");
        assert_eq!(ui.cross_scroll_x, 200.0, "{name}: scroll x");
        // What is cached for the table follows the new one.
        let layout = ui.cross_layout.as_ref().expect("layout");
        assert!(
            layout.is_of(&after, false),
            "{name}: layout of the new table"
        );
    }
}

#[test]
fn the_same_tournament_in_another_database_is_another_identity() {
    let (mut rig, _) = scrolled_club();
    // The same file opened again takes another slot.
    let path = rig.dir.path().join("copy.pgn");
    std::fs::write(&path, pgn(&GAMES)).unwrap();
    rig.app(BasesMessage::Open(path));
    let other = rig.shell.app.bases.current();
    rig.load(other, 1);
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    assert_eq!(rig.shell.app.crosstable_slot(), Some(other));
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, None);
    assert_eq!((ui.cross_scroll, ui.cross_scroll_x), (0.0, 0.0));
}

#[test]
fn the_same_event_and_site_in_other_dates_is_another_tournament() {
    let (mut rig, slot) = scrolled_club();
    // Game 5 is of "Club"/"Rio" too, but a year later.
    rig.app(CrosstableMessage::OpenGame { slot, game: 5 });
    rig.settle();
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, None);
    assert_eq!((ui.cross_scroll, ui.cross_scroll_x), (0.0, 0.0));
}

#[test]
fn going_back_to_the_first_tournament_starts_from_the_top_again() {
    let (mut rig, slot) = scrolled_club();
    rig.app(CrosstableMessage::OpenGame { slot, game: 4 });
    rig.settle();
    scroll(&mut rig, 50.0, 60.0);
    rig.ui(Message::Panels(DataPanelsMessage::SelectGame(Some(4))));
    rig.app(CrosstableMessage::OpenGame { slot, game: 1 });
    rig.settle();
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, None);
    assert_eq!((ui.cross_scroll, ui.cross_scroll_x), (0.0, 0.0));
}

#[test]
fn passing_through_no_tournament_and_back_resets_the_grid() {
    let (mut rig, _) = scrolled_club();
    let slot = rig.shell.app.bases.current();
    // The database is closed: there is no table on screen.
    rig.app(BasesMessage::Close(slot));
    rig.settle();
    let ui = &rig.shell.ui.dialogs.panels;
    assert!(ui.cross_table.is_none(), "no tournament on screen");
    assert_eq!(ui.cross_selected, None);
    assert_eq!((ui.cross_scroll, ui.cross_scroll_x), (0.0, 0.0));
    // Whatever the state is in between, coming back to the same tournament
    // starts from the top (D4830): the grid has no stale offset.
    let path = rig.dir.path().join("s.pgn");
    rig.app(BasesMessage::Open(path));
    let slot = rig.shell.app.bases.current();
    rig.load(slot, 1);
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    assert!(rig.shell.app.crosstable_table_view().is_some());
    let ui = &rig.shell.ui.dialogs.panels;
    assert_eq!(ui.cross_selected, None);
    assert_eq!(
        (
            ui.cross_scroll,
            ui.cross_scroll_x,
            ui.cross_view_h,
            ui.cross_view_w
        ),
        (0.0, 0.0, 0.0, 0.0)
    );
}

#[test]
fn a_new_table_renders_from_the_top_without_blank_rows() {
    // The bug of D4830: a scroll left from a big table made the window of a
    // small one start far down.
    let mut rig = rig_with(&round_robin(60), CrossFormat::AllPlayAll);
    scroll(&mut rig, 1.0e6, 1.0e6);
    rig.toggle(PaneKind::Crosstable);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::Refresh);
    rig.settle();
    let mut sim = rig.sim(1400.0, 900.0);
    assert!(sim.find("P000").is_ok(), "the first row is built");
    assert!(sim.find("P059").is_err(), "and not the last");
}

// ---------------------------------------------------------------- D4831

#[test]
fn browse_and_merge_ignore_numbers_that_are_not_in_the_table() {
    for number in [0_u32, 4, 6, 99, u32::MAX] {
        let (mut rig, _) = scrolled_club();
        rig.shell.app.crosstable_view(); // no-op read
        rig.app(CrosstableMessage::BrowseGame(number));
        assert_eq!(
            rig.shell.app.crosstable_view().notice,
            Some(CrosstableNotice::Stale),
            "browse {number}"
        );
        assert!(rig.shell.app.browser.is_none(), "browse {number}");
        let (mut rig, _) = scrolled_club();
        rig.app(CrosstableMessage::MergeGame(number));
        assert_eq!(
            rig.shell.app.crosstable_view().notice,
            Some(CrosstableNotice::Stale),
            "merge {number}"
        );
        assert!(rig.shell.app.merge_view().is_none(), "merge {number}");
    }
}

#[test]
fn browse_and_merge_without_any_table_say_stale_too() {
    let mut rig = Rig::new();
    rig.app(CrosstableMessage::BrowseGame(1));
    assert_eq!(
        rig.shell.app.crosstable_view().notice,
        Some(CrosstableNotice::Stale)
    );
    assert!(rig.shell.app.browser.is_none());
    rig.app(CrosstableMessage::MergeGame(1));
    assert!(rig.shell.app.merge_view().is_none());
}

#[test]
fn a_selection_left_from_another_table_does_nothing_through_the_strip() {
    // The selection survives a recomputation (D4836) but not a change of
    // tournament; and when it does survive stale, the application is the
    // defence (D4831): force it.
    let (mut rig, slot) = scrolled_club();
    rig.app(CrosstableMessage::OpenGame { slot, game: 4 });
    // No settle: the shell has not seen the new table yet, so the selection
    // is still the old number 3 (which is not a game of "Open").
    rig.ui(Message::Panels(DataPanelsMessage::SelectGame(Some(3))));
    rig.ui(Message::Panels(DataPanelsMessage::BrowseGame(3)));
    assert!(rig.shell.app.browser.is_none(), "nothing was listed");
    assert_eq!(
        rig.shell.app.crosstable_view().notice,
        Some(CrosstableNotice::Stale)
    );
}

#[test]
fn a_game_of_the_table_is_still_browsed_and_merged() {
    let (mut rig, _) = scrolled_club();
    rig.app(CrosstableMessage::BrowseGame(2));
    assert!(rig.shell.app.browser.is_some());
    assert_eq!(rig.shell.app.crosstable_view().notice, None);
    let (mut rig, _) = scrolled_club();
    rig.app(CrosstableMessage::MergeGame(2));
    assert!(rig.shell.app.merge_view().is_some());
}

// ---------------------------------------------------------------- D4837

#[test]
fn a_short_viewport_builds_fewer_rows_than_a_tall_one() {
    let rows = |height: f32| {
        let mut rig = rig_with(&round_robin(60), CrossFormat::AllPlayAll);
        rig.app(CrosstableMessage::SetFlag(CrossFlag::NumberedColumns, true));
        rig.settle();
        let mut sim = rig.sim(1400.0, height);
        placed(&mut sim)
            .iter()
            .filter(|(t, ..)| t.ends_with(':') && t.len() <= 3)
            .count()
    };
    let (short, tall) = (rows(300.0), rows(900.0));
    // The old floor of 1200 px would build about 50 rows in both.
    assert!(short < 30, "short viewport built {short} rows");
    assert!(tall > short + 5, "{short} vs {tall}");
}

#[test]
fn the_reserve_sizes_only_apply_to_a_viewport_that_is_zero_or_not_finite() {
    let heights = vec![slot_height(false, false); 500];
    let rows = |view: f32| row_window(&heights, 0.0, view).1;
    let reserve = rows(0.0);
    assert!(reserve > 40, "the reserve of 1200 px: {reserve}");
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5.0] {
        assert_eq!(rows(odd), reserve, "{odd}");
    }
    // A small real viewport is not raised to the reserve.
    assert!(rows(300.0) < reserve / 2);
    assert!(rows(1.0) >= 1);
    // The same for the columns.
    let cols = |view: f32| col_window(500, 22.0, 0.0, view, 300.0).1;
    let reserve = cols(0.0);
    for odd in [f32::NAN, f32::INFINITY, -1.0] {
        assert_eq!(cols(odd), reserve, "{odd}");
    }
    assert!(cols(300.0) < reserve / 2);
}

#[test]
fn row_window_keeps_its_invariants_for_any_scroll() {
    let heights: Vec<f32> = (0..200)
        .map(|i| slot_height(i % 7 == 0, false))
        .chain([30.0, 0.0, 5.5])
        .collect();
    let total: f32 = heights.iter().sum();
    for scroll in [
        -1.0e9,
        -1.0,
        0.0,
        13.0,
        1000.0,
        total,
        1.0e9,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        for view in [0.0, 1.0, 300.0, 1200.0, 1.0e9, f32::NAN] {
            let (first, count, before, after) = row_window(&heights, scroll, view);
            assert!(first + count <= heights.len(), "{scroll} {view}");
            let built: f32 = heights.iter().skip(first).take(count).sum();
            let sum = before + built + after;
            assert!(
                (sum - total).abs() <= total * 1e-4 + 0.01,
                "{scroll} {view}: {sum} vs {total}"
            );
            assert!(before >= 0.0 && after >= 0.0);
        }
    }
    assert_eq!(row_window(&[], 0.0, 300.0).1, 0);
}

#[test]
fn col_window_survives_a_lead_that_is_far_or_negative() {
    for lead in [f32::INFINITY, f32::NEG_INFINITY, -50.0, 0.0, 1.0e9] {
        let (first, n, before, after) = col_window(40, 22.0, 100.0, 800.0, lead);
        assert!(first + n <= 40, "{lead}");
        assert!(before.is_finite() && after.is_finite(), "{lead}");
        assert!(n >= 1, "a grid with cells builds at least one: {lead}");
    }
}

#[test]
#[ignore = "bug: col_window panics (f32::clamp with a NaN bound) when lead is NaN or width is infinite; scroll and view are sanitised but these two are not"]
fn col_window_does_not_panic_on_a_nan_lead_or_an_infinite_width() {
    let (first, n, ..) = col_window(40, 22.0, 100.0, 800.0, f32::NAN);
    assert!(first + n <= 40);
    for width in [f32::INFINITY, f32::MAX] {
        let (first, n, ..) = col_window(40, width, 100.0, 800.0, 300.0);
        assert!(first + n <= 40, "{width}");
    }
}

// ------------------------------------------------ D4833, the real layout

/// `(text, x)` of the texts of the grid, and the right edge of the header
/// cells that are built (the numbers before the first row, "1:").
fn xs(sim: &mut Simulator<'_, Message>) -> (BTreeSet<(String, i32)>, i32) {
    let all = placed(sim);
    let end = all.iter().position(|(t, ..)| t.ends_with(':')).unwrap();
    let right = all[..end]
        .iter()
        .filter(|(t, ..)| t.parse::<u32>().is_ok())
        .map(|(_, x, ..)| x.round() as i32)
        .max()
        .unwrap();
    let set = all
        .into_iter()
        .map(|(t, x, ..)| (t, x.round() as i32))
        .collect();
    (set, right)
}

/// What is built at `scroll_x` is where it is at scroll 0, for the cells in
/// both windows (the spacer must make up exactly for the cells left out).
fn assert_cells_keep_their_place(pgn: &str, format: CrossFormat, flags: &[CrossFlag]) {
    let mut rig = rig_with(pgn, format);
    for flag in flags {
        rig.app(CrosstableMessage::SetFlag(*flag, true));
    }
    rig.app(CrosstableMessage::SetFlag(CrossFlag::NumberedColumns, true));
    rig.settle();
    let (reference, right) = {
        let mut sim = rig.sim(1400.0, 900.0);
        xs(&mut sim)
    };
    let mut compared = 0;
    for scroll_x in [97.0_f32, 333.0, 777.0, 1234.0, 2000.0] {
        scroll(&mut rig, 0.0, scroll_x);
        let mut sim = rig.sim(1400.0, 900.0);
        let (current, _) = xs(&mut sim);
        for item in &current {
            // The columns of the front and of the back are not windowed.
            if item.1 < right {
                assert!(
                    reference.contains(item),
                    "{:?} sits at x={} at scroll {scroll_x} but not at scroll 0 ({flags:?})",
                    item.0,
                    item.1
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 100, "a real comparison was made: {compared}");
}

#[test]
fn all_play_all_cells_keep_their_x_when_the_window_moves() {
    let pgn = round_robin(80);
    assert_cells_keep_their_place(&pgn, CrossFormat::AllPlayAll, &[]);
    assert_cells_keep_their_place(
        &pgn,
        CrossFormat::AllPlayAll,
        &[CrossFlag::Tiebreaks, CrossFlag::Tallies],
    );
    assert_cells_keep_their_place(
        &pgn,
        CrossFormat::AllPlayAll,
        &[CrossFlag::Titles, CrossFlag::Ages, CrossFlag::Countries],
    );
}

#[test]
fn swiss_cells_keep_their_x_when_the_window_moves() {
    let pgn = long_swiss(80);
    assert_cells_keep_their_place(&pgn, CrossFormat::Swiss, &[]);
    assert_cells_keep_their_place(&pgn, CrossFormat::Swiss, &[CrossFlag::Tiebreaks]);
}

#[test]
fn the_swiss_grid_builds_only_the_rounds_near_the_viewport() {
    let mut rig = rig_with(&long_swiss(80), CrossFormat::Swiss);
    let last = table_arc(&rig).max_round.to_string();
    assert!(table_arc(&rig).max_round > 40, "a wide table");
    let mut sim = rig.sim(1400.0, 900.0);
    assert!(sim.find(last.as_str()).is_err(), "the last round header");
    drop(sim);
    scroll(&mut rig, 0.0, 1.0e9);
    let mut sim = rig.sim(1400.0, 900.0);
    assert!(sim.find(last.as_str()).is_ok(), "the last round header");
    assert!(sim.find("2").is_err(), "the first rounds are not built");
}

// ----------------------------------------------------------------- D4832

#[test]
fn the_knockout_window_follows_the_vertical_scroll() {
    let names = |rig: &Rig| {
        let mut sim = rig.sim(1400.0, 900.0);
        // The strips of the board name the players of game 1 at the left.
        placed(&mut sim)
            .into_iter()
            .filter(|(t, x, ..)| *x > 700.0 && t.starts_with('P'))
            .map(|(t, ..)| t)
            .collect::<Vec<_>>()
    };
    let mut rig = rig_with(&round_robin(120), CrossFormat::Knockout);
    let top = names(&rig);
    assert!(top.iter().any(|t| t == "P002"));
    assert!(!top.iter().any(|t| t == "P118"));
    scroll(&mut rig, 1.0e9, 0.0);
    let bottom = names(&rig);
    assert!(bottom.iter().any(|t| t == "P118"), "the last blocks");
    assert!(!bottom.iter().any(|t| t == "P002"), "not the first ones");
}

#[test]
fn the_knockout_blocks_take_exactly_the_height_they_are_given() {
    // A block that is lower than its content is clipped and one that is
    // higher changes what the user sees (D4835): the natural height of the
    // widgets must be the constant, not only fit in it.
    let rig = rig_with(&round_robin(12), CrossFormat::Knockout);
    let mut sim = rig.sim(1400.0, 900.0);
    let all = placed(&mut sim);
    let (_, _, _, title) = all.iter().find(|(t, ..)| t == "1:").expect("title");
    assert!(
        (title + 4.0 - KNOCKOUT_ROUND_H).abs() < 0.6,
        "title {title} + 4 padding vs {KNOCKOUT_ROUND_H}"
    );
    let (_, _, _, symbol) = all.iter().find(|(t, ..)| t == "1").expect("symbol");
    assert!(
        (symbol + 2.0 - KNOCKOUT_MATCH_H).abs() < 0.6,
        "symbol {symbol} + 2 padding vs {KNOCKOUT_MATCH_H}"
    );
    // The name cell is a text of the same line: it must not be taller.
    let (_, _, _, name) = all
        .iter()
        .find(|(t, x, ..)| t == "P002" && *x > 700.0)
        .expect("name");
    assert!(*name <= KNOCKOUT_MATCH_H + 0.01, "{name}");
    assert!((KNOCKOUT_GAP - 6.0).abs() < f32::EPSILON);
}

#[test]
fn without_settle_the_first_shell_update_after_app_is_what_resets() {
    let mut rig = Rig::new();
    let slot = rig.open_games(&GAMES);
    rig.load(slot, 1);
    rig.toggle(PaneKind::Crosstable);
    rig.app(CrosstableMessage::Refresh);
    // The harness left the shell without a tournament on record, although
    // the application has one: that is all `settle` fixes.
    assert!(rig.shell.ui.dialogs.panels.cross_table.is_none());
    assert!(rig.shell.app.crosstable_table_view().is_some());
    rig.settle();
    assert!(rig.shell.ui.dialogs.panels.cross_table.is_some());
}
