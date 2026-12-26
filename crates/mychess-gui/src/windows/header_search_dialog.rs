//! The header search window, "General search" of the Scid (spec M3-10, slice
//! c, D4740): players, Elo, titles, event, date, result, ECO, flags and the
//! operation on the filter.
//!
//! The application owns every field, even the text of the numbers and dates
//! (D4730, [`HeaderSearchView`]); this module only draws them and turns the
//! clicks into [`HeaderSearchMessage`]. What it keeps is the name typed for a
//! new saved search (D4741).

use std::path::PathBuf;

use iced::widget::{
    button, column, container, pick_list, progress_bar, row, scrollable, text, text_input, tooltip,
};
use iced::{Alignment, Element, Length};
use mychess_app::{
    FieldErrorKind, FlagChoice, GAME_NUMBER_SIZES, GameEndChoice, GameNumberPreset, HeaderField,
    HeaderResult, HeaderSearchMessage, HeaderSearchView, HeaderSide, HeaderTitle, SearchOp,
    eco_presets,
};

use crate::i18n::I18n;
use crate::shell::Message;
use crate::theme;
use crate::widgets::icon::{Icon, IconTone, icon};
use crate::widgets::modal::{Card, modal};
use crate::windows::annotate_dialog::{check, choice, group};
use crate::windows::header_dialog::Labeled;
use crate::windows::header_search_text::{
    eco_key, error_key, flag_label, is_failure, notice_text, summary_text, title_key,
};

/// Id of the box.
pub const HEADER_SEARCH_BOX_ID: &str = "header-search-box";
/// Id of the "Search" button.
pub const HEADER_SEARCH_START_ID: &str = "header-search-start";
/// Id of the "Stop" button.
pub const HEADER_SEARCH_STOP_ID: &str = "header-search-stop";
/// Id of the "Close" button.
pub const HEADER_SEARCH_CLOSE_ID: &str = "header-search-close";
/// Id of the "Defaults" button.
pub const HEADER_SEARCH_DEFAULTS_ID: &str = "header-search-defaults";
/// Id of the "Save" button.
pub const HEADER_SEARCH_SAVE_ID: &str = "header-search-save";
/// Id of the "Open..." button.
pub const HEADER_SEARCH_LOAD_ID: &str = "header-search-load";
/// Id of the button that opens and closes the section of flags.
pub const HEADER_SEARCH_FLAGS_TOGGLE_ID: &str = "header-search-flags-toggle";
/// Id of the field with the name of a new saved search.
pub const HEADER_SEARCH_NAME_ID: &str = "header-search-name";
/// Id of the "Year to today" button.
pub const HEADER_SEARCH_YEAR_ID: &str = "header-search-year-to-today";
/// Id of the list of ranges of ECO codes ("Choose...").
pub const HEADER_SEARCH_ECO_PICK_ID: &str = "header-search-eco-choose";

/// The id of the text field of `field` (`header-search-white`, ...).
pub fn field_id(field: HeaderField) -> String {
    format!("header-search-{}", field.id())
}

const CARD_WIDTH: f32 = 860.0;
const BODY_HEIGHT: f32 = 470.0;
const BODY_MIN_HEIGHT: f32 = 160.0;
/// What the card spends besides the form: title, status lines, buttons,
/// padding and gaps.
const CHROME_HEIGHT: f32 = 300.0;
const LABEL_WIDTH: f32 = 130.0;
const NAME_WIDTH: f32 = 230.0;
const NUMBER_WIDTH: f32 = 70.0;
const DATE_WIDTH: f32 = 110.0;
const CODE_WIDTH: f32 = 70.0;

/// The height of the scrolling form for a window `window_height` tall.
fn body_height(window_height: f32) -> f32 {
    (window_height - CHROME_HEIGHT).clamp(BODY_MIN_HEIGHT, BODY_HEIGHT)
}

/// An event of the window that is not just a message for the application.
#[derive(Debug, Clone, PartialEq)]
pub enum HeaderUiMessage {
    /// A message for the application.
    Send(HeaderSearchMessage),
    /// The name of a new saved search changed.
    Name(String),
    /// "Save": the search under the name typed.
    SaveNamed,
    /// "Open...": asks for the file.
    PickFile,
    /// The file dialog answered (`None`: cancelled).
    FilePicked(Option<PathBuf>),
}

/// The visual state of the window: the name typed to save.
#[derive(Debug, Default)]
pub struct HeaderSearchPanel {
    name: String,
}

impl HeaderSearchPanel {
    /// The name typed for a new saved search.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Replaces the name of the new saved search.
    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// The message of the application for "Close" and Esc outside a search.
pub fn close_message() -> mychess_app::Message {
    mychess_app::Message::HeaderSearch(HeaderSearchMessage::Close)
}

/// The message of the application for "Stop" and Esc during a search.
pub fn stop_message() -> mychess_app::Message {
    mychess_app::Message::HeaderSearch(HeaderSearchMessage::Stop)
}

/// The message of the application for "Search" and Enter.
pub fn start_message() -> mychess_app::Message {
    mychess_app::Message::HeaderSearch(HeaderSearchMessage::Start)
}

fn send(message: HeaderSearchMessage) -> Message {
    Message::HeaderUi(HeaderUiMessage::Send(message))
}

fn ui(message: HeaderUiMessage) -> Message {
    Message::HeaderUi(message)
}

fn start() -> Message {
    send(HeaderSearchMessage::Start)
}

// ---- small pieces ----

fn tip(body: Element<'_, Message>, tip: String) -> Element<'_, Message> {
    tooltip(body, text(tip).size(12), tooltip::Position::Top)
        .style(theme::tooltip_box)
        .into()
}

/// A button with an icon and a label.
fn command<'a>(
    glyph: Icon,
    label: String,
    primary: bool,
    message: Option<Message>,
) -> iced::widget::Button<'a, Message> {
    let tone = if message.is_none() {
        IconTone::Disabled
    } else if primary {
        IconTone::OnAccent
    } else {
        IconTone::Text
    };
    let body = row![icon(glyph, 14.0, tone), text(label).size(13)]
        .spacing(6)
        .align_y(Alignment::Center);
    button(body)
        .padding([4, 10])
        .style(if primary {
            button::primary
        } else {
            button::secondary
        })
        .on_press_maybe(message)
}

fn with_id<'a>(id: &'static str, body: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(body).id(id).into()
}

fn small<'a>(label: String, message: Message) -> iced::widget::Button<'a, Message> {
    button(text(label).size(12))
        .padding([3, 8])
        .style(button::secondary)
        .on_press(message)
}

fn labelled(label: String, body: Element<'_, Message>) -> Element<'_, Message> {
    row![text(label).size(13).width(Length::Fixed(LABEL_WIDTH)), body]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
}

fn dash<'a>() -> Element<'a, Message> {
    text("-").size(13).into()
}

fn section(title: String, body: Element<'_, Message>) -> Element<'_, Message> {
    column![text(title).size(13).style(theme::accent_text), body]
        .spacing(6)
        .into()
}

fn pick<'a, T: Clone + PartialEq + 'a>(
    options: Vec<Labeled<T>>,
    placeholder: String,
    width: f32,
    on: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    pick_list(
        options,
        None::<Labeled<T>>,
        move |l: Labeled<T>| on(l.value),
    )
    .placeholder(placeholder)
    .text_size(12)
    .padding(3)
    .width(Length::Fixed(width))
    .into()
}

/// A text field of the form. A field the search cannot use gets the border of
/// an error.
fn input<'a>(view: &HeaderSearchView, field: HeaderField, width: f32) -> Element<'a, Message> {
    let failing = view.error(field).is_some();
    text_input("", view.text(field))
        .id(field_id(field))
        .on_input(move |t| send(HeaderSearchMessage::SetText(field, t)))
        .on_submit(start())
        .size(13)
        .padding([3, 6])
        .width(Length::Fixed(width))
        .style(move |theme, status| {
            let mut style = text_input::default(theme, status);
            if failing {
                style.border.color = theme.extended_palette().danger.base.color;
            }
            style
        })
        .into()
}

fn range<'a>(
    view: &HeaderSearchView,
    min: HeaderField,
    max: HeaderField,
    width: f32,
) -> Element<'a, Message> {
    row![input(view, min, width), dash(), input(view, max, width)]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
}

/// The names the completion offers for `field`, as buttons under it.
fn suggestions<'a>(view: &HeaderSearchView, field: HeaderField) -> Element<'a, Message> {
    let Some(found) = view.suggestions.as_ref().filter(|s| s.field == field) else {
        return column![].into();
    };
    let mut names = column![].spacing(1);
    for (name, count) in &found.names {
        let label = format!("{name}  ({count})");
        names = names.push(
            button(text(label).size(12))
                .padding([1, 6])
                .style(button::text)
                .on_press(send(HeaderSearchMessage::AcceptSuggestion(
                    field,
                    name.clone(),
                ))),
        );
    }
    row![
        iced::widget::space::horizontal().width(Length::Fixed(LABEL_WIDTH + 6.0)),
        names
    ]
    .into()
}

fn name_row<'a>(
    view: &HeaderSearchView,
    field: HeaderField,
    label: String,
) -> Element<'a, Message> {
    column![
        labelled(label, input(view, field, NAME_WIDTH)),
        suggestions(view, field),
    ]
    .spacing(2)
    .into()
}

// ---- the groups of the form ----

fn players<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let side = |field: HeaderField, key: &str, min: HeaderField, max: HeaderField| {
        column![
            row![
                labelled(i18n.tr(key), input(view, field, NAME_WIDTH)),
                text(i18n.tr("header-search-elo")).size(13),
                range(view, min, max, NUMBER_WIDTH),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            suggestions(view, field),
        ]
        .spacing(2)
    };
    section(
        i18n.tr("header-search-players"),
        column![
            side(
                HeaderField::White,
                "header-search-white",
                HeaderField::WhiteEloMin,
                HeaderField::WhiteEloMax,
            ),
            side(
                HeaderField::Black,
                "header-search-black",
                HeaderField::BlackEloMin,
                HeaderField::BlackEloMax,
            ),
            row![
                check(
                    i18n.tr("header-search-ignore-colors"),
                    view.ignore_colors,
                    true,
                    |v| send(HeaderSearchMessage::SetIgnoreColors(v)),
                ),
                text(i18n.tr("header-search-elo-diff")).size(13),
                range(
                    view,
                    HeaderField::DiffMin,
                    HeaderField::DiffMax,
                    NUMBER_WIDTH
                ),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(6)
        .into(),
    )
}

fn titles<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let line = |white: bool, key: &str, on: [bool; 8]| {
        let toggles = HeaderTitle::ALL
            .iter()
            .zip(on)
            .map(|(title, now)| {
                check(
                    i18n.tr(title_key(*title)),
                    now,
                    view.titles_enabled,
                    move |v| {
                        send(HeaderSearchMessage::SetTitle {
                            white,
                            title: *title,
                            on: v,
                        })
                    },
                )
            })
            .collect::<Vec<_>>();
        labelled(i18n.tr(key), group(toggles))
    };
    let body = column![
        line(true, "header-search-titles-white", view.white_titles),
        line(false, "header-search-titles-black", view.black_titles),
    ]
    .spacing(4)
    .into();
    if view.titles_enabled {
        body
    } else {
        tip(body, i18n.tr("header-search-titles-need-spelling"))
    }
}

fn event_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    column![
        name_row(view, HeaderField::Event, i18n.tr("header-search-event")),
        name_row(view, HeaderField::Site, i18n.tr("header-search-site")),
        name_row(view, HeaderField::Round, i18n.tr("header-search-round")),
    ]
    .spacing(4)
    .into()
}

fn date_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let dates = row![
        input(view, HeaderField::DateMin, DATE_WIDTH),
        dash(),
        input(view, HeaderField::DateMax, DATE_WIDTH),
        with_id(
            HEADER_SEARCH_YEAR_ID,
            small(
                i18n.tr("header-search-year-to-today"),
                send(HeaderSearchMessage::YearToToday),
            ),
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let mut block = column![labelled(i18n.tr("header-search-date"), dates.into())].spacing(2);
    let bad =
        view.error(HeaderField::DateMin).is_some() || view.error(HeaderField::DateMax).is_some();
    if bad {
        block = block.push(
            text(i18n.tr("header-search-bad-date"))
                .size(12)
                .style(text::danger),
        );
    } else if let (Some(min), Some(max)) = (&view.date_min_effective, &view.date_max_effective) {
        block = block.push(
            text(format!("{min} - {max}"))
                .size(12)
                .style(theme::muted_text),
        );
    }
    block.into()
}

fn result_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let one = |result: HeaderResult, key: &str| {
        check(i18n.tr(key), view.result(result), true, move |v| {
            send(HeaderSearchMessage::SetResult(result, v))
        })
    };
    column![
        labelled(
            i18n.tr("header-search-result-label"),
            group(vec![
                one(HeaderResult::WhiteWins, "header-search-res-white"),
                one(HeaderResult::Draw, "header-search-res-draw"),
                one(HeaderResult::BlackWins, "header-search-res-black"),
                one(HeaderResult::Unknown, "header-search-res-none"),
            ]),
        ),
        labelled(
            i18n.tr("header-search-length"),
            range(
                view,
                HeaderField::LengthMin,
                HeaderField::LengthMax,
                NUMBER_WIDTH
            ),
        ),
    ]
    .spacing(6)
    .into()
}

fn eco_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let options: Vec<Labeled<usize>> = eco_presets()
        .enumerate()
        .map(|(index, preset)| Labeled {
            value: index,
            label: format!(
                "{}-{}  {}",
                preset.min,
                preset.max,
                i18n.tr(&eco_key(preset.name))
            ),
        })
        .collect();
    let eco = row![
        range(view, HeaderField::EcoMin, HeaderField::EcoMax, CODE_WIDTH),
        with_id(
            HEADER_SEARCH_ECO_PICK_ID,
            pick(options, i18n.tr("header-search-eco-choose"), 150.0, |i| {
                send(HeaderSearchMessage::ApplyEcoPreset(i))
            }),
        ),
        check(
            i18n.tr("header-search-no-eco"),
            view.include_no_eco,
            true,
            |v| send(HeaderSearchMessage::SetIncludeNoEco(v)),
        ),
    ]
    .spacing(10)
    .align_y(Alignment::Center);
    let end = |side: HeaderSide, key: &str, on: bool| {
        check(i18n.tr(key), on, true, move |v| {
            send(HeaderSearchMessage::SetEndSide(side, v))
        })
    };
    let kind = |value: GameEndChoice, key: &str| {
        choice(i18n.tr(key), value, view.game_end, true, |v| {
            send(HeaderSearchMessage::SetGameEnd(v))
        })
    };
    column![
        labelled(i18n.tr("header-search-eco"), eco.into()),
        labelled(
            i18n.tr("header-search-end-side"),
            group(vec![
                end(HeaderSide::White, "header-search-end-white", view.end_white),
                end(HeaderSide::Black, "header-search-end-black", view.end_black),
            ]),
        ),
        labelled(
            i18n.tr("header-search-game-end"),
            group(vec![
                kind(GameEndChoice::Any, "header-search-end-any"),
                kind(GameEndChoice::Checkmate, "header-search-end-mate"),
                kind(GameEndChoice::Stalemate, "header-search-end-stalemate"),
            ]),
        ),
    ]
    .spacing(6)
    .into()
}

fn size_options(first: bool) -> Vec<Labeled<GameNumberPreset>> {
    GAME_NUMBER_SIZES
        .iter()
        .map(|n| Labeled {
            value: if first {
                GameNumberPreset::First(*n)
            } else {
                GameNumberPreset::Last(*n)
            },
            label: n.to_string(),
        })
        .collect()
}

fn extras_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let numbers = row![
        range(
            view,
            HeaderField::GameNumberMin,
            HeaderField::GameNumberMax,
            NUMBER_WIDTH
        ),
        small(
            i18n.tr("header-search-numbers-all"),
            send(HeaderSearchMessage::SetGameNumbers(GameNumberPreset::All)),
        ),
        pick(
            size_options(true),
            i18n.tr("header-search-numbers-first"),
            100.0,
            |p| send(HeaderSearchMessage::SetGameNumbers(p)),
        ),
        pick(
            size_options(false),
            i18n.tr("header-search-numbers-last"),
            100.0,
            |p| send(HeaderSearchMessage::SetGameNumbers(p)),
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let comments = group(vec![
        check(
            i18n.tr("header-search-pre-comment"),
            view.pre_comment,
            true,
            |v| send(HeaderSearchMessage::SetPreComment(v)),
        ),
        check(
            i18n.tr("header-search-post-comment"),
            view.post_comment,
            true,
            |v| send(HeaderSearchMessage::SetPostComment(v)),
        ),
    ]);
    let tag = row![
        input(view, HeaderField::ExtraTag, 120.0),
        text("=").size(13),
        input(view, HeaderField::ExtraTagValue, 160.0),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    let pgn = row![
        input(view, HeaderField::Pgn1, 150.0),
        input(view, HeaderField::Pgn2, 150.0),
        input(view, HeaderField::Pgn3, 150.0),
        check(
            i18n.tr("header-search-ignore-case"),
            view.ignore_case,
            true,
            |v| send(HeaderSearchMessage::SetIgnoreCase(v)),
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    column![
        labelled(i18n.tr("header-search-game-number"), numbers.into()),
        labelled(i18n.tr("header-search-comments"), comments),
        labelled(i18n.tr("header-search-extra-tag"), tag.into()),
        labelled(i18n.tr("header-search-pgn"), pgn.into()),
    ]
    .spacing(6)
    .into()
}

// ---- the flags ----

fn flag_row<'a>(flag: &mychess_app::FlagView, i18n: &I18n) -> Element<'a, Message> {
    let id = flag.flag;
    let one = |label: String, value: FlagChoice| {
        choice(label, value, flag.choice, true, move |v| {
            send(HeaderSearchMessage::SetFlag(id, v))
        })
    };
    row![
        text(flag_label(i18n, flag))
            .size(13)
            .width(Length::Fixed(150.0)),
        one(i18n.tr("header-search-flag-yes"), FlagChoice::Yes),
        one(i18n.tr("header-search-flag-no"), FlagChoice::No),
        one(i18n.tr("header-search-flag-both"), FlagChoice::Both),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

fn flags_block<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let label = i18n.tr(if view.flags_open {
        "header-search-flags-hide"
    } else {
        "header-search-flags-show"
    });
    let toggle = with_id(
        HEADER_SEARCH_FLAGS_TOGGLE_ID,
        button(text(label).size(13))
            .padding([3, 8])
            .style(button::secondary)
            .on_press(send(HeaderSearchMessage::ToggleFlags)),
    );
    let mut head = row![toggle].spacing(10).align_y(Alignment::Center);
    if !view.flags_open {
        return head.into();
    }
    for (key, value) in [
        ("header-search-flag-yes", FlagChoice::Yes),
        ("header-search-flag-no", FlagChoice::No),
        ("header-search-flag-both", FlagChoice::Both),
    ] {
        head = head.push(small(
            i18n.tr(key),
            send(HeaderSearchMessage::SetAllFlags(value)),
        ));
    }
    let half = view.flags.len().div_ceil(2);
    let mut left = column![].spacing(3);
    let mut right = column![].spacing(3);
    for (index, flag) in view.flags.iter().enumerate() {
        let line = flag_row(flag, i18n);
        if index < half {
            left = left.push(line);
        } else {
            right = right.push(line);
        }
    }
    column![head, row![left, right].spacing(20)]
        .spacing(8)
        .into()
}

fn op_row<'a>(current: SearchOp, i18n: &I18n) -> Element<'a, Message> {
    let op = |value: SearchOp, key: &str| {
        choice(i18n.tr(key), value, current, true, |v| {
            send(HeaderSearchMessage::SetOp(v))
        })
    };
    labelled(
        i18n.tr("header-search-op"),
        group(vec![
            op(SearchOp::Reset, "header-search-op-reset"),
            op(SearchOp::And, "header-search-op-and"),
            op(SearchOp::Or, "header-search-op-or"),
        ]),
    )
}

// ---- the window ----

fn ratio(done: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    // A fraction to draw: the precision of an f32 is plenty.
    #[allow(clippy::cast_precision_loss)]
    let ratio = (done as f32 / total as f32).clamp(0.0, 1.0);
    ratio
}

fn status_lines<'a>(view: &HeaderSearchView, i18n: &I18n) -> Element<'a, Message> {
    let mut lines = column![].spacing(2);
    if let Some((done, total)) = view.running {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("done", i64::try_from(done).unwrap_or(i64::MAX));
        args.set("total", i64::try_from(total).unwrap_or(i64::MAX));
        lines = lines.push(
            row![
                progress_bar(0.0..=1.0, ratio(done, total)).girth(8.0),
                text(i18n.tr_args("header-search-progress", &args)).size(12),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }
    let mut shown: Vec<FieldErrorKind> = Vec::new();
    for (_, kind) in &view.errors {
        // The dates have their own line under the field.
        if *kind != FieldErrorKind::BadDate && !shown.contains(kind) {
            shown.push(*kind);
            lines = lines.push(text(i18n.tr(error_key(*kind))).size(12).style(text::danger));
        }
    }
    if let Some(notice) = &view.notice {
        let line = text(notice_text(i18n, notice)).size(13);
        lines = lines.push(if is_failure(notice) {
            line.style(text::danger)
        } else {
            line
        });
    }
    if let Some(summary) = &view.summary {
        lines = lines.push(
            text(summary_text(i18n, summary))
                .size(13)
                .style(theme::muted_text),
        );
    }
    lines.into()
}

fn tools_row<'a>(
    panel: &HeaderSearchPanel,
    view: &HeaderSearchView,
    i18n: &I18n,
) -> Element<'a, Message> {
    let can_save = view.saved_dir.is_some() && !panel.name().trim().is_empty();
    let name = text_input(&i18n.tr("header-search-name"), panel.name())
        .id(HEADER_SEARCH_NAME_ID)
        .on_input(|t| ui(HeaderUiMessage::Name(t)))
        .on_submit(ui(HeaderUiMessage::SaveNamed))
        .size(13)
        .padding([3, 6])
        .width(Length::Fixed(150.0));
    row![
        with_id(
            HEADER_SEARCH_DEFAULTS_ID,
            command(
                Icon::ResetFilter,
                i18n.tr("header-search-defaults"),
                false,
                Some(send(HeaderSearchMessage::Defaults)),
            ),
        ),
        name,
        with_id(
            HEADER_SEARCH_SAVE_ID,
            command(
                Icon::Save,
                i18n.tr("header-search-save"),
                false,
                can_save.then(|| ui(HeaderUiMessage::SaveNamed)),
            ),
        ),
        with_id(
            HEADER_SEARCH_LOAD_ID,
            command(
                Icon::FolderOpen,
                i18n.tr("header-search-load"),
                false,
                Some(ui(HeaderUiMessage::PickFile)),
            ),
        ),
        // The integrated manual is M9-5 (D4759): the button waits for it.
        tip(
            command(Icon::Info, i18n.tr("header-search-help"), false, None).into(),
            i18n.tr("header-search-help-tip"),
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// The window.
pub fn view<'a>(
    panel: &HeaderSearchPanel,
    view: &HeaderSearchView,
    i18n: &I18n,
    window_height: f32,
) -> Element<'a, Message> {
    let form = column![
        players(view, i18n),
        titles(view, i18n),
        section(i18n.tr("header-search-game"), event_block(view, i18n)),
        date_block(view, i18n),
        result_block(view, i18n),
        eco_block(view, i18n),
        extras_block(view, i18n),
        flags_block(view, i18n),
        op_row(view.op, i18n),
    ]
    .spacing(12)
    .padding([0, 12]);
    let body = column![
        scrollable(form).height(Length::Fixed(body_height(window_height))),
        status_lines(view, i18n),
        tools_row(panel, view, i18n),
    ]
    .spacing(8);
    let running = view.running.is_some();
    let action = if running {
        with_id(
            HEADER_SEARCH_STOP_ID,
            command(
                Icon::Pause,
                i18n.tr("header-search-stop"),
                true,
                Some(send(HeaderSearchMessage::Stop)),
            ),
        )
    } else {
        with_id(
            HEADER_SEARCH_START_ID,
            command(
                Icon::Search,
                i18n.tr("header-search-start"),
                true,
                view.can_start.then(start),
            ),
        )
    };
    modal(Card {
        id: HEADER_SEARCH_BOX_ID,
        title: i18n.tr("header-search-title"),
        body: body.into(),
        buttons: vec![
            with_id(
                HEADER_SEARCH_CLOSE_ID,
                command(
                    Icon::Close,
                    i18n.tr("header-search-close"),
                    false,
                    Some(send(HeaderSearchMessage::Close)),
                ),
            ),
            action,
        ],
        width: CARD_WIDTH,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_shrinks_with_a_low_window_and_stays_readable() {
        assert!((body_height(1200.0) - BODY_HEIGHT).abs() < f32::EPSILON);
        assert!((body_height(600.0) - 300.0).abs() < f32::EPSILON);
        assert!((body_height(100.0) - BODY_MIN_HEIGHT).abs() < f32::EPSILON);
    }

    #[test]
    fn the_id_of_a_field_follows_the_stable_pattern() {
        assert_eq!(field_id(HeaderField::White), "header-search-white");
        assert_eq!(field_id(HeaderField::DateMin), "header-search-date-min");
    }

    #[test]
    fn the_panel_keeps_only_the_name() {
        let mut panel = HeaderSearchPanel::default();
        panel.set_name("x".to_owned());
        assert_eq!(panel.name(), "x");
    }

    #[test]
    fn the_ratio_is_bounded() {
        assert!((ratio(0, 0)).abs() < f32::EPSILON);
        assert!((ratio(5, 10) - 0.5).abs() < f32::EPSILON);
        assert!((ratio(20, 10) - 1.0).abs() < f32::EPSILON);
    }
}
