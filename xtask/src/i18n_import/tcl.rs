//! A reader for the subset of Tcl that `tcl/lang/*.tcl` uses.
//!
//! The catalogs are Tcl scripts, but every line this tool cares about is one
//! of two commands (Scid: `tcl/language.tcl`, `menuText` and `translate`):
//!
//! ```tcl
//! menuText E FileNew "New" 0 {Create a new Scid database}
//! translate E Apply {Apply}
//! ```
//!
//! So instead of running Tcl, the file is split into commands and words with
//! the real Tcl quoting rules for `{braces}`, `"quotes"` and `\` line
//! continuation. Anything that is not one of the two commands is ignored,
//! which skips `proc`, `set`, `addLanguage` and the HTML help pages that
//! `deutsch.tcl` carries.

use std::collections::BTreeMap;

/// Which Scid command a token came from. The two share no namespace: Scid
/// keeps `menuText` in `menuLabel`/`helpMessage` and `translate` in `tr`, and
/// `checklangs.tcl` compares them as `command:name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// A menu entry label (`menuText`).
    MenuText,
    /// The status-bar help of a menu entry (the fifth word of `menuText`).
    MenuHelp,
    /// A general message (`translate`).
    Translate,
}

impl Kind {
    /// The prefix used in the exported tables, so the three namespaces stay
    /// apart in one flat `token -> text` map.
    pub(crate) fn prefix(self) -> &'static str {
        match self {
            Kind::MenuText => "menu",
            Kind::MenuHelp => "help",
            Kind::Translate => "tr",
        }
    }
}

/// One entry of a catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The Scid tag (`FileNew`, `Apply`).
    pub(crate) tag: String,
    /// Which command defined it.
    pub(crate) kind: Kind,
    /// The translated text.
    pub(crate) text: String,
}

impl Entry {
    /// `menu:FileNew`, the key used in the exported table.
    pub(crate) fn token(&self) -> String {
        format!("{}:{}", self.kind.prefix(), self.tag)
    }
}

/// Everything a single catalog defines, in file order.
#[derive(Debug, Default)]
pub(crate) struct Catalog {
    /// The entries, in the order the file defines them.
    pub(crate) entries: Vec<Entry>,
    /// Entries whose language letter did not match the one asked for.
    pub(crate) foreign_letters: usize,
    /// `token -> text`, last definition winning, as Tcl would leave it.
    pub(crate) by_token: BTreeMap<String, String>,
}

/// Reads a decoded catalog, keeping the commands whose language letter is
/// `letter`. Malformed commands are skipped, never fatal.
pub(crate) fn parse(source: &str, letter: &str) -> Catalog {
    let mut catalog = Catalog::default();
    for words in commands(source) {
        let Some(command) = words.first() else {
            continue;
        };
        let kind_of_first = match command.as_str() {
            "menuText" => Kind::MenuText,
            "translate" => Kind::Translate,
            _ => continue,
        };
        // `menuText L tag label underline [help]`, `translate L tag message`.
        let (Some(lang), Some(tag), Some(text)) = (words.get(1), words.get(2), words.get(3)) else {
            continue;
        };
        if lang != letter {
            catalog.foreign_letters += 1;
            continue;
        }
        catalog.push(Entry {
            tag: tag.clone(),
            kind: kind_of_first,
            text: text.clone(),
        });
        if kind_of_first == Kind::MenuText
            && let Some(help) = words.get(5)
            && !help.trim().is_empty()
        {
            catalog.push(Entry {
                tag: tag.clone(),
                kind: Kind::MenuHelp,
                text: help.clone(),
            });
        }
    }
    catalog
}

impl Catalog {
    fn push(&mut self, entry: Entry) {
        self.by_token.insert(entry.token(), entry.text.clone());
        self.entries.push(entry);
    }

    /// The number of distinct tokens.
    pub(crate) fn len(&self) -> usize {
        self.by_token.len()
    }
}

/// Splits a script into commands, each already split into words.
fn commands(source: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        at = skip_separators(&chars, at);
        if at >= chars.len() {
            break;
        }
        if chars[at] == '#' {
            at = skip_line(&chars, at);
            continue;
        }
        let mut words = Vec::new();
        while at < chars.len() && !is_command_end(chars[at]) {
            if chars[at] == '\\' && chars.get(at + 1) == Some(&'\n') {
                at += 2;
                continue;
            }
            if chars[at].is_whitespace() {
                at += 1;
                continue;
            }
            let (word, next) = read_word(&chars, at);
            words.push(word);
            at = next;
        }
        if !words.is_empty() {
            // Every catalog wraps its commands in `proc setLanguage_X {} {...}`,
            // so the body is one braced word holding a whole script. Expand it
            // instead of treating it as data.
            if words[0] == "proc"
                && let Some(body) = words.get(3)
            {
                out.extend(commands(body));
            } else {
                out.push(words);
            }
        }
        at = skip_line_end(&chars, at);
    }
    out
}

fn is_command_end(c: char) -> bool {
    c == '\n' || c == ';'
}

fn skip_separators(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() {
        match chars[at] {
            '\\' if chars.get(at + 1) == Some(&'\n') => at += 2,
            c if c.is_whitespace() || c == ';' => at += 1,
            _ => break,
        }
    }
    at
}

fn skip_line(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() {
        if chars[at] == '\\' && chars.get(at + 1).is_some() {
            at += 2;
            continue;
        }
        if chars[at] == '\n' {
            return at + 1;
        }
        at += 1;
    }
    at
}

fn skip_line_end(chars: &[char], at: usize) -> usize {
    if at < chars.len() { at + 1 } else { at }
}

/// Reads one word, returning it and the index just after it.
fn read_word(chars: &[char], at: usize) -> (String, usize) {
    match chars[at] {
        '{' => read_braced(chars, at),
        '"' => read_quoted(chars, at),
        _ => read_bare(chars, at),
    }
}

/// `{...}`: literal, except that a backslash-newline becomes a space and that
/// `\{` and `\}` do not change the nesting depth.
fn read_braced(chars: &[char], at: usize) -> (String, usize) {
    let mut text = String::new();
    let mut depth = 0_u32;
    let mut i = at;
    while i < chars.len() {
        match chars[i] {
            '\\' if chars.get(i + 1) == Some(&'\n') => {
                text.push(' ');
                i += 2;
                // Tcl folds the leading whitespace of the next line too.
                while chars.get(i).is_some_and(|c| *c == ' ' || *c == '\t') {
                    i += 1;
                }
                continue;
            }
            '\\' if chars.get(i + 1).is_some_and(|c| *c == '{' || *c == '}') => {
                text.push('\\');
                text.push(chars[i + 1]);
                i += 2;
                continue;
            }
            '{' => {
                depth += 1;
                if depth > 1 {
                    text.push('{');
                }
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return (text, i + 1);
                }
                text.push('}');
            }
            c => text.push(c),
        }
        i += 1;
    }
    // Unterminated brace: keep what was read rather than fail.
    (text, chars.len())
}

/// `"..."`: backslash escapes apply.
fn read_quoted(chars: &[char], at: usize) -> (String, usize) {
    let mut text = String::new();
    let mut i = at + 1;
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                if let Some(&next) = chars.get(i + 1) {
                    text.push_str(&unescape(next));
                    i += 2;
                    continue;
                }
                i += 1;
            }
            '"' => return (text, i + 1),
            c => {
                text.push(c);
                i += 1;
            }
        }
    }
    (text, chars.len())
}

fn read_bare(chars: &[char], at: usize) -> (String, usize) {
    let mut text = String::new();
    let mut i = at;
    while i < chars.len() {
        match chars[i] {
            '\\' if chars.get(i + 1) == Some(&'\n') => break,
            '\\' => {
                if let Some(&next) = chars.get(i + 1) {
                    text.push_str(&unescape(next));
                    i += 2;
                    continue;
                }
                i += 1;
            }
            c if c.is_whitespace() || c == ';' => break,
            c => {
                text.push(c);
                i += 1;
            }
        }
    }
    (text, i)
}

fn unescape(c: char) -> String {
    match c {
        'n' => "\n".to_owned(),
        't' => "\t".to_owned(),
        'r' => "\r".to_owned(),
        '\n' => " ".to_owned(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(catalog: &Catalog) -> Vec<(String, String)> {
        catalog
            .entries
            .iter()
            .map(|e| (e.token(), e.text.clone()))
            .collect()
    }

    #[test]
    fn reads_a_menu_entry_with_label_and_help() {
        let catalog = parse(
            "menuText E FileNew \"New\" 0 {Create a new Scid database}\n",
            "E",
        );
        assert_eq!(
            texts(&catalog),
            vec![
                ("menu:FileNew".to_owned(), "New".to_owned()),
                (
                    "help:FileNew".to_owned(),
                    "Create a new Scid database".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_menu_entry_without_help_yields_one_token() {
        let catalog = parse("menuText E File \"File\" 0\n", "E");
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog.by_token["menu:File"], "File");
    }

    #[test]
    fn reads_translate_commands() {
        let catalog = parse("translate E Apply {Apply}\n", "E");
        assert_eq!(catalog.by_token["tr:Apply"], "Apply");
    }

    #[test]
    fn joins_a_command_continued_with_a_backslash() {
        let source =
            "menuText E FileBookmarksAdd \"Add Bookmark\" 0 \\\n  {Bookmark the current game}\n";
        let catalog = parse(source, "E");
        assert_eq!(
            catalog.by_token["help:FileBookmarksAdd"],
            "Bookmark the current game"
        );
    }

    #[test]
    fn a_braced_word_may_span_lines() {
        let source = "translate E Long {first line\nsecond line}\n";
        let catalog = parse(source, "E");
        assert_eq!(catalog.by_token["tr:Long"], "first line\nsecond line");
    }

    #[test]
    fn a_backslash_newline_inside_braces_becomes_one_space() {
        let source = "translate E Wrapped {first \\\n      second}\n";
        let catalog = parse(source, "E");
        assert_eq!(catalog.by_token["tr:Wrapped"], "first  second");
    }

    #[test]
    fn nested_braces_are_kept() {
        let catalog = parse("translate E Nested {a {b} c}\n", "E");
        assert_eq!(catalog.by_token["tr:Nested"], "a {b} c");
    }

    #[test]
    fn comments_and_other_commands_are_ignored() {
        let source = "# menuText E Ghost \"Ghost\" 0\nset x 1\naddLanguage E English 0\ntranslate E Real {Real}\n";
        let catalog = parse(source, "E");
        assert_eq!(catalog.len(), 1);
        assert!(catalog.by_token.contains_key("tr:Real"));
    }

    #[test]
    fn the_body_of_a_proc_is_parsed_as_a_script() {
        // Every catalog looks like this; without expanding the body the whole
        // file would be read as one opaque string.
        let source = "addLanguage E English 0\n\nproc setLanguage_E {} {\n\n# File menu:\nmenuText E File \"File\" 0\ntranslate E Apply {Apply}\n\n}\n";
        let catalog = parse(source, "E");
        assert_eq!(catalog.len(), 2);
        assert_eq!(catalog.by_token["menu:File"], "File");
        assert_eq!(catalog.by_token["tr:Apply"], "Apply");
    }

    #[test]
    fn commands_of_another_language_are_counted_and_skipped() {
        let catalog = parse(
            "translate D Apply {Anwenden}\ntranslate E Apply {Apply}\n",
            "E",
        );
        assert_eq!(catalog.foreign_letters, 1);
        assert_eq!(catalog.len(), 1);
    }

    #[test]
    fn a_truncated_command_is_skipped_without_panicking() {
        for source in [
            "translate\n",
            "translate E\n",
            "translate E Tag\n",
            "menuText E Tag \"unterminated\n",
            "translate E Tag {unterminated",
            "translate E Tag {a\\",
        ] {
            drop(parse(source, "E"));
        }
    }

    #[test]
    fn a_semicolon_ends_a_command() {
        let catalog = parse("translate E A {a} ; translate E B {b}\n", "E");
        assert_eq!(catalog.len(), 2);
    }

    #[test]
    fn the_last_definition_of_a_token_wins() {
        let catalog = parse("translate E A {first}\ntranslate E A {second}\n", "E");
        assert_eq!(catalog.by_token["tr:A"], "second");
        assert_eq!(catalog.entries.len(), 2);
    }

    #[test]
    fn an_empty_help_message_is_not_a_token() {
        let catalog = parse("menuText B FileSavePgn \"Salvar Pgn...\" 0 {}\n", "B");
        assert_eq!(catalog.len(), 1);
        assert!(!catalog.by_token.contains_key("help:FileSavePgn"));
    }
}
