//! M7-4d contract: the window of the document template (spec
//! `docs/specs/m7-4-exportacao.md`, section 6, D3715): it opens for one
//! document, edits the start and end texts, restores the default and closes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::assert_is_empty)]

mod m7_4b_common;

use m7_4b_common::*;
use mychess_app::{TemplateFormat, TemplateKind};

#[test]
fn the_window_opens_for_one_document_and_closes() {
    let mut rig = Rig::new();
    assert!(rig.state.export_template_view().is_none());
    rig.raw(ExportDocsMessage::OpenTemplate(TemplateFormat::Latex));
    let view = rig.state.export_template_view().expect("open");
    assert_eq!(view.format, TemplateFormat::Latex);
    assert_eq!(view.start.0, TemplateKind::LatexStart);
    assert_eq!(view.end.0, TemplateKind::LatexEnd);
    assert!(rig.state.modal_open());
    rig.raw(ExportDocsMessage::CloseTemplate);
    assert!(rig.state.export_template_view().is_none());
}

#[test]
fn a_second_open_does_not_replace_the_window() {
    let mut rig = Rig::new();
    rig.raw(ExportDocsMessage::OpenTemplate(TemplateFormat::Html));
    rig.raw(ExportDocsMessage::OpenTemplate(TemplateFormat::Latex));
    assert_eq!(
        rig.state.export_template_view().unwrap().format,
        TemplateFormat::Html
    );
}

#[test]
fn an_edit_shows_in_the_view_and_the_reset_restores_the_default() {
    let mut rig = Rig::new();
    rig.raw(ExportDocsMessage::OpenTemplate(TemplateFormat::Html));
    let default_end = rig.state.export_template_view().unwrap().end.1.to_owned();
    rig.edit(ExportEdit::Template(
        TemplateKind::HtmlEnd,
        "</main>".to_owned(),
    ));
    assert_eq!(rig.state.export_template_view().unwrap().end.1, "</main>");
    rig.edit(ExportEdit::ResetTemplate(TemplateKind::HtmlEnd));
    assert_eq!(rig.state.export_template_view().unwrap().end.1, default_end);
}

// ---- the preview of the game list (D3719, D3728, criterion 24) ----

use mychess_app::GamesExportMessage;
use tempfile::tempdir;

fn rig_with(dir: &std::path::Path, text: &str) -> Rig {
    let mut rig = Rig::new();
    rig.open_si4(dir, "mybase", text);
    rig.set_assets();
    rig
}

fn preview_requests(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(|e| matches!(e, Effect::ExportListPreview { .. }))
        .count()
}

/// Feeds the previews of `effects` back, in order.
fn answer(rig: &mut Rig, effects: Vec<Effect>) {
    for effect in effects {
        if matches!(effect, Effect::ExportListPreview { .. }) {
            let reply = rig.perform(effect);
            rig.send(reply);
        }
    }
}

#[test]
fn the_list_preview_shows_the_first_lines_the_file_would_have() {
    let dir = tempdir().unwrap();
    let mut rig = rig_with(dir.path(), &rich_pgn());
    rig.gx(GamesExportMessage::Open);
    let effects = rig.raw(ExportDocsMessage::SetFormat(ExportFormat::List));
    assert_eq!(preview_requests(&effects), 1);
    answer(&mut rig, effects);
    let view = rig.state.export_docs_view();
    assert!(view.list_format_ok);
    assert_eq!(view.list_preview.len(), 2, "{:?}", view.list_preview);
    assert!(view.list_preview[0].starts_with("     1: W1 & Co"));
    // The file has exactly the same lines.
    let (effects, _) = rig.gx_choose(&dir.path().join("list"));
    rig.gx_run(effects);
    let text = text_of(&dir.path().join("list.txt"));
    let lines: Vec<&str> = text.lines().collect();
    let shown = rig.state.export_docs_view().list_preview.to_vec();
    assert_eq!(lines, shown);
}

#[test]
fn an_old_preview_answer_is_dropped() {
    let dir = tempdir().unwrap();
    let mut rig = rig_with(dir.path(), &rich_pgn());
    rig.gx(GamesExportMessage::Open);
    let first = rig.raw(ExportDocsMessage::SetFormat(ExportFormat::List));
    let second = rig.raw(ExportDocsMessage::Edit(ExportEdit::ListFormat(
        "w5".to_owned(),
    )));
    assert_eq!(preview_requests(&second), 1);
    // The old answer arrives after the new one was asked: ignored.
    answer(&mut rig, first);
    assert!(rig.state.export_docs_view().list_preview.is_empty());
    answer(&mut rig, second);
    assert_eq!(rig.state.export_docs_view().list_preview[0], "W1 & ");
}

#[test]
fn a_format_without_a_field_has_no_lines_and_asks_for_nothing() {
    let dir = tempdir().unwrap();
    let mut rig = rig_with(dir.path(), &rich_pgn());
    rig.gx(GamesExportMessage::Open);
    rig.raw(ExportDocsMessage::SetFormat(ExportFormat::List));
    let effects = rig.raw(ExportDocsMessage::Edit(ExportEdit::ListFormat(
        "!!! 123".to_owned(),
    )));
    assert_eq!(preview_requests(&effects), 0);
    let view = rig.state.export_docs_view();
    assert!(!view.list_format_ok);
    assert!(view.list_preview.is_empty());
}

#[test]
fn nothing_is_asked_while_the_format_is_not_the_list() {
    let dir = tempdir().unwrap();
    let mut rig = rig_with(dir.path(), &rich_pgn());
    let effects = rig.raw(GamesExportMessage::Open);
    assert_eq!(preview_requests(&effects), 0);
}
