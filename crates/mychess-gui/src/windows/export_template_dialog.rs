//! The window "Document text" (spec M7-4d, section 6 of
//! `docs/specs/m7-4-exportacao.md`; Scid `setExportText`): the text at the
//! start and at the end of an HTML or LaTeX file.
//!
//! The application keeps the four texts in the preferences and applies every
//! change (`ExportEdit::Template`, `ExportEdit::ResetTemplate`); this module
//! only owns the two `text_editor` contents, which iced cannot derive from a
//! `&str`, and loads them again when the window opens or the default is
//! restored. An edit that would take a text over
//! [`MAX_TEMPLATE_BYTES`] is **refused as a whole** (nothing changes and a
//! line says so): the application would otherwise reset the field to its
//! default when sanitizing, and cutting a pasted text at an arbitrary byte
//! would silently drop its end.

use fluent_bundle::FluentArgs;
use iced::widget::text_editor::{Action, Content, Edit};
use iced::widget::{column, container, text, text_editor};
use iced::{Element, Length};
use mychess_app::Message as AppMessage;
use mychess_app::export_docs::{
    ExportDocsMessage, ExportEdit, ExportTemplateView, MAX_TEMPLATE_BYTES, TemplateFormat,
    TemplateKind,
};

use crate::shell::{Message, Shell};
use crate::widgets::modal::{Card, modal};
use crate::windows::dialog_ui::DialogMessage;
use crate::windows::export_options::docs;
use crate::windows::panel_kit::{BODY_TEXT, action, danger};

/// Id of the card of the window.
pub const EXPORT_TEMPLATE_BOX_ID: &str = "export-template-box";
/// Id of the editor of the start text.
pub const EXPORT_TEMPLATE_START_ID: &str = "export-template-start";
/// Id of the editor of the end text.
pub const EXPORT_TEMPLATE_END_ID: &str = "export-template-end";
/// Height of each editor, in logical pixels.
const EDITOR_HEIGHT: f32 = 170.0;

/// What the window keeps on its own.
#[derive(Debug, Default)]
pub struct ExportTemplateUi {
    format: Option<TemplateFormat>,
    start: Content,
    end: Content,
    /// The last edit was refused for its size.
    refused: bool,
    /// The default was restored: load the texts from the application again.
    reload: bool,
}

/// `text` with every line ending as `\n` (a pasted text may bring others).
fn normalized(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl ExportTemplateUi {
    /// Loads the editors when the window opens (or the default came back).
    pub(crate) fn sync(&mut self, view: Option<&ExportTemplateView<'_>>) {
        let Some(view) = view else {
            self.format = None;
            self.reload = false;
            self.refused = false;
            return;
        };
        if self.format != Some(view.format) || self.reload {
            self.format = Some(view.format);
            self.reload = false;
            self.refused = false;
            self.start = Content::with_text(view.start.1);
            self.end = Content::with_text(view.end.1);
        }
    }

    /// Whether `action` would take `content` over the limit.
    fn would_overflow(content: &Content, action: &Action) -> bool {
        let Action::Edit(edit) = action else {
            return false;
        };
        let added = match edit {
            Edit::Insert(c) => c.len_utf8(),
            Edit::Paste(text) => text.len(),
            Edit::Enter => 1,
            _ => return false,
        };
        let selected = content.selection().map_or(0, |s| s.len());
        content
            .text()
            .len()
            .saturating_sub(selected)
            .saturating_add(added)
            > MAX_TEMPLATE_BYTES
    }

    /// An action of the editor of `kind`; the message to send to the
    /// application when the text changed.
    pub(crate) fn edit(
        &mut self,
        view: Option<&ExportTemplateView<'_>>,
        kind: TemplateKind,
        action: Action,
    ) -> Option<AppMessage> {
        let view = view?;
        let content = if kind == view.start.0 {
            &mut self.start
        } else {
            &mut self.end
        };
        if Self::would_overflow(content, &action) {
            self.refused = true;
            return None;
        }
        let edits = action.is_edit();
        content.perform(action);
        if !edits {
            return None;
        }
        self.refused = false;
        Some(AppMessage::ExportDocs(ExportDocsMessage::Edit(
            ExportEdit::Template(kind, normalized(&content.text())),
        )))
    }

    /// "Restore default" of `kind`.
    pub(crate) fn reset(&mut self, kind: TemplateKind) -> AppMessage {
        self.reload = true;
        AppMessage::ExportDocs(ExportDocsMessage::Edit(ExportEdit::ResetTemplate(kind)))
    }
}

fn field<'a>(
    shell: &'a Shell,
    id: &'static str,
    label_key: &str,
    kind: TemplateKind,
    content: &'a Content,
) -> Element<'a, Message> {
    let i18n = &shell.i18n;
    let editor = text_editor(content)
        .id(id)
        .size(BODY_TEXT)
        .height(Length::Fixed(EDITOR_HEIGHT))
        .on_action(move |a| Message::Dialog(DialogMessage::TemplateEdit(kind, a)));
    column![
        text(i18n.tr(label_key)).size(BODY_TEXT),
        editor,
        container(action(
            i18n.tr("export-template-reset"),
            Some(Message::Dialog(DialogMessage::TemplateReset(kind))),
        ))
        .id(format!("{id}-reset")),
    ]
    .spacing(4)
    .into()
}

/// The layer to put over the window, if the template window is open.
pub fn layer(shell: &Shell) -> Option<Element<'_, Message>> {
    let view = shell.app.export_template_view()?;
    let ui = &shell.ui.dialogs.export_template;
    let i18n = &shell.i18n;
    let title_key = match view.format {
        TemplateFormat::Latex => "export-template-title-latex",
        _ => "export-template-title-html",
    };
    let mut body = column![
        field(
            shell,
            EXPORT_TEMPLATE_START_ID,
            "export-template-start",
            view.start.0,
            &ui.start,
        ),
        field(
            shell,
            EXPORT_TEMPLATE_END_ID,
            "export-template-end",
            view.end.0,
            &ui.end,
        ),
    ]
    .spacing(10);
    if ui.refused {
        let mut args = FluentArgs::new();
        args.set("kib", MAX_TEMPLATE_BYTES / 1024);
        body = body.push(danger(i18n.tr_args("export-template-too-long", &args)));
    }
    Some(modal(Card {
        id: EXPORT_TEMPLATE_BOX_ID,
        title: i18n.tr(title_key),
        body: body.into(),
        buttons: vec![
            container(action(
                i18n.tr("export-template-close"),
                Some(docs(ExportDocsMessage::CloseTemplate)),
            ))
            .id("export-template-close")
            .into(),
        ],
        width: 700.0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(
        format: TemplateFormat,
        start: &'static str,
        end: &'static str,
    ) -> ExportTemplateView<'static> {
        let (a, b) = format.kinds();
        ExportTemplateView {
            format,
            start: (a, start),
            end: (b, end),
        }
    }

    fn loaded() -> ExportTemplateUi {
        let mut ui = ExportTemplateUi::default();
        ui.sync(Some(&view(TemplateFormat::Html, "<a>", "</a>")));
        ui
    }

    fn insert(c: char) -> Action {
        Action::Edit(Edit::Insert(c))
    }

    #[test]
    fn opening_loads_the_two_texts() {
        let ui = loaded();
        assert_eq!(ui.start.text(), "<a>");
        assert_eq!(ui.end.text(), "</a>");
    }

    #[test]
    fn an_edit_sends_the_whole_text_of_its_field() {
        let mut ui = loaded();
        let v = view(TemplateFormat::Html, "<a>", "</a>");
        ui.start
            .perform(Action::Move(text_editor::Motion::DocumentEnd));
        let sent = ui.edit(Some(&v), TemplateKind::HtmlStart, insert('x'));
        assert_eq!(
            sent,
            Some(AppMessage::ExportDocs(ExportDocsMessage::Edit(
                ExportEdit::Template(TemplateKind::HtmlStart, "<a>x".to_owned())
            )))
        );
        // A motion changes nothing and sends nothing.
        let moved = ui.edit(
            Some(&v),
            TemplateKind::HtmlEnd,
            Action::Move(text_editor::Motion::Left),
        );
        assert_eq!(moved, None);
    }

    #[test]
    fn an_edit_over_the_limit_is_refused_and_changes_nothing() {
        let mut ui = ExportTemplateUi::default();
        let big = "a".repeat(MAX_TEMPLATE_BYTES);
        ui.sync(Some(&view(TemplateFormat::Html, "", "")));
        let v = view(TemplateFormat::Html, "", "");
        let paste = Action::Edit(Edit::Paste(std::sync::Arc::new(big)));
        assert!(ui.edit(Some(&v), TemplateKind::HtmlStart, paste).is_some());
        assert_eq!(ui.start.text().len(), MAX_TEMPLATE_BYTES);
        assert!(!ui.refused);
        // One byte more does not fit.
        assert_eq!(
            ui.edit(Some(&v), TemplateKind::HtmlStart, insert('b')),
            None
        );
        assert!(ui.refused);
        assert_eq!(ui.start.text().len(), MAX_TEMPLATE_BYTES);
        // A pasted text that alone is too long is refused whole.
        let huge = "z".repeat(MAX_TEMPLATE_BYTES + 1);
        let paste = Action::Edit(Edit::Paste(std::sync::Arc::new(huge)));
        assert_eq!(ui.edit(Some(&v), TemplateKind::HtmlEnd, paste), None);
        assert_eq!(ui.end.text(), "");
    }

    #[test]
    fn line_endings_are_sent_as_line_feeds() {
        assert_eq!(normalized("a\r\nb\rc\n"), "a\nb\nc\n");
    }

    #[test]
    fn restoring_the_default_loads_the_texts_again() {
        let mut ui = loaded();
        let sent = ui.reset(TemplateKind::HtmlEnd);
        assert_eq!(
            sent,
            AppMessage::ExportDocs(ExportDocsMessage::Edit(ExportEdit::ResetTemplate(
                TemplateKind::HtmlEnd
            )))
        );
        ui.sync(Some(&view(TemplateFormat::Html, "<a>", "</default>")));
        assert_eq!(ui.end.text(), "</default>");
    }

    #[test]
    fn closing_forgets_the_format() {
        let mut ui = loaded();
        ui.sync(None);
        assert!(ui.format.is_none());
    }
}
