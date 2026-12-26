//! The windows that create and edit an Arena tournament of Lichess (spec
//! m8-13, phase d, D3940-D3952).
//!
//! The form offers only the values the server takes (the lists come from
//! `mychess_app::online`), so a number typed by hand never reaches Lichess.
//! Nothing here reads a clock: the preview and the absolute start use
//! [`ArenaUi::now_ms`], taken when the message arrived (D3943). The problems
//! shown are the ones the application found, local or sent by the server,
//! each next to its own field (D3941, D3950).

use iced::widget::{button, checkbox, column, pick_list, row, scrollable, text, text_input};
use iced::{Element, Length};
use mychess_app::AppState;
use mychess_app::online::{
    ARENA_ACCOUNT_AGES, ARENA_CLOCK_SECS, ARENA_DURATIONS, ARENA_INCREMENTS, ARENA_MAX_RATINGS,
    ARENA_MIN_RATINGS, ARENA_RATED_GAMES, ARENA_WAITS, ArenaField, ArenaFormIssue, ArenaStage,
    DraftStart,
};

use super::arena_ui::{
    ARENA_NAME_FIELD_ID, ARENA_PRESETS, ARENA_START_FIELD_ID, ArenaFormMessage, ArenaUi,
    ArenaUiMessage,
};
use super::panel_kit::Choice;
use crate::i18n::I18n;
use crate::shell::Message;
use crate::theme;
use crate::widgets::modal::{Card, modal};
use crate::windows::online_ui::Secret;

/// Id of the creation form.
pub const ARENA_CREATE_BOX_ID: &str = "arena-create-box";
/// Id of the box of the tournament just created.
pub const ARENA_CREATED_BOX_ID: &str = "arena-created-box";

/// Width of the form, in logical pixels.
const FORM_WIDTH: f32 = 560.0;
/// Height the fields may take before the form scrolls.
const FORM_HEIGHT: f32 = 460.0;
/// Width of the lists of values.
const PICK_WIDTH: f32 = 150.0;
/// Size of the text of a label.
const LABEL_SIZE: f32 = 13.0;

fn send(message: ArenaUiMessage) -> Message {
    Message::Arena(message)
}

fn form(message: ArenaFormMessage) -> Message {
    send(ArenaUiMessage::Form(message))
}

/// `10 min`, `45 s` or "no clock": a clock the server takes.
fn clock_label(i18n: &I18n, secs: u32) -> String {
    if secs == 0 {
        return i18n.tr("arena-clock-none");
    }
    // The argument of each message is set right here, by its literal name:
    // that is what lets `m2_4_i18n` check the calls against the `.ftl` files.
    let mut args = fluent_bundle::FluentArgs::new();
    if secs >= 60 && secs.is_multiple_of(60) {
        args.set("mins", i64::from(secs / 60));
        return i18n.tr_args("arena-clock-mins", &args);
    }
    args.set("secs", i64::from(secs));
    i18n.tr_args("arena-clock-secs", &args)
}

fn label<'a>(content: String) -> Element<'a, Message> {
    text(content).size(LABEL_SIZE).into()
}

fn hint<'a>(content: String) -> Element<'a, Message> {
    text(content).size(12).style(theme::muted_text).into()
}

fn problem<'a>(content: String) -> Element<'a, Message> {
    text(content).size(12).style(text::danger).into()
}

fn pick<'a, T: Clone + PartialEq + 'a>(
    options: Vec<Choice<T>>,
    current: Choice<T>,
    enabled: bool,
    on: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    if !enabled {
        // A field the tournament no longer lets be changed is shown as
        // text: a list that cannot be chosen from only looks broken.
        return label(current.label);
    }
    pick_list(options, Some(current), move |c: Choice<T>| on(c.value))
        .text_size(12)
        .padding(3)
        .width(Length::Fixed(PICK_WIDTH))
        .into()
}

/// A list of numbers with the label each one shows.
fn choices<T: Copy, I: IntoIterator<Item = T>>(
    values: I,
    show: impl Fn(T) -> String,
) -> Vec<Choice<T>> {
    values
        .into_iter()
        .map(|value| Choice {
            value,
            label: show(value),
        })
        .collect()
}

/// A list of optional numbers, "Any" first (an entry condition that is off).
fn optional_choices(
    i18n: &I18n,
    values: &[u16],
    show: impl Fn(u16) -> String,
) -> Vec<Choice<Option<u16>>> {
    let mut out = vec![Choice {
        value: None,
        label: i18n.tr("arena-create-any"),
    }];
    out.extend(values.iter().map(|value| Choice {
        value: Some(*value),
        label: show(*value),
    }));
    out
}

fn optional_current(
    i18n: &I18n,
    value: Option<u16>,
    show: impl Fn(u16) -> String,
) -> Choice<Option<u16>> {
    Choice {
        value,
        label: value.map_or_else(|| i18n.tr("arena-create-any"), show),
    }
}

/// The text of a problem of the form: the Fluent key of a local one, the
/// message of the server as it came (D3907).
fn issue_text(i18n: &I18n, issue: &ArenaFormIssue) -> String {
    if let Some(message) = issue.server_message() {
        return message.to_owned();
    }
    let Some(key) = issue.message_key() else {
        return String::new();
    };
    match issue.line() {
        Some(line) => {
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("line", i64::try_from(line).unwrap_or(0));
            i18n.tr_args(key, &args)
        }
        None => i18n.tr(key),
    }
}

/// Every problem of a field, local and from the server.
fn problems_of<'a>(
    i18n: &I18n,
    issues: &[ArenaFormIssue],
    field: ArenaField,
) -> Vec<Element<'a, Message>> {
    issues
        .iter()
        .filter(|issue| issue.field() == field)
        .map(|issue| problem(issue_text(i18n, issue)))
        .collect()
}

/// What the tournament being edited no longer lets be changed (spec 2.3): a
/// clock, an increment and a variant are frozen once somebody joined, and
/// the start once it began.
#[derive(Debug, Clone, Copy, Default)]
struct Locks {
    pace: bool,
    start: bool,
}

impl Locks {
    fn of(app: &AppState, editing: bool) -> Locks {
        if !editing {
            return Locks::default();
        }
        let Some(view) = app.arena().view() else {
            return Locks::default();
        };
        let started = matches!(
            view.header.stage,
            ArenaStage::Running | ArenaStage::Finished
        );
        Locks {
            pace: started || view.header.nb_players > 0,
            start: started,
        }
    }
}

/// Why the form cannot be sent at all: no connection or a token without the
/// tournament scope (spec 3.1).
fn blocked(app: &AppState) -> Option<&'static str> {
    if !app.online.phase.is_connected() {
        return Some("arena-create-needs-connection");
    }
    if super::arena_ui::needs_reauthorization(app) {
        return Some("arena-create-needs-scope");
    }
    None
}

/// The name of the tournament.
fn name_block<'a>(ui: &ArenaUi, i18n: &I18n, issues: &[ArenaFormIssue]) -> Element<'a, Message> {
    let mut block = column![
        label(i18n.tr("arena-create-name")),
        text_input(&i18n.tr("arena-create-name-hint"), &ui.draft.name)
            .id(ARENA_NAME_FIELD_ID)
            .on_input(|t| form(ArenaFormMessage::Name(t)))
            .size(13)
            .padding(5),
    ]
    .spacing(4);
    for line in problems_of(i18n, issues, ArenaField::Name) {
        block = block.push(line);
    }
    block.into()
}

/// Clock, increment, the presets and the verdict of the pace (D3942).
fn pace_block<'a>(
    ui: &ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
    locks: Locks,
) -> Element<'a, Message> {
    let draft = &ui.draft;
    let increment_label = |secs: u8| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("secs", i64::from(secs));
        i18n.tr_args("arena-increment-value", &args)
    };
    let mut block = column![
        row![
            column![
                label(i18n.tr("arena-create-clock")),
                pick(
                    choices(ARENA_CLOCK_SECS.map(u32::from), |secs| clock_label(
                        i18n, secs
                    )),
                    Choice {
                        value: draft.clock_secs,
                        label: clock_label(i18n, draft.clock_secs),
                    },
                    !locks.pace,
                    |secs| form(ArenaFormMessage::Clock(secs)),
                ),
            ]
            .spacing(4),
            column![
                label(i18n.tr("arena-create-increment")),
                pick(
                    choices(ARENA_INCREMENTS, increment_label),
                    Choice {
                        value: draft.increment_secs,
                        label: increment_label(draft.increment_secs),
                    },
                    !locks.pace,
                    |secs| form(ArenaFormMessage::Increment(secs)),
                ),
            ]
            .spacing(4),
        ]
        .spacing(12),
    ]
    .spacing(6);
    if locks.pace {
        block = block.push(hint(i18n.tr("arena-create-locked")));
    } else {
        let mut presets = row![label(i18n.tr("arena-create-preset"))].spacing(6);
        for (secs, increment) in ARENA_PRESETS {
            presets = presets.push(
                button(text(format!("{}+{increment}", secs / 60)).size(12))
                    .style(button::secondary)
                    .padding([2, 6])
                    .on_press(form(ArenaFormMessage::Preset(secs, increment))),
            );
        }
        block = block.push(presets.wrap());
    }
    block = block.push(if draft.board_compatible() {
        hint(i18n.tr("arena-create-playable"))
    } else {
        problem(i18n.tr("arena-create-not-playable"))
    });
    for field in [ArenaField::Clock, ArenaField::Increment] {
        for line in problems_of(i18n, issues, field) {
            block = block.push(line);
        }
    }
    block.into()
}

/// How long the tournament lasts.
fn duration_block<'a>(
    ui: &ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
) -> Element<'a, Message> {
    let minutes_label = |minutes: u16| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("minutes", i64::from(minutes));
        i18n.tr_args("arena-create-minutes-value", &args)
    };
    let mut block = column![
        label(i18n.tr("arena-create-minutes")),
        pick(
            choices(ARENA_DURATIONS, minutes_label),
            Choice {
                value: ui.draft.minutes,
                label: minutes_label(ui.draft.minutes),
            },
            true,
            |minutes| form(ArenaFormMessage::Minutes(minutes)),
        ),
    ]
    .spacing(4);
    for line in problems_of(i18n, issues, ArenaField::Minutes) {
        block = block.push(line);
    }
    block.into()
}

/// When it starts, and the preview of the start, the end and the games
/// (D3942, D3943).
fn start_block<'a>(
    ui: &'a ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
    locks: Locks,
) -> Element<'a, Message> {
    let draft = &ui.draft;
    let minutes_label = |minutes: u16| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("minutes", i64::from(minutes));
        i18n.tr_args("arena-create-minutes-value", &args)
    };
    let absolute = matches!(draft.start, DraftStart::At { .. });
    let mut block = column![
        label(i18n.tr("arena-create-start")),
        checkbox(absolute)
            .label(i18n.tr("arena-create-start-at"))
            .size(14)
            .text_size(13)
            .on_toggle_maybe((!locks.start).then_some(|on| form(ArenaFormMessage::StartAt(on)))),
    ]
    .spacing(4);
    block = block.push(match &draft.start {
        DraftStart::In { minutes } => pick(
            choices(ARENA_WAITS, |m| minutes_label(u16::from(m))),
            Choice {
                value: *minutes,
                label: minutes_label(u16::from(*minutes)),
            },
            !locks.start,
            |minutes| form(ArenaFormMessage::Wait(minutes)),
        ),
        DraftStart::At { text: typed } => text_input(&i18n.tr("arena-create-start-field"), typed)
            .id(ARENA_START_FIELD_ID)
            .on_input_maybe((!locks.start).then_some(|t| form(ArenaFormMessage::StartText(t))))
            .size(13)
            .padding(5)
            .width(Length::Fixed(200.0))
            .into(),
    });
    if locks.start {
        block = block.push(hint(i18n.tr("arena-create-locked")));
    }
    for line in problems_of(i18n, issues, ArenaField::Start) {
        block = block.push(line);
    }
    if let Some(preview) = draft.preview(ui.now_ms) {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("start", preview.start_utc);
        args.set("end", preview.end_utc);
        args.set("games", i64::from(preview.games));
        block = block.push(label(i18n.tr_args("arena-create-preview", &args)));
        block = block.push(hint(i18n.tr("arena-create-preview-approx")));
    }
    block.into()
}

/// Variant, rating, berserk, streaks and chat.
fn flags_block<'a>(
    ui: &ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
    locks: Locks,
) -> Element<'a, Message> {
    let draft = &ui.draft;
    let variant_label = |chess960: bool| {
        i18n.tr(if chess960 {
            "arena-create-variant-chess960"
        } else {
            "arena-create-variant-standard"
        })
    };
    let mut block = column![
        row![
            column![
                label(i18n.tr("arena-create-variant")),
                pick(
                    choices([false, true], variant_label),
                    Choice {
                        value: draft.chess960,
                        label: variant_label(draft.chess960),
                    },
                    !locks.pace,
                    |on| form(ArenaFormMessage::Chess960(on)),
                ),
            ]
            .spacing(4),
            checkbox(draft.rated)
                .label(i18n.tr("arena-create-rated"))
                .size(14)
                .text_size(13)
                .on_toggle(|on| form(ArenaFormMessage::Rated(on))),
        ]
        .spacing(12),
        checkbox(draft.berserkable)
            .label(i18n.tr("arena-create-berserkable"))
            .size(14)
            .text_size(13)
            .on_toggle(|on| form(ArenaFormMessage::Berserkable(on))),
        checkbox(draft.streakable)
            .label(i18n.tr("arena-create-streakable"))
            .size(14)
            .text_size(13)
            .on_toggle(|on| form(ArenaFormMessage::Streakable(on))),
        checkbox(draft.has_chat)
            .label(i18n.tr("arena-create-chat"))
            .size(14)
            .text_size(13)
            .on_toggle(|on| form(ArenaFormMessage::Chat(on))),
    ]
    .spacing(6);
    if draft.berserkable && !berserk_effective(draft.clock_secs, draft.increment_secs) {
        block = block.push(hint(i18n.tr("arena-create-berserk-off")));
    }
    for line in problems_of(i18n, issues, ArenaField::Rated) {
        block = block.push(line);
    }
    block.into()
}

/// The description and the password (D3945, D3952).
fn text_blocks<'a>(
    ui: &'a ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
) -> Element<'a, Message> {
    let mut block = column![
        label(i18n.tr("arena-create-description")),
        text_input("", &ui.draft.description)
            .on_input(|t| form(ArenaFormMessage::Description(t)))
            .size(13)
            .padding(5),
    ]
    .spacing(4);
    for line in problems_of(i18n, issues, ArenaField::Description) {
        block = block.push(line);
    }
    block = block.push(label(i18n.tr("arena-create-password")));
    block = block.push(
        text_input("", ui.create_code.expose())
            .secure(true)
            .on_input(|t| form(ArenaFormMessage::Password(Secret::new(t))))
            .size(13)
            .padding(5)
            .width(Length::Fixed(220.0)),
    );
    block = block.push(hint(i18n.tr("arena-create-password-note")));
    for line in problems_of(i18n, issues, ArenaField::Password) {
        block = block.push(line);
    }
    block.into()
}

/// The entry conditions, folded under "Advanced" (spec 3.10(2)).
fn conditions_block<'a>(
    ui: &'a ArenaUi,
    i18n: &I18n,
    issues: &[ArenaFormIssue],
) -> Element<'a, Message> {
    let draft = &ui.draft;
    let mut block = column![
        checkbox(ui.advanced)
            .label(i18n.tr("arena-create-advanced"))
            .size(14)
            .text_size(13)
            .on_toggle(|on| form(ArenaFormMessage::Advanced(on))),
    ]
    .spacing(6);
    if !ui.advanced {
        return block.into();
    }
    let rating = |r: u16| r.to_string();
    let games = |n: u16| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("games", i64::from(n));
        i18n.tr_args("arena-create-games-value", &args)
    };
    let days = |n: u16| {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("days", i64::from(n));
        i18n.tr_args("arena-create-age-value", &args)
    };
    block = block.push(
        row![
            column![
                label(i18n.tr("arena-create-min-rating")),
                pick(
                    optional_choices(i18n, &ARENA_MIN_RATINGS, rating),
                    optional_current(i18n, draft.min_rating, rating),
                    true,
                    |r| form(ArenaFormMessage::MinRating(r)),
                ),
            ]
            .spacing(4),
            column![
                label(i18n.tr("arena-create-max-rating")),
                pick(
                    optional_choices(i18n, &ARENA_MAX_RATINGS, rating),
                    optional_current(i18n, draft.max_rating, rating),
                    true,
                    |r| form(ArenaFormMessage::MaxRating(r)),
                ),
            ]
            .spacing(4),
        ]
        .spacing(12),
    );
    block = block.push(
        row![
            column![
                label(i18n.tr("arena-create-min-rated-games")),
                pick(
                    optional_choices(i18n, &ARENA_RATED_GAMES, games),
                    optional_current(i18n, draft.min_rated_games, games),
                    true,
                    |n| form(ArenaFormMessage::MinRatedGames(n)),
                ),
            ]
            .spacing(4),
            column![
                label(i18n.tr("arena-create-account-age")),
                pick(
                    optional_choices(i18n, &ARENA_ACCOUNT_AGES, days),
                    optional_current(i18n, draft.account_age_days, days),
                    true,
                    |n| form(ArenaFormMessage::AccountAge(n)),
                ),
            ]
            .spacing(4),
        ]
        .spacing(12),
    );
    block = block.push(label(i18n.tr("arena-create-allow-list")));
    block = block.push(
        text_input("", &draft.allow_list)
            .on_input(|t| form(ArenaFormMessage::AllowList(t)))
            .size(13)
            .padding(5),
    );
    block = block.push(hint(i18n.tr("arena-create-allow-hint")));
    for field in [
        ArenaField::MinRating,
        ArenaField::MaxRating,
        ArenaField::MinRatedGames,
        ArenaField::AccountAge,
        ArenaField::AllowList,
    ] {
        for line in problems_of(i18n, issues, field) {
            block = block.push(line);
        }
    }
    block.into()
}

/// "Create an Arena tournament", or "Edit the tournament" (D3940, D3948).
pub fn create<'a>(app: &AppState, ui: &'a ArenaUi, i18n: &I18n) -> Element<'a, Message> {
    // The problems of the local validation and the ones the server sent
    // live together: both belong to a field (D3941, D3950).
    let mut issues = ui.form_issues(app);
    issues.extend(app.arena().form_issues.iter().cloned());
    let locks = Locks::of(app, ui.editing);
    let mut body = column![
        name_block(ui, i18n, &issues),
        pace_block(ui, i18n, &issues, locks),
        duration_block(ui, i18n, &issues),
        start_block(ui, i18n, &issues, locks),
        flags_block(ui, i18n, &issues, locks),
        text_blocks(ui, i18n, &issues),
        conditions_block(ui, i18n, &issues),
    ]
    .spacing(10);
    if !ui.editing {
        body = body.push(
            checkbox(ui.draft.join_on_create)
                .label(i18n.tr("arena-create-join"))
                .size(14)
                .text_size(13)
                .on_toggle(|on| form(ArenaFormMessage::JoinOnCreate(on))),
        );
    }
    for line in problems_of(i18n, &issues, ArenaField::Other) {
        body = body.push(line);
    }
    if let Some(key) = blocked(app) {
        body = body.push(problem(i18n.tr(key)));
    }

    let busy = app.arena().busy_form;
    let main_key = match (ui.editing, busy) {
        (true, false) => "arena-create-save",
        (true, true) => "arena-create-saving",
        (false, false) => "arena-create-button",
        (false, true) => "arena-create-working",
    };
    let can_send = !busy && blocked(app).is_none() && ui.form_is_valid(app);
    modal(Card {
        id: ARENA_CREATE_BOX_ID,
        title: i18n.tr(if ui.editing {
            "arena-edit-title"
        } else {
            "arena-create-title"
        }),
        body: scrollable(body)
            .height(Length::Fixed(FORM_HEIGHT))
            .width(Length::Fill)
            .into(),
        buttons: vec![
            button(text(i18n.tr("dialog-cancel")))
                .style(button::secondary)
                .on_press(send(ArenaUiMessage::Close))
                .into(),
            button(text(i18n.tr(main_key)))
                .style(button::primary)
                .on_press_maybe(
                    can_send.then(|| send(ArenaUiMessage::FormSubmit { now_ms: ui.now_ms })),
                )
                .into(),
        ],
        width: FORM_WIDTH,
    })
}

/// Whether the server keeps berserk on (`increment <= 2 x clock`), the same
/// rule as `ArenaSetup::berserk_effective`.
fn berserk_effective(clock_secs: u32, increment_secs: u8) -> bool {
    u32::from(increment_secs) * 60 <= 2 * clock_secs
}

/// "Tournament created": the name, the link and what to do with it (D3947).
pub fn created<'a>(app: &AppState, i18n: &I18n) -> Element<'a, Message> {
    let created = app.arena().created.as_ref();
    let mut body = column![].spacing(8);
    if let Some(created) = created {
        body = body.push(text(created.name.clone()).size(15));
        if let Some(ms) = created.starts_at_ms {
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("time", mychess_app::online::format_utc_minute(ms));
            body = body.push(label(i18n.tr_args("arena-created-starts", &args)));
        }
        body = body.push(hint(created.link.clone()));
    }
    modal(Card {
        id: ARENA_CREATED_BOX_ID,
        title: i18n.tr("arena-created-title"),
        body: body.into(),
        buttons: vec![
            button(text(i18n.tr("arena-copy-link")))
                .style(button::secondary)
                .on_press(send(ArenaUiMessage::CopyLink))
                .into(),
            button(text(i18n.tr("arena-created-open")))
                .style(button::primary)
                .on_press(send(ArenaUiMessage::ShowCreated))
                .into(),
            button(text(i18n.tr("arena-created-close")))
                .style(button::secondary)
                .on_press(send(ArenaUiMessage::DismissCreated))
                .into(),
        ],
        width: 460.0,
    })
}
