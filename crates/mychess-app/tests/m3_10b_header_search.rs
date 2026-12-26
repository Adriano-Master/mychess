//! Tests of the controller side of the header search window (spec
//! `m3-10-janela-busca-cabecalho.md`, slice b).
#![allow(
    clippy::assert_is_empty,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines
)]
mod m6_1b_common;

use m6_1b_common::*;
use mychess_app::{
    Action, FieldErrorKind, FlagChoice, GameNumberPreset, HeaderField, HeaderFlag,
    HeaderSavedCommand, HeaderSearchMessage, HeaderSearchNotice, HeaderSearchUi,
};
use mychess_app::{HeaderTitle, NameKind, SpellingMessage};
use mychess_core::PartialDate;
use mychess_db::{FilterOp, HeaderSearch, TitleSet};

fn hs(rig: &mut Rig, message: HeaderSearchMessage) -> Vec<Effect> {
    rig.send(Message::HeaderSearch(message))
}

fn text(rig: &mut Rig, field: HeaderField, value: &str) {
    hs(rig, HeaderSearchMessage::SetText(field, value.to_owned()));
}

fn notice(rig: &Rig) -> Option<HeaderSearchNotice> {
    rig.state.header_search_view().and_then(|v| v.notice)
}

fn opened() -> (Rig, SlotId, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new();
    let slot = rig.open_games(dir.path(), "s.pgn", &GAMES);
    hs(&mut rig, HeaderSearchMessage::Open);
    (rig, slot, dir)
}

#[test]
fn the_default_form_is_the_default_query() {
    assert_eq!(
        HeaderSearchUi::default().query().unwrap(),
        HeaderSearch::default()
    );
}

#[test]
fn the_action_opens_the_window_and_reopening_keeps_the_fields() {
    let mut rig = Rig::new();
    assert!(rig.state.header_search_view().is_none());
    rig.send(Message::Action(Action::SearchHeader));
    assert!(rig.state.header_search_view().is_some());
    let (mut rig, _slot, _dir) = opened();
    text(&mut rig, HeaderField::White, "abc");
    hs(&mut rig, HeaderSearchMessage::Open);
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "abc");
}

#[test]
fn bad_numbers_and_dates_are_errors_not_panics() {
    let (mut rig, _slot, _dir) = opened();
    text(&mut rig, HeaderField::WhiteEloMin, "-");
    text(&mut rig, HeaderField::DiffMax, "99999");
    text(&mut rig, HeaderField::DateMin, "20x0");
    text(&mut rig, HeaderField::EcoMax, "Z99");
    text(
        &mut rig,
        HeaderField::GameNumberMin,
        "99999999999999999999999",
    );
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(
        view.error(HeaderField::WhiteEloMin),
        Some(FieldErrorKind::NotANumber)
    );
    assert_eq!(
        view.error(HeaderField::DiffMax),
        Some(FieldErrorKind::OutOfRange)
    );
    assert_eq!(
        view.error(HeaderField::DateMin),
        Some(FieldErrorKind::BadDate)
    );
    assert_eq!(
        view.error(HeaderField::EcoMax),
        Some(FieldErrorKind::BadEco)
    );
    assert_eq!(
        view.error(HeaderField::GameNumberMin),
        Some(FieldErrorKind::OutOfRange)
    );
    assert!(!view.can_start);
    let effects = hs(&mut rig, HeaderSearchMessage::Start);
    assert!(effects.is_empty());
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::InvalidForm));
}

#[test]
fn dates_are_completed_as_the_scid_does() {
    let (mut rig, _slot, _dir) = opened();
    text(&mut rig, HeaderField::DateMin, "2000.01.01");
    text(&mut rig, HeaderField::DateMax, "2000");
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.date_min_effective.as_deref(), Some("2000.??.??"));
    assert_eq!(view.date_max_effective.as_deref(), Some("2000.12.31"));
    // The text stays as typed.
    assert_eq!(view.text(HeaderField::DateMin), "2000.01.01");
}

#[test]
fn start_is_disabled_without_a_database() {
    let mut rig = Rig::new();
    hs(&mut rig, HeaderSearchMessage::Open);
    let view = rig.state.header_search_view().unwrap();
    assert!(!view.can_start);
    // The clipbase has no games.
    let effects = hs(&mut rig, HeaderSearchMessage::Start);
    assert!(effects.is_empty());
    assert!(matches!(
        notice(&rig),
        Some(HeaderSearchNotice::NoDatabase | HeaderSearchNotice::EmptyDatabase)
    ));
}

#[test]
fn a_search_by_white_fills_the_filter_and_loads_the_first_game() {
    let (mut rig, slot, _dir) = opened();
    text(&mut rig, HeaderField::White, "W3");
    assert!(rig.state.header_search_view().unwrap().can_start);
    hs(&mut rig, HeaderSearchMessage::Start);
    assert_eq!(rig.filter_numbers(slot), vec![4]);
    assert_eq!(rig.state.bases.slot(slot).unwrap().current_game, Some(4));
    let view = rig.state.header_search_view().unwrap();
    let summary = view.summary.unwrap();
    assert_eq!((summary.matched, summary.start_count), (1, 6));
    assert!(view.running.is_none());
}

#[test]
fn the_result_matches_a_direct_call_of_the_engine() {
    let (mut rig, slot, _dir) = opened();
    text(&mut rig, HeaderField::Event, "E*");
    text(&mut rig, HeaderField::Black, "b1,b2");
    let expected = {
        let query = rig.state.header_search().query().unwrap();
        let source = rig.state.bases.slot(slot).unwrap().source.clone();
        let mut db = source.lock();
        let mut filter = mychess_db::Filter::new(6);
        let stats = mychess_db::PlayerStats::from_database(&*db);
        mychess_db::search_header(
            &mut *db,
            &query,
            &mut filter,
            &stats,
            None,
            &mut mychess_db::NoProgress,
            &mychess_db::CancelToken::new(),
        )
        .unwrap();
        filter.iter_games().collect::<Vec<_>>()
    };
    hs(&mut rig, HeaderSearchMessage::Start);
    assert_eq!(rig.filter_numbers(slot), expected);
}

#[test]
fn a_stopped_search_leaves_the_filter_as_it_was() {
    let (mut rig, slot, _dir) = opened();
    text(&mut rig, HeaderField::White, "W3");
    let mut effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::Start));
    effects.retain(|e| matches!(e, Effect::HeaderSearch { .. }));
    assert_eq!(effects.len(), 1);
    assert!(rig.state.header_search_view().unwrap().running.is_some());
    // A second start is ignored while it runs.
    assert!(
        rig.raw(Message::HeaderSearch(HeaderSearchMessage::Start))
            .is_empty()
    );
    rig.raw(Message::HeaderSearch(HeaderSearchMessage::Stop));
    let answer = rig.perform(effects.remove(0));
    rig.send(answer);
    assert_eq!(rig.filter_numbers(slot), vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::Interrupted));
    assert!(rig.state.header_search_view().unwrap().running.is_none());
}

#[test]
fn closing_cancels_and_the_late_answer_is_dropped() {
    let (mut rig, slot, _dir) = opened();
    text(&mut rig, HeaderField::White, "W3");
    let mut effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::Start));
    effects.retain(|e| matches!(e, Effect::HeaderSearch { .. }));
    rig.raw(Message::HeaderSearch(HeaderSearchMessage::Close));
    let answer = rig.perform(effects.remove(0));
    rig.send(answer);
    assert_eq!(rig.filter_numbers(slot).len(), 6);
}

#[test]
fn an_answer_for_a_slot_that_changed_is_dropped() {
    let (mut rig, slot, _dir) = opened();
    text(&mut rig, HeaderField::White, "W3");
    let mut effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::Start));
    effects.retain(|e| matches!(e, Effect::HeaderSearch { .. }));
    let answer = rig.perform(effects.remove(0));
    // The database went away under the search.
    rig.send(BasesMessage::Close(slot));
    rig.send(answer);
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::Stale));
}

#[test]
fn defaults_keep_the_operation_and_the_section_of_flags() {
    let (mut rig, _slot, _dir) = opened();
    hs(&mut rig, HeaderSearchMessage::ToggleFlags);
    hs(&mut rig, HeaderSearchMessage::SetOp(SearchOp::And));
    text(&mut rig, HeaderField::White, "x");
    hs(
        &mut rig,
        HeaderSearchMessage::SetFlag(HeaderFlag::Deleted, FlagChoice::No),
    );
    hs(&mut rig, HeaderSearchMessage::Defaults);
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "");
    assert_eq!(view.op, SearchOp::And);
    assert!(view.flags_open);
    assert!(view.flags.iter().all(|f| f.choice == FlagChoice::Both));
}

#[test]
fn the_batch_buttons_change_only_game_and_custom_flags() {
    let (mut rig, _slot, _dir) = opened();
    hs(&mut rig, HeaderSearchMessage::SetAllFlags(FlagChoice::Yes));
    let view = rig.state.header_search_view().unwrap();
    for f in &view.flags {
        let expected = if f.flag.in_batch() {
            FlagChoice::Yes
        } else {
            FlagChoice::Both
        };
        assert_eq!(f.choice, expected, "{:?}", f.flag);
    }
    assert_eq!(view.flags.iter().filter(|f| f.flag.in_batch()).count(), 18);
}

#[test]
fn game_number_presets_and_eco_presets_fill_only_their_fields() {
    let (mut rig, _slot, _dir) = opened();
    hs(&mut rig, HeaderSearchMessage::SetIncludeNoEco(true));
    hs(
        &mut rig,
        HeaderSearchMessage::SetGameNumbers(GameNumberPreset::Last(50)),
    );
    hs(&mut rig, HeaderSearchMessage::ApplyEcoPreset(0));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::GameNumberMin), "-50");
    assert_eq!(view.text(HeaderField::GameNumberMax), "-1");
    assert_eq!(view.text(HeaderField::EcoMin), "A04");
    assert_eq!(view.text(HeaderField::EcoMax), "A09");
    assert!(view.include_no_eco);
    hs(&mut rig, HeaderSearchMessage::ApplyEcoPreset(usize::MAX));
}

#[test]
fn year_to_today_fills_the_dates_from_the_injected_date() {
    let (mut rig, _slot, _dir) = opened();
    let effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::YearToToday));
    let request = effects
        .iter()
        .find_map(|e| match e {
            Effect::QueryToday { request } => Some(*request),
            _ => None,
        })
        .expect("today asked");
    let date: PartialDate = "2024.02.29".parse().unwrap();
    rig.send(Message::Today(request, date));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::DateMin), "2023.02.28");
    assert_eq!(view.text(HeaderField::DateMax), "2024.02.29");
}

#[test]
fn name_completion_suggests_from_the_book() {
    let (mut rig, _slot, _dir) = opened();
    rig.state.names.observe(NameKind::Player, "Smith, John");
    text(&mut rig, HeaderField::White, "smi");
    let view = rig.state.header_search_view().unwrap();
    let suggestions = view.suggestions.unwrap();
    assert_eq!(suggestions.field, HeaderField::White);
    assert_eq!(suggestions.names[0].0, "Smith, John");
    hs(
        &mut rig,
        HeaderSearchMessage::AcceptSuggestion(HeaderField::White, "Smith, John".into()),
    );
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "Smith, John");
    assert!(view.suggestions.is_none());
}

#[test]
fn a_saved_search_round_trips_through_the_toml_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    text(&mut rig, HeaderField::White, "kasparov");
    text(&mut rig, HeaderField::WhiteEloMin, "2700");
    hs(&mut rig, HeaderSearchMessage::Save("mine".into()));
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::Saved("mine".into())));
    let file = dir.path().join("searches").join("mine.toml");
    assert!(file.is_file(), "{file:?}");
    hs(&mut rig, HeaderSearchMessage::Defaults);
    hs(&mut rig, HeaderSearchMessage::OpenFile(file));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "kasparov");
    assert_eq!(view.text(HeaderField::WhiteEloMin), "2700");
    assert_eq!(
        notice(&rig),
        Some(HeaderSearchNotice::Opened { warnings: 0 })
    );
}

#[test]
fn saving_with_a_bad_name_or_without_a_folder_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    hs(&mut rig, HeaderSearchMessage::Save("  ".into()));
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::InvalidSavedName));
    let mut rig = Rig::new();
    hs(&mut rig, HeaderSearchMessage::Open);
    hs(&mut rig, HeaderSearchMessage::Save("x".into()));
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::NoSavedFolder));
}

#[test]
fn a_header_sso_fills_the_form_and_a_material_sso_goes_to_the_advanced_window() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    let header = dir.path().join("h.sso");
    std::fs::write(&header, "set searchType Header\nset sWhite {kasparov}\n").unwrap();
    hs(&mut rig, HeaderSearchMessage::OpenFile(header));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "kasparov");

    let material = dir.path().join("m.sso");
    std::fs::write(&material, "set searchType Material\nset minMoveNum 1\n").unwrap();
    hs(&mut rig, HeaderSearchMessage::OpenFile(material));
    assert!(rig.state.header_search_view().is_none());
    let advanced = rig.state.advanced_search_view().unwrap();
    assert_eq!(advanced.tab, AdvancedKind::Material);

    let other = dir.path().join("o.sso");
    std::fs::write(&other, "set searchType Bogus\n").unwrap();
    hs(&mut rig, HeaderSearchMessage::Open);
    hs(&mut rig, HeaderSearchMessage::OpenFile(other));
    // An unknown type is refused by the engine as an invalid value: a
    // notice, and the form is not changed (D4724).
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::OpenFailed));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "kasparov");
}

#[test]
fn a_missing_file_is_a_notice_not_a_panic() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    hs(
        &mut rig,
        HeaderSearchMessage::OpenFile(dir.path().join("nope.toml")),
    );
    assert_eq!(notice(&rig), Some(HeaderSearchNotice::OpenFailed));
}

// ---- coverage added for the acceptance criteria without a test ----

/// The effect of a search just started, without answering it.
fn start_held(rig: &mut Rig) -> Effect {
    let mut effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::Start));
    effects.retain(|e| matches!(e, Effect::HeaderSearch { .. }));
    assert_eq!(effects.len(), 1, "one search effect");
    effects.remove(0)
}

fn held_query(effect: &Effect) -> HeaderSearch {
    match effect {
        Effect::HeaderSearch { query, .. } => (**query).clone(),
        other => panic!("not a header search: {other:?}"),
    }
}

fn today(rig: &mut Rig, date: &str) {
    let effects = rig.raw(Message::HeaderSearch(HeaderSearchMessage::YearToToday));
    let request = effects
        .iter()
        .find_map(|e| match e {
            Effect::QueryToday { request } => Some(*request),
            _ => None,
        })
        .expect("today asked");
    rig.send(Message::Today(request, date.parse().unwrap()));
}

#[test]
fn opening_a_material_sso_stops_a_running_search_and_keeps_the_filter() {
    // Regression (D4719, D4724): the material branch must close the window
    // the same way `Close` does, cancelling the search nobody watches.
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    let slot = rig.open_games(dir.path(), "s.pgn", &GAMES);
    hs(&mut rig, HeaderSearchMessage::Open);
    text(&mut rig, HeaderField::White, "W3");
    let held = start_held(&mut rig);
    assert!(rig.state.header_search().is_running());

    let material = dir.path().join("m.sso");
    std::fs::write(&material, "set searchType Material\nset minMoveNum 1\n").unwrap();
    hs(&mut rig, HeaderSearchMessage::OpenFile(material));

    assert!(rig.state.header_search_view().is_none());
    assert!(
        !rig.state.header_search().is_running(),
        "the search must be cancelled with the window"
    );
    assert!(rig.state.advanced_search_view().is_some());
    // The late answer is dropped and does not touch the filter.
    let answer = rig.perform(held);
    rig.send(answer);
    assert_eq!(rig.filter_numbers(slot), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn year_to_today_with_an_impossible_date_leaves_both_fields_as_they_were() {
    let (mut rig, _slot, _dir) = opened();
    text(&mut rig, HeaderField::DateMin, "1999.05.05");
    text(&mut rig, HeaderField::DateMax, "2001.06.06");
    // Year 1 has no previous year (D4705: the fields stay as they were).
    today(&mut rig, "0001.01.01");
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::DateMin), "1999.05.05");
    assert_eq!(view.text(HeaderField::DateMax), "2001.06.06");
}

#[test]
fn year_to_today_moves_29_february_to_28_february_of_the_previous_year() {
    let (mut rig, _slot, _dir) = opened();
    today(&mut rig, "2028.02.29");
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::DateMin), "2027.02.28");
    assert_eq!(view.text(HeaderField::DateMax), "2028.02.29");
}

#[test]
fn year_to_today_with_a_partial_date_fills_nothing() {
    for partial in ["2024.02.??", "2024.??.??"] {
        let (mut rig, _slot, _dir) = opened();
        text(&mut rig, HeaderField::DateMin, "1990");
        let before = rig
            .state
            .header_search_view()
            .unwrap()
            .text(HeaderField::DateMax)
            .to_owned();
        today(&mut rig, partial);
        let view = rig.state.header_search_view().unwrap();
        assert_eq!(view.text(HeaderField::DateMin), "1990", "{partial}");
        assert_eq!(view.text(HeaderField::DateMax), before, "{partial}");
    }
}

/// A spelling file that gives W1 the title GM and W2 the title IM.
fn load_titles(rig: &mut Rig, dir: &std::path::Path) {
    let path = dir.join("spelling.ssp");
    std::fs::write(
        &path,
        "@PLAYER \"., -_*\"\nW1 #GM\nW2 #IM\n@EVENT \"\"\nE0\n@SITE \"\"\n?\n@ROUND \"\"\n1\n",
    )
    .unwrap();
    rig.send(SpellingMessage::Load(path));
    assert!(rig.state.header_search_view().unwrap().titles_enabled);
}

fn only_title(rig: &mut Rig, keep: HeaderTitle) {
    for title in HeaderTitle::ALL {
        hs(
            rig,
            HeaderSearchMessage::SetTitle {
                white: true,
                title,
                on: title == keep,
            },
        );
    }
}

#[test]
fn the_title_filter_uses_the_spelling_file_when_it_is_loaded() {
    let (mut rig, slot, dir) = opened();
    load_titles(&mut rig, dir.path());
    only_title(&mut rig, HeaderTitle::Gm);
    let held = start_held(&mut rig);
    match &held {
        Effect::HeaderSearch { spelling, .. } => assert!(spelling.is_some()),
        _ => unreachable!(),
    }
    assert_eq!(held_query(&held).white_titles, TitleSet::GM);
    let answer = rig.perform(held);
    rig.send(answer);
    // Only W1 (game 2) is a GM.
    assert_eq!(rig.filter_numbers(slot), vec![2]);
}

#[test]
fn without_a_spelling_file_every_title_is_accepted() {
    let (mut rig, slot, _dir) = opened();
    assert!(!rig.state.header_search_view().unwrap().titles_enabled);
    only_title(&mut rig, HeaderTitle::Gm);
    let held = start_held(&mut rig);
    match &held {
        Effect::HeaderSearch { spelling, .. } => assert!(spelling.is_none()),
        _ => unreachable!(),
    }
    let query = held_query(&held);
    assert_eq!(query.white_titles, TitleSet::all());
    assert_eq!(query.black_titles, TitleSet::all());
    let answer = rig.perform(held);
    rig.send(answer);
    assert_eq!(rig.filter_numbers(slot), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn name_completion_works_in_the_five_name_fields() {
    let cases = [
        (HeaderField::White, NameKind::Player, "Alpha, A"),
        (HeaderField::Black, NameKind::Player, "Alpha, A"),
        (HeaderField::Event, NameKind::Event, "Alpha Open"),
        (HeaderField::Site, NameKind::Site, "Alphaville"),
        (HeaderField::Round, NameKind::Round, "Alphafinal"),
    ];
    for (field, kind, name) in cases {
        let (mut rig, _slot, _dir) = opened();
        rig.state.names.observe(kind, name);
        text(&mut rig, field, "alph");
        let view = rig.state.header_search_view().unwrap();
        let suggestions = view.suggestions.unwrap_or_else(|| panic!("{field:?}"));
        assert_eq!(suggestions.field, field);
        assert_eq!(suggestions.names[0].0, name, "{field:?}");
        hs(
            &mut rig,
            HeaderSearchMessage::AcceptSuggestion(field, name.into()),
        );
        let view = rig.state.header_search_view().unwrap();
        assert_eq!(view.text(field), name);
        assert!(view.suggestions.is_none());
    }
}

#[test]
fn name_completion_ignores_other_kinds_and_fields_without_names() {
    let (mut rig, _slot, _dir) = opened();
    rig.state.names.observe(NameKind::Event, "Alpha Open");
    text(&mut rig, HeaderField::White, "alph");
    assert!(
        rig.state
            .header_search_view()
            .unwrap()
            .suggestions
            .is_none()
    );
    rig.state.names.observe(NameKind::Player, "Alpha, A");
    text(&mut rig, HeaderField::WhiteEloMin, "alph");
    assert!(
        rig.state
            .header_search_view()
            .unwrap()
            .suggestions
            .is_none()
    );
}

#[test]
fn a_sso_with_an_unknown_field_opens_with_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    let clean = dir.path().join("clean.sso");
    std::fs::write(&clean, "set searchType Header\nset sWhite {kasparov}\n").unwrap();
    hs(&mut rig, HeaderSearchMessage::OpenFile(clean));
    assert_eq!(
        notice(&rig),
        Some(HeaderSearchNotice::Opened { warnings: 0 })
    );
    let dirty = dir.path().join("dirty.sso");
    std::fs::write(
        &dirty,
        "set searchType Header\nset sWhite {karpov}\nset noSuchField 1\n",
    )
    .unwrap();
    hs(&mut rig, HeaderSearchMessage::OpenFile(dirty));
    let view = rig.state.header_search_view().unwrap();
    assert_eq!(view.text(HeaderField::White), "karpov");
    match notice(&rig) {
        Some(HeaderSearchNotice::Opened { warnings }) => assert!(warnings >= 1),
        other => panic!("expected Opened with warnings, got {other:?}"),
    }
}

#[test]
fn the_chosen_operation_reaches_the_engine_and_matches_a_direct_call() {
    let cases = [
        (SearchOp::Reset, FilterOp::Reset, vec![4, 5, 6]),
        (SearchOp::And, FilterOp::And, vec![4]),
        (SearchOp::Or, FilterOp::Or, vec![2, 3, 4, 5, 6]),
    ];
    for (op, engine, expected) in cases {
        let (mut rig, slot, _dir) = opened();
        // First, a filter of games 2 to 4.
        text(&mut rig, HeaderField::GameNumberMin, "2");
        text(&mut rig, HeaderField::GameNumberMax, "4");
        hs(&mut rig, HeaderSearchMessage::Start);
        assert_eq!(rig.filter_numbers(slot), vec![2, 3, 4]);
        // Then games 4 to 6 combined with it.
        text(&mut rig, HeaderField::GameNumberMin, "4");
        text(&mut rig, HeaderField::GameNumberMax, "6");
        hs(&mut rig, HeaderSearchMessage::SetOp(op));
        let direct = {
            let mut query = rig.state.header_search().query().unwrap();
            query.op = engine;
            let source = rig.state.bases.slot(slot).unwrap().source.clone();
            let mut filter = rig.state.bases.slot(slot).unwrap().filter().clone();
            let mut db = source.lock();
            let stats = mychess_db::PlayerStats::from_database(&*db);
            mychess_db::search_header(
                &mut *db,
                &query,
                &mut filter,
                &stats,
                None,
                &mut mychess_db::NoProgress,
                &mychess_db::CancelToken::new(),
            )
            .unwrap();
            filter.iter_games().collect::<Vec<_>>()
        };
        let held = start_held(&mut rig);
        assert_eq!(held_query(&held).op, engine, "{op:?}");
        let answer = rig.perform(held);
        rig.send(answer);
        assert_eq!(rig.filter_numbers(slot), direct, "{op:?}");
        assert_eq!(direct, expected, "{op:?}");
    }
}

#[test]
fn file_operations_run_one_at_a_time_in_order_and_overflow_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::in_dir(dir.path());
    hs(&mut rig, HeaderSearchMessage::Open);
    let path = |i: usize| dir.path().join(format!("f{i}.toml"));
    let saved_effects = |effects: Vec<Effect>| -> Vec<Effect> {
        effects
            .into_iter()
            .filter(|e| matches!(e, Effect::HeaderSavedSearch { .. }))
            .collect()
    };
    // The first goes out at once; the others wait.
    let mut first = saved_effects(rig.raw(Message::HeaderSearch(HeaderSearchMessage::OpenFile(
        path(0),
    ))));
    assert_eq!(first.len(), 1);
    let mut accepted = 1;
    for i in 1..64 {
        let out = saved_effects(rig.raw(Message::HeaderSearch(HeaderSearchMessage::OpenFile(
            path(i),
        ))));
        assert!(out.is_empty(), "operation {i} must wait its turn");
        if notice(&rig) == Some(HeaderSearchNotice::SavedFailed) {
            break;
        }
        accepted += 1;
    }
    assert_eq!(
        notice(&rig),
        Some(HeaderSearchNotice::SavedFailed),
        "the queue must overflow"
    );
    assert!(accepted > 1, "some operations are queued");
    // Answer them: each answer releases exactly the next, in order.
    let mut served = 0;
    let mut current = first.remove(0);
    loop {
        match &current {
            Effect::HeaderSavedSearch { command, .. } => {
                let HeaderSavedCommand::OpenFile(p) = command else {
                    panic!("unexpected command");
                };
                assert_eq!(p, &path(served));
            }
            _ => unreachable!(),
        }
        served += 1;
        let answer = rig.perform(current);
        let mut next = saved_effects(rig.raw(answer));
        match next.len() {
            0 => break,
            1 => current = next.remove(0),
            n => panic!("{n} operations released at once"),
        }
    }
    assert_eq!(served, accepted);
}
