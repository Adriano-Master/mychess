//! M7-4d (GUI, spec M7-4 section 6): the window "Document text" of the HTML
//! and LaTeX files: two large editors, "Restore default", the 64 KiB limit,
//! Esc, and the entries of the File menu.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

mod m7_2c_common;

use iced::widget::text_editor::{Action, Edit};
use m7_2c_common::*;
use mychess_app::export_docs::{
    ExportDocsMessage, MAX_TEMPLATE_BYTES, TemplateFormat, TemplateKind,
};
use mychess_gui::windows::dialog_ui::DialogMessage;
use mychess_gui::windows::menu_bar::{Label, MenuEntry, menu_specs};

fn open(rig: &mut Rig, format: TemplateFormat) {
    rig.app(AppMessage::ExportDocs(ExportDocsMessage::OpenTemplate(
        format,
    )));
    assert!(rig.shell.app.export_template_view().is_some());
}

fn insert(kind: TemplateKind, c: char) -> Message {
    Message::Dialog(DialogMessage::TemplateEdit(
        kind,
        Action::Edit(Edit::Insert(c)),
    ))
}

#[test]
fn the_file_menu_opens_the_window_for_each_document() {
    let rig = Rig::sample();
    let shell = &rig.shell;
    let file = menu_specs(&shell.app, &shell.ui, shell.options)
        .into_iter()
        .find(|s| s.label_key == "menu-file")
        .expect("File menu");
    for (key, expected) in [
        ("menu-file-export-template-html", "OpenTemplate(Html)"),
        ("menu-file-export-template-latex", "OpenTemplate(Latex)"),
    ] {
        let sent = file
            .entries
            .iter()
            .find_map(|e| match e {
                MenuEntry::Item {
                    label: Label::Key(k),
                    action,
                    ..
                } if *k == key => Some(format!("{action:?}")),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{key}"));
        assert!(sent.contains(expected), "{sent}");
    }
}

#[test]
fn the_window_is_a_modal_card_with_two_editors_and_the_reset_buttons() {
    let mut rig = Rig::sample();
    assert!(!rig.shell.modal_layer_open());
    open(&mut rig, TemplateFormat::Html);
    assert!(rig.shell.modal_layer_open());
    let mut sim = rig.sim(1400.0, 1000.0);
    for name in [
        "export-template-box",
        "export-template-start",
        "export-template-end",
        "export-template-start-reset",
        "export-template-end-reset",
        "export-template-close",
    ] {
        assert!(sim.find(id(name)).is_ok(), "{name}");
    }
    assert!(sim.find("HTML document text").is_ok());
}

#[test]
fn typing_reaches_the_preferences_and_the_reset_restores_the_default() {
    let mut rig = Rig::sample();
    open(&mut rig, TemplateFormat::Html);
    let default = rig
        .shell
        .app
        .export_template_view()
        .unwrap()
        .start
        .1
        .to_owned();
    rig.msg(insert(TemplateKind::HtmlStart, 'Q'));
    let typed = rig
        .shell
        .app
        .export_template_view()
        .unwrap()
        .start
        .1
        .to_owned();
    assert!(typed.contains('Q'), "{typed}");
    assert_eq!(typed.len(), default.len() + 1);
    rig.msg(Message::Dialog(DialogMessage::TemplateReset(
        TemplateKind::HtmlStart,
    )));
    assert_eq!(
        rig.shell.app.export_template_view().unwrap().start.1,
        default
    );
}

#[test]
fn an_edit_over_the_limit_is_refused_and_the_text_stays() {
    let mut rig = Rig::sample();
    open(&mut rig, TemplateFormat::Latex);
    let before = rig
        .shell
        .app
        .export_template_view()
        .unwrap()
        .end
        .1
        .to_owned();
    let huge = "x".repeat(MAX_TEMPLATE_BYTES + 1);
    rig.msg(Message::Dialog(DialogMessage::TemplateEdit(
        TemplateKind::LatexEnd,
        Action::Edit(Edit::Paste(std::sync::Arc::new(huge))),
    )));
    assert_eq!(rig.shell.app.export_template_view().unwrap().end.1, before);
    // The line that says why is on the window.
    let mut sim = rig.sim(1400.0, 1000.0);
    assert!(
        sim.find("The text can be at most 64 KiB; the last change was refused.")
            .is_ok()
    );
}

#[test]
fn escape_closes_the_window() {
    use mychess_app::{Key, Modifiers, NamedKey};
    let mut rig = Rig::sample();
    open(&mut rig, TemplateFormat::Latex);
    let task = rig.key(Key::Named(NamedKey::Escape), Modifiers::NONE);
    rig.drain(task);
    assert!(rig.shell.app.export_template_view().is_none());
    assert!(!rig.shell.modal_layer_open());
}
