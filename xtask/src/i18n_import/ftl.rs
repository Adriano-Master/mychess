//! A line reader for the MyChess Fluent files.
//!
//! `xtask` depends on the standard library only, so this does not use
//! `fluent-syntax`. It needs far less than a real parser: the id of every
//! message and attribute, its text, and whether that text has placeables
//! (`{ $n }`, `{ -brand }`) or a plural selector (`{ $n ->`). The strict
//! syntax check stays where it belongs, in the
//! `crates/mychess-gui/tests/i18n_files.rs` suite, which does use
//! `fluent-syntax`.

use std::collections::BTreeMap;

/// One translatable unit: a message, or one attribute of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unit {
    /// `window-title` for a message, `button.tooltip` for an attribute.
    pub(crate) id: String,
    /// The file it came from, for the report.
    pub(crate) file: String,
    /// The text, with placeables kept verbatim and continuation lines joined
    /// with a single space.
    pub(crate) text: String,
}

impl Unit {
    /// Whether the text contains a placeable: a variable, a term, a message
    /// reference or a selector. Such a unit cannot be covered by a flat
    /// Scid string, which has no placeholders at all.
    pub(crate) fn has_placeable(&self) -> bool {
        self.text.contains('{')
    }

    /// Whether the text selects on a value, which in practice means a plural
    /// (`{ $n -> [one] ... }`) or a gender.
    pub(crate) fn has_selector(&self) -> bool {
        self.text.contains("->")
    }
}

/// Everything the Fluent files of one locale define.
#[derive(Debug, Default)]
pub(crate) struct Locale {
    /// Every message and attribute, sorted by id.
    pub(crate) units: Vec<Unit>,
    /// Message ids only, without attributes.
    pub(crate) messages: Vec<String>,
    /// Ids defined more than once.
    pub(crate) duplicates: Vec<String>,
}

/// Reads every `.ftl` file of a locale directory.
pub(crate) fn read_dir(dir: &std::path::Path) -> Result<Locale, String> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ftl"))
        })
        .collect();
    files.sort();

    let mut seen: BTreeMap<String, Unit> = BTreeMap::new();
    let mut messages = Vec::new();
    let mut duplicates = Vec::new();
    for path in &files {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let source = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        for unit in parse(&source, &name) {
            if unit.id.find('.').is_none() {
                messages.push(unit.id.clone());
            }
            if seen.insert(unit.id.clone(), unit.clone()).is_some() {
                duplicates.push(unit.id);
            }
        }
    }
    messages.sort();
    messages.dedup();
    Ok(Locale {
        units: seen.into_values().collect(),
        messages,
        duplicates,
    })
}

/// Reads one Fluent source.
pub(crate) fn parse(source: &str, file: &str) -> Vec<Unit> {
    let mut out: Vec<Unit> = Vec::new();
    let mut current_message: Option<String> = None;
    for line in source.lines() {
        let trimmed = line.trim_end();
        if trimmed.trim().is_empty() {
            continue;
        }
        if trimmed.trim_start().starts_with('#') {
            continue;
        }
        let indented = trimmed.starts_with(' ') || trimmed.starts_with('\t');
        let body = trimmed.trim_start();

        if !indented {
            // `id = value`, or a `-term = value` (ignored: terms are not keys
            // the interface asks for by name).
            match split_assignment(body) {
                Some((id, value)) if !id.starts_with('-') => {
                    current_message = Some(id.to_owned());
                    out.push(Unit {
                        id: id.to_owned(),
                        file: file.to_owned(),
                        text: value.to_owned(),
                    });
                }
                _ => current_message = None,
            }
            continue;
        }

        // Indented: an attribute of the current message, or a continuation.
        if let Some(rest) = body.strip_prefix('.')
            && let Some((attr, value)) = split_assignment(rest)
            && let Some(message) = &current_message
        {
            out.push(Unit {
                id: format!("{message}.{attr}"),
                file: file.to_owned(),
                text: value.to_owned(),
            });
            continue;
        }
        if let Some(last) = out.last_mut() {
            if last.text.is_empty() {
                body.clone_into(&mut last.text);
            } else {
                last.text.push(' ');
                last.text.push_str(body);
            }
        }
    }
    for unit in &mut out {
        unit.text = unit.text.trim().to_owned();
    }
    out
}

/// Splits `id = value` when `id` is a valid Fluent identifier.
fn split_assignment(line: &str) -> Option<(&str, &str)> {
    let (id, value) = line.split_once('=')?;
    let id = id.trim();
    if id.is_empty() {
        return None;
    }
    let mut chars = id.chars();
    let first = chars.next()?;
    if !(first.is_ascii_alphabetic() || first == '-') {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return None;
    }
    Some((id, value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_simple_message() {
        let units = parse("window-title = MyChess\n", "common.ftl");
        assert_eq!(units.len(), 1);
        assert_eq!(units[0].id, "window-title");
        assert_eq!(units[0].text, "MyChess");
        assert!(!units[0].has_placeable());
    }

    #[test]
    fn joins_continuation_lines_with_one_space() {
        let units = parse("long =\n    first part\n    second part\n", "x.ftl");
        assert_eq!(units[0].text, "first part second part");
    }

    #[test]
    fn reads_attributes_as_their_own_units() {
        let units = parse("save = Save\n    .tooltip = Save the game\n", "x.ftl");
        assert_eq!(units.len(), 2);
        assert_eq!(units[1].id, "save.tooltip");
        assert_eq!(units[1].text, "Save the game");
    }

    #[test]
    fn detects_placeables_and_selectors() {
        let units = parse("count = { $n } games\n", "x.ftl");
        assert!(units[0].has_placeable());
        assert!(!units[0].has_selector());

        let plural = parse(
            "games = { $n ->\n    [one] { $n } game\n   *[other] { $n } games\n    }\n",
            "x.ftl",
        );
        assert!(plural[0].has_placeable());
        assert!(plural[0].has_selector());
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let units = parse("# a comment\n\n## a group\nkey = value\n", "x.ftl");
        assert_eq!(units.len(), 1);
    }

    #[test]
    fn ignores_terms() {
        let units = parse("-brand = MyChess\nkey = { -brand }\n", "x.ftl");
        assert_eq!(units.len(), 1);
        assert_eq!(units[0].id, "key");
    }
}
