//! M3-10c (GUI): the header search window ("General search") opens from the
//! Search menu action, draws the form, turns the clicks and the typed fields
//! into the messages of the application and goes away on close (spec M3-10,
//! D4700-D4743, D4750-D4752).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

mod m6_3c_common;

use iced::widget::Id;
use m6_3c_common::{AppAction, G, Tools, six};
use mychess_app::{
    FlagChoice, GameNumberPreset, HeaderField, HeaderFlag, HeaderSearchMessage, HeaderSearchNotice,
    HeaderSummary, Key, KeyInput, Modifiers, NamedKey, SearchOp, SlotId, eco_presets,
};
use mychess_gui::i18n::{I18n, Language};
use mychess_gui::windows::header_search_dialog::{
    HEADER_SEARCH_BOX_ID, HEADER_SEARCH_CLOSE_ID, HEADER_SEARCH_DEFAULTS_ID,
    HEADER_SEARCH_ECO_PICK_ID, HEADER_SEARCH_FLAGS_TOGGLE_ID, HEADER_SEARCH_LOAD_ID,
    HEADER_SEARCH_START_ID, HEADER_SEARCH_STOP_ID, HEADER_SEARCH_YEAR_ID, HeaderUiMessage,
    field_id,
};
use mychess_gui::windows::header_search_text::{flag_label, notice_text, summary_text};
use mychess_gui::windows::menu_bar::{Label, MenuEntry, menu_specs};
use mychess_gui::{Message, ViewOptions};

fn send(tools: &mut Tools, message: HeaderSearchMessage) {
    tools
        .rig
        .msg(Message::HeaderUi(HeaderUiMessage::Send(message)));
}

fn open(tools: &mut Tools) {
    tools.action(AppAction::SearchHeader);
}

fn view(tools: &Tools) -> mychess_app::HeaderSearchView {
    tools.app().header_search_view().expect("open")
}

fn debug(messages: &[Message]) -> String {
    format!("{messages:?}")
}

fn with_base() -> Tools {
    let mut tools = Tools::new();
    let games: Vec<G> = six();
    tools.open_base(&games);
    tools
}

fn click_id(tools: &Tools, id: &'static str) -> String {
    let mut sim = tools.sim_default();
    sim.click(Id::new(id))
        .unwrap_or_else(|e| panic!("{id}: {e:?}"));
    debug(&sim.into_messages().collect::<Vec<_>>())
}

#[test]
fn the_action_opens_the_window_and_reopening_keeps_the_fields() {
    let mut tools = Tools::new();
    assert!(tools.app().header_search_view().is_none());
    open(&mut tools);
    assert!(tools.shell().modal_layer_open());
    assert!(
        tools
            .sim_default()
            .find(Id::new(HEADER_SEARCH_BOX_ID))
            .is_ok()
    );
    send(
        &mut tools,
        HeaderSearchMessage::SetText(HeaderField::White, "smith".to_owned()),
    );
    open(&mut tools);
    assert_eq!(view(&tools).text(HeaderField::White), "smith");
}

#[test]
fn search_is_disabled_without_a_base_and_enabled_with_one() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(!view(&tools).can_start);
    let mut sim = tools.sim_default();
    drop(sim.click(Id::new(HEADER_SEARCH_START_ID)));
    assert!(!debug(&sim.into_messages().collect::<Vec<_>>()).contains("Start"));

    let mut tools = with_base();
    open(&mut tools);
    assert!(view(&tools).can_start);
    assert!(click_id(&tools, HEADER_SEARCH_START_ID).contains("Send(Start)"));
}

#[test]
fn a_search_runs_and_the_status_line_shows_the_counts() {
    let mut tools = with_base();
    open(&mut tools);
    send(
        &mut tools,
        HeaderSearchMessage::SetText(HeaderField::White, "Alfa".to_owned()),
    );
    send(&mut tools, HeaderSearchMessage::Start);
    let summary = view(&tools).summary.expect("the search ended");
    assert_eq!((summary.matched, summary.start_count), (3, 6));
    let text = summary_text(&I18n::new(Language::EnUs), &summary);
    assert!(text.starts_with("3 / 6"), "{text}");
    assert!(tools.sim_default().find(text.as_str()).is_ok());
}

#[test]
fn escape_closes_and_enter_searches() {
    let mut tools = with_base();
    open(&mut tools);
    tools.rig.key(KeyInput {
        key: Key::Named(NamedKey::Enter),
        modifiers: Modifiers::NONE,
    });
    assert!(view(&tools).summary.is_some(), "Enter searched");
    tools.named(NamedKey::Escape);
    assert!(tools.app().header_search_view().is_none());
    assert!(!tools.shell().modal_layer_open());
}

#[test]
fn stop_is_the_button_while_a_search_runs() {
    let mut tools = with_base();
    open(&mut tools);
    // The effect is not performed, so the search stays in flight.
    mychess_app::update(
        &mut tools.rig.rig.shell.app,
        mychess_app::Message::HeaderSearch(HeaderSearchMessage::Start),
    );
    assert!(tools.app().header_search().is_running());
    let mut sim = tools.sim_default();
    assert!(sim.find(Id::new(HEADER_SEARCH_START_ID)).is_err());
    sim.click(Id::new(HEADER_SEARCH_STOP_ID)).expect("stop");
    assert!(debug(&sim.into_messages().collect::<Vec<_>>()).contains("Send(Stop)"));
    // Esc stops first, it does not close.
    tools.named(NamedKey::Escape);
    assert!(tools.app().header_search().is_open());
}

#[test]
fn the_close_button_hides_the_window() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(click_id(&tools, HEADER_SEARCH_CLOSE_ID).contains("Send(Close)"));
    send(&mut tools, HeaderSearchMessage::Close);
    assert!(
        tools
            .sim_default()
            .find(Id::new(HEADER_SEARCH_BOX_ID))
            .is_err()
    );
}

#[test]
fn typing_in_a_field_sends_the_text_and_the_ids_are_stable() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert_eq!(field_id(HeaderField::White), "header-search-white");
    let mut sim = tools.sim_default();
    for id in ["white", "black", "event", "site", "round"] {
        assert!(sim.find(Id::from(format!("header-search-{id}"))).is_ok());
    }
    sim.click(Id::from(field_id(HeaderField::White)))
        .expect("the field");
    sim.typewrite("smith,j");
    let messages = debug(&sim.into_messages().collect::<Vec<_>>());
    assert!(messages.contains("SetText(White, \"s"), "{messages}");
}

#[test]
fn defaults_restore_the_fields_but_not_the_filter_operation() {
    let mut tools = Tools::new();
    open(&mut tools);
    send(
        &mut tools,
        HeaderSearchMessage::SetText(HeaderField::Event, "Open".to_owned()),
    );
    send(&mut tools, HeaderSearchMessage::SetOp(SearchOp::And));
    send(&mut tools, HeaderSearchMessage::ToggleFlags);
    assert!(click_id(&tools, HEADER_SEARCH_DEFAULTS_ID).contains("Send(Defaults)"));
    send(&mut tools, HeaderSearchMessage::Defaults);
    let v = view(&tools);
    assert_eq!(v.text(HeaderField::Event), "");
    assert_eq!(v.op, SearchOp::And);
    assert!(v.flags_open, "the section of flags stays as it is");
}

#[test]
fn the_flags_section_starts_closed_and_the_batch_buttons_need_it_open() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(!view(&tools).flags_open);
    assert!(tools.sim_default().find("Show flag options").is_ok());
    assert!(
        tools.sim_default().find("Both").is_err(),
        "no Yes/No/Both buttons while closed"
    );
    // The section is below the fold of the scrolling form: it cannot be
    // clicked headless, but the button is there.
    assert!(
        tools
            .sim_default()
            .find(Id::new(HEADER_SEARCH_FLAGS_TOGGLE_ID))
            .is_ok()
    );
    send(&mut tools, HeaderSearchMessage::ToggleFlags);
    assert!(view(&tools).flags_open);
    assert!(tools.sim_default().find("Hide flag options").is_ok());
    assert!(tools.sim_default().find("Both").is_ok());
    // The custom flags without a description say "Custom n".
    assert!(tools.sim_default().find("Custom 1").is_ok());
    assert!(tools.sim_default().find("Non-standard start").is_ok());
}

#[test]
fn the_batch_buttons_change_only_the_eighteen_flags() {
    let mut tools = Tools::new();
    open(&mut tools);
    send(
        &mut tools,
        HeaderSearchMessage::SetAllFlags(FlagChoice::Yes),
    );
    let v = view(&tools);
    let changed: Vec<HeaderFlag> = v
        .flags
        .iter()
        .filter(|f| f.choice == FlagChoice::Yes)
        .map(|f| f.flag)
        .collect();
    assert_eq!(changed.len(), 18);
    for flag in [
        HeaderFlag::Start,
        HeaderFlag::Promotion,
        HeaderFlag::UnderPromotion,
        HeaderFlag::Deleted,
    ] {
        assert!(!changed.contains(&flag), "{flag:?} is not in the batch");
    }
}

#[test]
fn year_to_today_asks_for_the_date() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(click_id(&tools, HEADER_SEARCH_YEAR_ID).contains("YearToToday"));
}

#[test]
fn choosing_an_eco_range_fills_only_the_two_fields() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(
        tools
            .sim_default()
            .find(Id::new(HEADER_SEARCH_ECO_PICK_ID))
            .is_ok()
    );
    let before = view(&tools).include_no_eco;
    send(&mut tools, HeaderSearchMessage::ApplyEcoPreset(1));
    let v = view(&tools);
    let preset = eco_presets().nth(1).expect("preset");
    assert_eq!(v.text(HeaderField::EcoMin), preset.min);
    assert_eq!(v.text(HeaderField::EcoMax), preset.max);
    assert_eq!(v.include_no_eco, before);
}

#[test]
fn the_game_number_shortcuts_fill_the_range() {
    let mut tools = Tools::new();
    open(&mut tools);
    send(
        &mut tools,
        HeaderSearchMessage::SetGameNumbers(GameNumberPreset::First(50)),
    );
    assert_eq!(view(&tools).text(HeaderField::GameNumberMax), "50");
    send(
        &mut tools,
        HeaderSearchMessage::SetGameNumbers(GameNumberPreset::Last(10)),
    );
    assert_eq!(view(&tools).text(HeaderField::GameNumberMin), "-10");
    send(
        &mut tools,
        HeaderSearchMessage::SetGameNumbers(GameNumberPreset::All),
    );
    assert_eq!(view(&tools).text(HeaderField::GameNumberMax), "-1");
}

#[test]
fn the_title_toggles_need_a_spelling_file() {
    let mut tools = with_base();
    open(&mut tools);
    assert!(!view(&tools).titles_enabled);
    let mut sim = tools.sim_default();
    drop(sim.click("GM"));
    assert!(!debug(&sim.into_messages().collect::<Vec<_>>()).contains("SetTitle"));
    tools.load_ssp();
    assert!(view(&tools).titles_enabled);
    let mut sim = tools.sim_default();
    sim.click("GM").expect("a toggle");
    assert!(debug(&sim.into_messages().collect::<Vec<_>>()).contains("SetTitle"));
}

#[test]
fn a_bad_date_shows_its_message_and_disables_search() {
    let mut tools = with_base();
    open(&mut tools);
    send(
        &mut tools,
        HeaderSearchMessage::SetText(HeaderField::DateMin, "20x0".to_owned()),
    );
    assert!(!view(&tools).can_start);
    assert!(
        tools
            .sim_default()
            .find("A date must look like 2024, 2024.05 or 2024.05.17.")
            .is_ok()
    );
}

#[test]
fn open_asks_for_a_file_and_the_name_is_kept() {
    let mut tools = Tools::new();
    open(&mut tools);
    assert!(click_id(&tools, HEADER_SEARCH_LOAD_ID).contains("PickFile"));
    tools
        .rig
        .msg(Message::HeaderUi(HeaderUiMessage::Name("mine".to_owned())));
    assert_eq!(tools.shell().ui.dialogs.header_search.name(), "mine");
    tools.rig.msg(Message::HeaderUi(HeaderUiMessage::SaveNamed));
    // No folder for the saved searches in the test: the notice says so.
    assert!(view(&tools).notice.is_some());
}

#[test]
fn the_search_menu_starts_with_general() {
    let tools = Tools::new();
    let shell = tools.shell();
    let specs = menu_specs(&shell.app, &shell.ui, ViewOptions::default());
    let menu = specs
        .iter()
        .find(|s| s.label_key == "menu-search")
        .expect("the Search menu");
    let first = menu.entries.first().expect("an entry");
    match first {
        MenuEntry::Item {
            label: Label::Key(key),
            shortcut,
            action,
            ..
        } => {
            assert_eq!(*key, "menu-search-header");
            assert!(shortcut.is_none(), "no default key (D4700)");
            assert!(action.is_some());
        }
        other => panic!("unexpected {other:?}"),
    }
}

// ---- texts ----

fn notices() -> Vec<HeaderSearchNotice> {
    vec![
        HeaderSearchNotice::InvalidForm,
        HeaderSearchNotice::NoDatabase,
        HeaderSearchNotice::EmptyDatabase,
        HeaderSearchNotice::Stale,
        HeaderSearchNotice::Interrupted,
        HeaderSearchNotice::Unreadable { count: 7 },
        HeaderSearchNotice::Failed,
        HeaderSearchNotice::NoSavedFolder,
        HeaderSearchNotice::Saved("mine".to_owned()),
        HeaderSearchNotice::InvalidSavedName,
        HeaderSearchNotice::SavedFailed,
        HeaderSearchNotice::Opened { warnings: 3 },
        HeaderSearchNotice::OpenFailed,
        HeaderSearchNotice::UnsupportedType,
    ]
}

#[test]
fn every_notice_has_a_text_in_both_languages_with_its_arguments() {
    for language in Language::ALL {
        let i18n = I18n::new(language);
        for notice in notices() {
            let key = notice.message_key();
            assert!(i18n.has(key), "{key} missing in {language:?}");
            let text = notice_text(&i18n, &notice);
            assert!(!text.is_empty() && text != key, "{key}: {text}");
            let must = match &notice {
                HeaderSearchNotice::Unreadable { .. } => "7",
                HeaderSearchNotice::Saved(_) => "mine",
                HeaderSearchNotice::Opened { .. } => "3",
                _ => "",
            };
            assert!(text.contains(must), "{key}: {text}");
        }
    }
}

#[test]
fn the_summary_line_uses_the_decimal_mark_of_the_language() {
    let summary = HeaderSummary {
        slot: SlotId::all().next().expect("a slot"),
        matched: 12,
        start_count: 345,
        elapsed: std::time::Duration::from_millis(1500),
        unreadable: 0,
    };
    let en = summary_text(&I18n::new(Language::EnUs), &summary);
    assert!(en.contains("12 / 345") && en.contains("1.50"), "{en}");
    let pt = summary_text(&I18n::new(Language::PtBr), &summary);
    assert!(pt.contains("12 / 345") && pt.contains("1,50"), "{pt}");
    let empty = HeaderSummary {
        matched: 0,
        ..summary
    };
    assert!(summary_text(&I18n::new(Language::EnUs), &empty).contains("empty"));
}

#[test]
fn the_flag_labels_reuse_the_maintenance_texts_and_the_custom_ones_are_numbered() {
    let mut tools = Tools::new();
    open(&mut tools);
    let v = view(&tools);
    for language in Language::ALL {
        let i18n = I18n::new(language);
        for flag in &v.flags {
            let text = flag_label(&i18n, flag);
            assert!(
                !text.is_empty() && !text.starts_with("maint-") && !text.starts_with("header-"),
                "{:?}: {text}",
                flag.flag
            );
        }
    }
    let en = I18n::new(Language::EnUs);
    let custom = v
        .flags
        .iter()
        .find(|f| f.flag == HeaderFlag::Custom3)
        .expect("flag");
    assert_eq!(flag_label(&en, custom), "Custom 3");
    let described = mychess_app::FlagView {
        label: Some("Mine (3)".to_owned()),
        ..custom.clone()
    };
    assert_eq!(flag_label(&en, &described), "Mine (3)");
}

#[test]
fn the_texts_of_the_window_exist_in_both_languages() {
    let mut keys: Vec<String> = vec![
        "menu-search-header".into(),
        "action-search-header".into(),
        "header-search-title".into(),
        "header-search-flag-start".into(),
        "header-search-flag-promotion".into(),
        "header-search-flag-under-promotion".into(),
        "header-search-bad-date".into(),
        "header-search-titles-need-spelling".into(),
        "header-search-open-title".into(),
        "header-search-open-filter".into(),
    ];
    for preset in eco_presets() {
        keys.push(format!("header-search-eco-{}", preset.name));
    }
    assert_eq!(eco_presets().count(), 59);
    for language in Language::ALL {
        let i18n = I18n::new(language);
        for key in &keys {
            assert!(i18n.has(key), "{key} missing in {language:?}");
        }
    }
}
