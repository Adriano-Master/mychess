//! The first-run welcome and the tip of the day (spec M9-4, D4041-D4046).
//!
//! Two layers of the main window, like the About box: the application keeps
//! what they show ([`mychess_app::start`]); this module draws them. The
//! welcome offers the language, says where the files of the user are and
//! which engine was found in `Engine/`; the tip steps through the tips of
//! `assets/i18n/*/start.ftl`.

use fluent_bundle::FluentArgs;
use iced::widget::{button, checkbox, column, progress_bar, row, text};
use iced::{Element, Length};
use mychess_app::engine_download::{DownloadPhase, engine_source};
use mychess_app::start::{
    FolderProblem, LayoutMode, StartMessage, StartNotice, TIP_COUNT, WelcomeState, tip_key,
};
use mychess_app::{AppState, Message as AppMessage};

use crate::app_api;
use crate::i18n::{I18n, LanguagePref, language_menu_key};
use crate::shell::{Message, Shell};
use crate::widgets::modal::{Card, modal};

/// Id of the welcome card.
pub const WELCOME_ID: &str = "welcome-box";
/// Id of the tip card.
pub const TIP_ID: &str = "tip-box";

fn start(message: StartMessage) -> Message {
    Message::App(AppMessage::Start(message))
}

/// The layer to show: the welcome, else the tip.
pub fn layer(shell: &Shell) -> Option<Element<'_, Message>> {
    let state = shell.app.start();
    if let Some(welcome) = state.welcome() {
        return Some(welcome_card(&shell.app, welcome, &shell.i18n));
    }
    state
        .tip()
        .map(|index| tip_card(&shell.app, index, &shell.i18n))
}

/// The folder as shown to the user.
fn folder_label(path: &std::path::Path) -> String {
    path.display().to_string()
}

/// The name of an engine found in `Engine/`: its file name, no extension.
fn engine_label(path: &std::path::Path) -> String {
    path.file_stem()
        .map_or_else(|| folder_label(path), |s| s.to_string_lossy().into_owned())
}

/// The lines of the welcome that depend on the folder: where it is and
/// what happened to it.
fn folder_lines<'a>(welcome: &WelcomeState, i18n: &I18n) -> Vec<Element<'a, Message>> {
    let mut lines: Vec<Element<'a, Message>> = Vec::new();
    let Some(root) = welcome.root.as_deref() else {
        lines.push(text(i18n.tr("start-welcome-no-folder")).into());
        return lines;
    };
    let mut args = FluentArgs::new();
    args.set("path", folder_label(root));
    lines.push(text(i18n.tr_args("start-welcome-folder", &args)).into());
    lines.push(text(i18n.tr("start-welcome-subfolders")).into());
    match &welcome.report {
        None => lines.push(text(i18n.tr("start-welcome-preparing")).into()),
        Some(report) => {
            for problem in &report.problems {
                let mut args = FluentArgs::new();
                args.set("path", folder_label(problem.path()));
                let key = match problem {
                    FolderProblem::IsFile(_) => "start-welcome-problem-file",
                    FolderProblem::CreateFailed { .. } => "start-welcome-problem-create",
                };
                lines.push(text(i18n.tr_args(key, &args)).into());
            }
            match report.engines.first() {
                Some(engine) if report.problems.is_empty() => {
                    let mut args = FluentArgs::new();
                    args.set("name", engine_label(&engine.path));
                    lines.push(text(i18n.tr_args("start-welcome-engine-found", &args)).into());
                }
                None if report.problems.is_empty() => {
                    lines.push(text(i18n.tr("start-welcome-engine-none")).into());
                }
                _ => {}
            }
        }
    }
    if welcome.mode == LayoutMode::Portable {
        lines.push(text(i18n.tr("start-welcome-portable")).into());
    }
    lines
}

fn language_choice<'a>(app: &AppState, i18n: &I18n) -> Element<'a, Message> {
    let current = app_api::language_pref(app);
    let choice = |label: String, pref: LanguagePref| {
        let b = button(text(label)).on_press(Message::App(app_api::set_language(pref)));
        if pref == current {
            b.style(button::primary)
        } else {
            b.style(button::secondary)
        }
    };
    let mut buttons = row![text(i18n.tr("start-welcome-language"))];
    for pref in LanguagePref::ALL {
        buttons = buttons.push(choice(i18n.tr(language_menu_key(pref)), pref));
    }
    buttons.spacing(8).align_y(iced::Alignment::Center).into()
}

fn show_tip_box<'a>(app: &AppState, i18n: &I18n) -> Element<'a, Message> {
    checkbox(app.prefs.start.show_tip)
        .label(i18n.tr("start-show-tip"))
        .on_toggle(|on| start(StartMessage::SetShowTip(on)))
        .into()
}

const MB: f64 = 1_000_000.0;

/// Megabytes as text, rounded (`81`), for the sizes in the messages.
fn mb(bytes: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let value = bytes as f64 / MB;
    format!("{value:.0}")
}

/// The engine download of the welcome: the offer (what, from where, license,
/// size), the progress with a cancel button, or the result. Empty when this
/// system has nothing to offer or an engine is already there.
fn download_lines<'a>(
    app: &AppState,
    welcome: &WelcomeState,
    i18n: &I18n,
) -> Vec<Element<'a, Message>> {
    let mut lines: Vec<Element<'a, Message>> = Vec::new();
    let (Some(source), Some(report)) = (engine_source(), welcome.report.as_ref()) else {
        return lines;
    };
    let state = app.start().engine_download();
    if state.is_none()
        && (!report.engines.is_empty() || welcome.root.is_none() || !report.is_complete())
    {
        return lines;
    }
    let mut args = FluentArgs::new();
    args.set("name", source.name);
    args.set("version", source.version);
    args.set("license", source.license);
    args.set("authors", source.authors);
    args.set("host", source.host());
    args.set("archive", mb(source.archive_size));
    args.set("disk", mb(source.binary_size));
    let Some(state) = state else {
        lines.push(
            text(i18n.tr_args("start-download-offer", &args))
                .size(14)
                .into(),
        );
        lines.push(
            button(text(i18n.tr_args("start-download-button", &args)))
                .on_press(start(StartMessage::DownloadEngine))
                .style(button::secondary)
                .into(),
        );
        return lines;
    };
    match &state.result {
        None => {
            let control = &state.control;
            if control.phase() == DownloadPhase::Verifying {
                lines.push(text(i18n.tr_args("start-download-verifying", &args)).into());
            } else {
                args.set("done", mb(control.done()));
                match control.total() {
                    Some(total) => {
                        args.set("total", mb(total));
                        lines.push(text(i18n.tr_args("start-download-progress", &args)).into());
                        #[allow(clippy::cast_precision_loss)]
                        let (done, total) = (control.done() as f32, total as f32);
                        lines.push(progress_bar(0.0..=total, done).into());
                    }
                    None => lines
                        .push(text(i18n.tr_args("start-download-progress-unknown", &args)).into()),
                }
            }
            lines.push(
                button(text(i18n.tr("start-download-cancel")))
                    .on_press(start(StartMessage::CancelEngineDownload))
                    .style(button::secondary)
                    .into(),
            );
        }
        Some(Ok(_)) => lines.push(text(i18n.tr_args("start-download-done", &args)).into()),
        Some(Err(error)) => {
            args.set("reason", i18n.tr(error.message_key()));
            lines.push(text(i18n.tr_args("start-download-failed", &args)).into());
            // Another try is the user's choice, never automatic.
            lines.push(
                button(text(i18n.tr_args("start-download-button", &args)))
                    .on_press(start(StartMessage::DownloadEngine))
                    .style(button::secondary)
                    .into(),
            );
        }
    }
    lines
}

fn welcome_card<'a>(app: &AppState, welcome: &WelcomeState, i18n: &I18n) -> Element<'a, Message> {
    let mut body = column![
        text(i18n.tr("start-welcome-intro")),
        language_choice(app, i18n)
    ]
    .spacing(10);
    for line in folder_lines(welcome, i18n) {
        body = body.push(line);
    }
    for line in download_lines(app, welcome, i18n) {
        body = body.push(line);
    }
    body = body.push(show_tip_box(app, i18n));
    modal(Card {
        id: WELCOME_ID,
        title: i18n.tr("start-welcome-title"),
        body: body.width(Length::Fill).into(),
        buttons: vec![
            button(text(i18n.tr("start-welcome-go")))
                .on_press(start(StartMessage::CloseWelcome))
                .style(button::primary)
                .into(),
        ],
        width: 560.0,
    })
}

fn tip_card<'a>(app: &AppState, index: u32, i18n: &I18n) -> Element<'a, Message> {
    let mut args = FluentArgs::new();
    args.set("number", i64::from(index) + 1);
    args.set("total", i64::from(TIP_COUNT));
    let body = column![
        text(i18n.tr_args("start-tip-number", &args)).size(14),
        text(i18n.tr(tip_key(index))),
        show_tip_box(app, i18n),
    ]
    .spacing(10)
    .width(Length::Fill);
    modal(Card {
        id: TIP_ID,
        title: i18n.tr("start-tip-title"),
        body: body.into(),
        buttons: vec![
            button(text(i18n.tr("start-tip-previous")))
                .on_press(start(StartMessage::PreviousTip))
                .style(button::secondary)
                .into(),
            button(text(i18n.tr("start-tip-next")))
                .on_press(start(StartMessage::NextTip))
                .style(button::secondary)
                .into(),
            button(text(i18n.tr("start-tip-close")))
                .on_press(start(StartMessage::CloseTip))
                .style(button::primary)
                .into(),
        ],
        width: 520.0,
    })
}

/// The text of a remark of the start-up for the status bar.
pub fn notice_text(i18n: &I18n, notice: &StartNotice) -> String {
    let mut args = FluentArgs::new();
    if let Some(path) = notice.path() {
        args.set("path", folder_label(path));
    }
    i18n.tr_args(notice.message_key(), &args)
}
