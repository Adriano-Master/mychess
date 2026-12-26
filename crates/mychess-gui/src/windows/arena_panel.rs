//! The panel "Lichess tournament" (spec m8-13, phase c, section 3, D3965):
//! three inner tabs (tournament, standings, games), the state of the user
//! at the top and the buttons that follow the phase of the tournament.
//!
//! The application describes the tournament in an [`ArenaView`]; this module
//! only draws it. The standing has at most one page of ten rows (D3931), so
//! plain rows are enough; the final table (up to 100 rows) is built only
//! once the tournament is over.

use fluent_bundle::FluentArgs;
use iced::alignment::Horizontal;
use iced::widget::{column, container, row, scrollable, space, text, tooltip};
use iced::{Alignment, Element, Length};
use mychess_app::online::ArenaNotice;
use mychess_app::online::{
    ArenaActivity, ArenaActivityView, ArenaPhase, ArenaStage, ArenaView, ArenaWarning, DuelRow,
    OnlineNotice, ResultRow, StandingRow,
};

use super::arena_ui::{ArenaTab, ArenaUiMessage, join_note, needs_reauthorization};
use super::panel_kit::{BODY_TEXT, action, bold, cell, choice, danger, muted};
use crate::i18n::I18n;
use crate::shell::{Message, Shell};
use crate::theme::{self, RowLook};
use crate::windows::panes;

/// Id of the body of the panel (for tests and automation).
pub const ARENA_PANE_ID: &str = "arena-pane";
/// Id of the tabs of the panel.
pub const ARENA_TAB_INFO_ID: &str = "arena-tab-info";
/// Id of the standing tab.
pub const ARENA_TAB_STANDING_ID: &str = "arena-tab-standing";
/// Id of the games tab.
pub const ARENA_TAB_GAMES_ID: &str = "arena-tab-games";

/// The wait after which "waiting for other players" is shown (spec 3.7).
const LONG_WAIT_SECS: u64 = 120;
/// Seconds without news after which the panel says so (spec 3.8).
const STALE_SECS: u64 = 60;

fn send(message: ArenaUiMessage) -> Message {
    Message::Arena(message)
}

/// `m:ss` (or `h:mm:ss`) of a number of seconds.
pub fn clock_text(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn with_time(i18n: &I18n, key: &str, secs: u64) -> String {
    let mut args = FluentArgs::new();
    args.set("time", clock_text(secs));
    i18n.tr_args(key, &args)
}

/// The line that says where the tournament is.
fn stage_line(view: &ArenaView, i18n: &I18n) -> String {
    let header = &view.header;
    match header.stage {
        ArenaStage::Waiting => with_time(
            i18n,
            "arena-state-created",
            u64::from(header.seconds_to_start.unwrap_or(0)),
        ),
        ArenaStage::Running => with_time(
            i18n,
            "arena-state-started",
            u64::from(header.seconds_to_finish.unwrap_or(0)),
        ),
        _ => i18n.tr("arena-state-finished"),
    }
}

/// The line about what the user is doing, with the counter of the wait.
fn user_line(shell: &Shell, view: &ArenaView) -> Option<String> {
    let i18n = &shell.i18n;
    let arena = shell.app.arena();
    Some(match &arena.phase {
        ArenaPhase::Loading => i18n.tr("arena-state-loading"),
        ArenaPhase::Joining => i18n.tr("arena-state-joining"),
        ArenaPhase::Active(ArenaActivity::Registered) => i18n.tr("arena-registered"),
        ArenaPhase::Active(ArenaActivity::InGame { .. }) => i18n.tr("arena-playing"),
        ArenaPhase::Active(ArenaActivity::Waiting { since }) => {
            if view.header.pairings_closed {
                return Some(with_time(
                    i18n,
                    "arena-pairings-closed",
                    u64::from(view.header.seconds_to_finish.unwrap_or(0)),
                ));
            }
            let waited = shell
                .ui
                .dialogs
                .arena
                .now
                .saturating_duration_since(*since)
                .as_secs();
            let mut line = with_time(i18n, "arena-waiting", waited);
            if view.header.nb_players < 2 || waited >= LONG_WAIT_SECS {
                line.push(' ');
                line.push_str(&i18n.tr("arena-waiting-others"));
            }
            line
        }
        ArenaPhase::Paused => {
            if matches!(
                shell.app.online.notice,
                Some(OnlineNotice::Arena(ArenaNotice::WithdrawnNoMove))
            ) {
                i18n.tr("arena-notice-withdrawn-no-move")
            } else {
                i18n.tr("arena-paused")
            }
        }
        ArenaPhase::Ended => i18n.tr("arena-state-ended"),
        // Idle, Viewing and whatever a later phase adds say nothing here.
        _ => return None,
    })
}

fn warning_line<'a>(warning: &ArenaWarning, i18n: &I18n) -> Element<'a, Message> {
    match warning {
        ArenaWarning::TimeControl => danger(i18n.tr("arena-pace-not-playable")),
        ArenaWarning::Variant => danger(i18n.tr("arena-variant-unsupported")),
        ArenaWarning::TeamBattle => danger(i18n.tr("arena-team-battle-unsupported")),
        ArenaWarning::Verdict { condition, verdict } => {
            let mut args = FluentArgs::new();
            args.set("condition", condition.as_str());
            args.set("verdict", verdict.as_str());
            danger(i18n.tr_args("arena-condition-line", &args))
        }
        // A warning a newer application may add.
        _ => space::vertical().height(0).into(),
    }
}

/// A button with the reason it is disabled as a tooltip.
fn guarded<'a>(
    label: String,
    message: Option<ArenaUiMessage>,
    why: Option<String>,
) -> Element<'a, Message> {
    let enabled = message.is_some();
    let button = action(label, message.map(send));
    match why {
        Some(why) if !enabled => tooltip(
            button,
            container(text(why).size(12)).padding([4, 8]),
            tooltip::Position::Bottom,
        )
        .style(theme::tooltip_box)
        .into(),
        _ => button,
    }
}

fn buttons<'a>(shell: &Shell, view: &ArenaView) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    let app = &shell.app;
    let arena = app.arena();
    let live = app.online.phase.is_live();
    let started = view.header.stage == ArenaStage::Running;
    let mut line = row![].spacing(6).align_y(Alignment::Center);
    match &arena.phase {
        ArenaPhase::Viewing | ArenaPhase::Joining => {
            let refusal = app.online.arena_join_refusal(&app.prefs.online.base_url);
            let why = refusal.map(|r| i18n.tr(r.message_key()));
            let message = (refusal.is_none() && arena.phase == ArenaPhase::Viewing)
                .then_some(ArenaUiMessage::Join);
            line = line.push(guarded(i18n.tr("arena-join"), message, why));
        }
        ArenaPhase::Active(_) => {
            if started {
                line = line.push(guarded(
                    i18n.tr("arena-pause"),
                    Some(ArenaUiMessage::Pause),
                    None,
                ));
            }
        }
        ArenaPhase::Paused => {
            line = line.push(action(
                i18n.tr("arena-resume"),
                Some(send(ArenaUiMessage::Resume)),
            ));
        }
        _ => {}
    }
    if arena.phase.is_entered() {
        line = line.push(guarded(
            i18n.tr("arena-leave"),
            (!live).then_some(ArenaUiMessage::Leave),
            Some(i18n.tr("arena-refused-game-in-progress")),
        ));
    }
    line = line.push(action(
        i18n.tr("arena-refresh"),
        Some(send(ArenaUiMessage::Refresh)),
    ));
    let mine = view
        .header
        .created_by
        .as_deref()
        .zip(app.online.account.as_ref())
        .is_some_and(|(by, me)| by.eq_ignore_ascii_case(&me.login));
    if mine && view.header.stage != ArenaStage::Finished {
        line = line.push(action(
            i18n.tr("arena-edit-button"),
            // The shell puts the clock of the PC in (D3943).
            Some(send(ArenaUiMessage::EditDialog { now_ms: 0 })),
        ));
        line = line.push(action(
            i18n.tr("arena-terminate"),
            Some(send(ArenaUiMessage::AskTerminate)),
        ));
    }
    line = line.push(guarded(
        i18n.tr("arena-forget"),
        (!live).then_some(ArenaUiMessage::Forget),
        Some(i18n.tr("arena-refused-game-in-progress")),
    ));
    line.wrap().into()
}

fn tabs<'a>(shell: &Shell) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    let current = shell.ui.dialogs.arena.tab;
    let tab = |key: &str, which: ArenaTab| {
        choice(
            i18n.tr(key),
            current == which,
            Some(send(ArenaUiMessage::Tab(which))),
        )
    };
    row![
        tab("arena-tab-info", ArenaTab::Info),
        tab("arena-tab-standing", ArenaTab::Standing),
        tab("arena-tab-games", ArenaTab::Games),
    ]
    .spacing(4)
    .into()
}

fn info_tab<'a>(view: &ArenaView, i18n: &I18n) -> Element<'a, Message> {
    let h = &view.header;
    let mut col = column![].spacing(4);
    if let Some(by) = &h.created_by {
        let mut args = FluentArgs::new();
        args.set("name", by.as_str());
        col = col.push(muted(i18n.tr_args("arena-info-by", &args)));
    }
    let mut args = FluentArgs::new();
    args.set("clock", h.clock.as_str());
    args.set("minutes", i64::from(h.minutes));
    args.set("players", i64::from(h.nb_players));
    col = col.push(text(i18n.tr_args("arena-info-clock", &args)).size(BODY_TEXT));
    let mut args = FluentArgs::new();
    args.set("variant", h.variant.as_str());
    col = col.push(text(i18n.tr_args("arena-info-variant", &args)).size(BODY_TEXT));
    col = col.push(
        text(i18n.tr(if h.rated {
            "arena-info-rated"
        } else {
            "arena-info-casual"
        }))
        .size(BODY_TEXT),
    );
    if h.berserkable {
        col = col.push(text(i18n.tr("arena-info-berserk")).size(BODY_TEXT));
    }
    if h.private {
        col = col.push(muted(i18n.tr("arena-info-private")));
    }
    if let Some(description) = &h.description {
        col = col.push(text(description.clone()).size(BODY_TEXT));
    }
    col = col.push(muted(h.link.clone()));
    col = col.push(action(
        i18n.tr("arena-copy-link"),
        Some(send(ArenaUiMessage::CopyLink)),
    ));
    if !view.podium.is_empty() || !view.results.is_empty() {
        col = col.push(final_block(view, i18n));
    }
    col.into()
}

fn result_row<'a>(row_view: &ResultRow, index: usize) -> Element<'a, Message> {
    let who = match &row_view.title {
        Some(title) => format!("{title} {}", row_view.name),
        None => row_view.name.clone(),
    };
    let perf = row_view
        .performance
        .map_or_else(String::new, |p| p.to_string());
    container(
        row![
            cell(row_view.rank.to_string(), 36.0, Horizontal::Right),
            cell(who, 180.0, Horizontal::Left),
            cell(row_view.rating.to_string(), 54.0, Horizontal::Right),
            cell(row_view.score.to_string(), 54.0, Horizontal::Right),
            cell(perf, 54.0, Horizontal::Right),
        ]
        .spacing(8),
    )
    .padding([2, 6])
    .style(theme::list_row(RowLook {
        zebra: index % 2 == 1,
        selected: row_view.is_me,
        ..RowLook::default()
    }))
    .into()
}

fn final_block<'a>(view: &ArenaView, i18n: &I18n) -> Element<'a, Message> {
    let mut col = column![text(i18n.tr("arena-final-title")).size(15).font(bold())].spacing(4);
    if let Some(me) = view.results.iter().chain(&view.podium).find(|r| r.is_me) {
        let mut args = FluentArgs::new();
        args.set("rank", i64::from(me.rank));
        args.set("score", i64::from(me.score));
        args.set(
            "perf",
            me.performance
                .map_or_else(|| "-".to_owned(), |p| p.to_string()),
        );
        col = col.push(text(i18n.tr_args("arena-final-you", &args)).size(BODY_TEXT));
    }
    let table = if view.results.is_empty() {
        &view.podium
    } else {
        &view.results
    };
    for (i, r) in table.iter().enumerate() {
        col = col.push(result_row(r, i));
    }
    if view.results_incomplete {
        col = col.push(muted(i18n.tr("arena-final-incomplete")));
    }
    col.into()
}

fn standing_row<'a>(r: &StandingRow, index: usize, i18n: &I18n) -> Element<'a, Message> {
    let who = match &r.title {
        Some(title) => format!("{title} {}", r.name),
        None => r.name.clone(),
    };
    let mut flags = String::new();
    if r.fire {
        flags.push_str(&i18n.tr("arena-streak"));
    }
    if r.withdraw {
        if !flags.is_empty() {
            flags.push_str(", ");
        }
        flags.push_str(&i18n.tr("arena-row-paused"));
    }
    container(
        row![
            cell(r.rank.to_string(), 36.0, Horizontal::Right),
            cell(who, 180.0, Horizontal::Left),
            cell(r.rating.to_string(), 54.0, Horizontal::Right),
            cell(r.score.to_string(), 54.0, Horizontal::Right),
            text(flags).size(12).style(theme::muted_text),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([2, 6])
    .style(theme::list_row(RowLook {
        zebra: index % 2 == 1,
        selected: r.is_me,
        ..RowLook::default()
    }))
    .into()
}

fn standing_tab<'a>(view: &ArenaView, i18n: &I18n) -> Element<'a, Message> {
    let mut col = column![].spacing(4);
    if let Some(me) = view.me {
        let mut args = FluentArgs::new();
        args.set("rank", i64::from(me.rank));
        args.set("total", i64::from(view.header.nb_players));
        args.set("score", i64::from(me.score));
        col = col.push(text(i18n.tr_args("arena-your-rank", &args)).size(BODY_TEXT));
    }
    col = col.push(
        container(
            row![
                cell(i18n.tr("arena-col-rank"), 36.0, Horizontal::Right),
                cell(i18n.tr("arena-col-player"), 180.0, Horizontal::Left),
                cell(i18n.tr("arena-col-rating"), 54.0, Horizontal::Right),
                cell(i18n.tr("arena-col-score"), 54.0, Horizontal::Right),
            ]
            .spacing(8),
        )
        .padding([2, 6])
        .style(theme::list_header),
    );
    for (i, r) in view.standing.iter().enumerate() {
        col = col.push(standing_row(r, i, i18n));
    }
    let total_pages = view
        .header
        .nb_players
        .div_ceil(10)
        .clamp(1, mychess_app::online::arena::MAX_PAGE);
    let mut args = FluentArgs::new();
    args.set("page", i64::from(view.page));
    args.set("total", i64::from(total_pages));
    let mine_page = view.me.map(|me| me.rank.saturating_sub(1) / 10 + 1);
    col = col.push(
        row![
            action(
                i18n.tr("arena-page-prev"),
                (view.page > 1).then(|| send(ArenaUiMessage::Page(view.page - 1))),
            ),
            text(i18n.tr_args("arena-page-label", &args)).size(BODY_TEXT),
            action(
                i18n.tr("arena-page-next"),
                (view.page < total_pages).then(|| send(ArenaUiMessage::Page(view.page + 1))),
            ),
            action(
                i18n.tr("arena-page-mine"),
                mine_page
                    .filter(|p| *p <= mychess_app::online::arena::MAX_PAGE && *p != view.page)
                    .map(|p| send(ArenaUiMessage::Page(p))),
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    if view.header.nb_players > 50 {
        col = col.push(muted(i18n.tr("arena-standing-limit")));
    }
    col.into()
}

fn duel_line<'a>(
    duel: &DuelRow,
    watch_enabled: bool,
    i18n: &I18n,
    mine: bool,
) -> Element<'a, Message> {
    let mut args = FluentArgs::new();
    args.set("white", duel.white.as_str());
    args.set("black", duel.black.as_str());
    args.set("white_rating", i64::from(duel.white_rating));
    args.set("black_rating", i64::from(duel.black_rating));
    let message =
        (watch_enabled && !mine).then(|| send(ArenaUiMessage::Watch(duel.game_id.clone())));
    let why = (!watch_enabled).then(|| i18n.tr("arena-refused-game-in-progress"));
    row![
        text(i18n.tr_args("arena-duel-line", &args))
            .size(BODY_TEXT)
            .width(Length::Fill),
        match why {
            Some(why) if message.is_none() => tooltip(
                action(i18n.tr("arena-watch"), None),
                container(text(why).size(12)).padding([4, 8]),
                tooltip::Position::Left,
            )
            .style(theme::tooltip_box)
            .into(),
            _ => action(i18n.tr("arena-watch"), message),
        },
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn games_tab<'a>(shell: &Shell, view: &ArenaView) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    let online = &shell.app.online;
    // Watching is refused during a game of the user (D3000, D3001).
    let enabled = !online.phase.is_live();
    let own = online.game.as_ref().map(|g| g.id.as_str());
    let mut col = column![muted(i18n.tr("arena-games-note"))].spacing(6);
    if let Some(featured) = &view.featured {
        col = col.push(text(i18n.tr("arena-featured")).size(BODY_TEXT).font(bold()));
        col = col.push(duel_line(
            featured,
            enabled,
            i18n,
            own == Some(featured.game_id.as_str()),
        ));
    }
    for duel in &view.duels {
        col = col.push(duel_line(
            duel,
            enabled,
            i18n,
            own == Some(duel.game_id.as_str()),
        ));
    }
    col.into()
}

fn content<'a>(shell: &Shell, view: &ArenaView) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    let mut head = column![
        text(view.header.name.clone()).size(16).font(bold()),
        text(stage_line(view, i18n)).size(BODY_TEXT),
    ]
    .spacing(2);
    if let Some(line) = user_line(shell, view) {
        head = head.push(text(line).size(BODY_TEXT).font(bold()));
    }
    // The first-move countdown of a tournament game is on the bar of the
    // game; here the warnings and the way out of a missing scope.
    for warning in &view.warnings {
        head = head.push(warning_line(warning, i18n));
    }
    if needs_reauthorization(&shell.app) {
        head = head.push(danger(i18n.tr("arena-reauth")));
        head = head.push(muted(i18n.tr("arena-reauth-help")));
        head = head.push(action(
            i18n.tr("arena-reauth-button"),
            shell
                .app
                .online
                .phase
                .can_start()
                .then(|| send(ArenaUiMessage::Reauthorize)),
        ));
    }
    if let Some(note) = shell
        .app
        .online
        .arena_join_refusal(&shell.app.prefs.online.base_url)
        .and_then(join_note)
        .filter(|_| shell.app.arena().phase == ArenaPhase::Viewing)
    {
        head = head.push(muted(i18n.tr(note)));
    }
    if let Some(age) = shell.app.arena().updated_at.map(|at| {
        shell
            .ui
            .dialogs
            .arena
            .now
            .saturating_duration_since(at)
            .as_secs()
    }) {
        let mut args = FluentArgs::new();
        args.set("secs", i64::try_from(age).unwrap_or(i64::MAX));
        let key = if age >= STALE_SECS {
            "arena-stale"
        } else {
            "arena-updated-ago"
        };
        head = head.push(muted(i18n.tr_args(key, &args)));
    }
    let body: Element<'a, Message> = match shell.ui.dialogs.arena.tab {
        ArenaTab::Info => info_tab(view, i18n),
        ArenaTab::Standing => standing_tab(view, i18n),
        ArenaTab::Games => games_tab(shell, view),
    };
    column![
        head,
        buttons(shell, view),
        tabs(shell),
        scrollable(container(body).padding([0, 8]))
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .spacing(8)
    .padding(10)
    .into()
}

fn empty<'a>(shell: &Shell) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    container(
        column![
            text(i18n.tr("arena-empty")).size(BODY_TEXT),
            action(
                i18n.tr("menu-online-arena"),
                Some(send(ArenaUiMessage::OpenDialog)),
            ),
        ]
        .spacing(10)
        .align_x(Alignment::Center),
    )
    .center(Length::Fill)
    .into()
}

/// The panel of the tournament.
pub fn view(shell: &Shell) -> Element<'_, Message> {
    let body = match shell.app.arena().view() {
        Some(view) => content(shell, &view),
        None if shell.app.arena().phase != ArenaPhase::Idle => {
            container(text(shell.i18n.tr(ArenaActivityView::Loading.message_key())).size(BODY_TEXT))
                .center(Length::Fill)
                .into()
        }
        None => empty(shell),
    };
    panes::body(body, ARENA_PANE_ID)
}

/// Whether the panel wants a tick of the clock (the wait counter and the
/// "updated ago" line move by themselves).
pub fn wants_ticks(shell: &Shell) -> bool {
    shell.ui.is_visible(crate::windows::layout::PaneKind::Arena)
        && shell.app.arena().phase.is_following()
}
