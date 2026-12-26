//! `cargo xtask i18n-import`: reads the Scid vs PC language catalogs and
//! reports how much of the MyChess Fluent keys they can cover.
//!
//! This task never writes inside `reference/`, and never fails on malformed
//! input: a catalog that cannot be parsed yields zero tokens and a warning.
//!
//! Spec: `docs/specs/m9-10-idiomas-do-scid.md` (D4900-D4939).
//!
//! What it does:
//!
//! 1. decodes each `tcl/lang/<catalog>.tcl` from the encoding Scid declares
//!    for it in `tcl/language.tcl` (`langTable`);
//! 2. extracts the `token -> text` table of each catalog and writes it as TSV;
//! 3. matches the MyChess en-US Fluent units against `english.tcl` by folded
//!    text, which is the only bridge between the two key spaces, and reports
//!    per locale how many matched tokens each catalog actually translates.

mod encoding;
mod ftl;
mod tcl;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use encoding::Encoding;

/// One Scid language catalog, as declared by `tcl/language.tcl` (`langTable`)
/// and `tcl/lang/langList.tcl`.
///
/// `tag` is the BCP 47 tag the MyChess locale would use. `sr-Latn` is not a
/// guess: `serbian.tcl` is written in Latin script ("Srpski meni za SCID vs
/// PC"), and Chinese is Simplified ("文件", "数据库"), hence `zh-CN`.
struct ScidLanguage {
    /// The file stem under `tcl/lang/`.
    file: &'static str,
    /// The one-letter code Scid uses in every command of the catalog.
    letter: &'static str,
    /// The encoding of the file on disk.
    encoding: Encoding,
    /// The BCP 47 tag the MyChess locale directory would use.
    tag: &'static str,
}

/// Every catalog but `english.tcl`, which is the source side of the match.
const LANGUAGES: &[ScidLanguage] = &[
    lang("chinese", "Z", Encoding::Utf8, "zh-CN"),
    lang("czech", "C", Encoding::Iso8859_2, "cs-CZ"),
    lang("deutsch", "D", Encoding::Utf8, "de-DE"),
    lang("finnish", "L", Encoding::Iso8859_1, "fi-FI"),
    lang("francais", "F", Encoding::Iso8859_1, "fr-FR"),
    lang("greek", "G", Encoding::Utf8, "el-GR"),
    lang("hungary", "H", Encoding::Iso8859_2, "hu-HU"),
    lang("italian", "I", Encoding::Utf8, "it-IT"),
    lang("nederlan", "N", Encoding::Iso8859_1, "nl-NL"),
    lang("norsk", "O", Encoding::Utf8, "nb-NO"),
    lang("polish", "P", Encoding::Utf8, "pl-PL"),
    lang("portbr", "B", Encoding::Iso8859_1, "pt-BR"),
    lang("port", "U", Encoding::Iso8859_1, "pt-PT"),
    lang("russian", "R", Encoding::Utf8, "ru-RU"),
    lang("serbian", "Y", Encoding::Cp1250, "sr-Latn"),
    lang("spanish", "S", Encoding::Iso8859_1, "es-ES"),
    lang("swedish", "W", Encoding::Iso8859_1, "sv-SE"),
    lang("turkish", "T", Encoding::Utf8, "tr-TR"),
];

const fn lang(
    file: &'static str,
    letter: &'static str,
    encoding: Encoding,
    tag: &'static str,
) -> ScidLanguage {
    ScidLanguage {
        file,
        letter,
        encoding,
        tag,
    }
}

/// Runs the task: `root` is the workspace root.
pub(crate) fn run(root: &Path, out_dir: Option<&Path>) -> Result<(), String> {
    let lang_dir = root.join(crate::SCID_REFERENCE).join("tcl/lang");
    if !lang_dir.is_dir() {
        return Err(format!(
            "Scid language catalogs not found at {} (see docs/referencia-scid.md)",
            lang_dir.display()
        ));
    }
    let out_dir = out_dir.map_or_else(|| root.join("target/i18n-import"), Path::to_path_buf);

    let english = read_catalog(&lang_dir, "english", "E", Encoding::Utf8)?;
    println!(
        "english.tcl: {} tokens ({} entries)",
        english.len(),
        english.entries.len()
    );

    let locale_dir = root.join("assets/i18n/en-US");
    let locale = ftl::read_dir(&locale_dir)?;
    println!(
        "assets/i18n/en-US: {} messages, {} units (messages + attributes)",
        locale.messages.len(),
        locale.units.len()
    );
    if !locale.duplicates.is_empty() {
        println!("  warning: duplicated ids: {:?}", locale.duplicates);
    }

    let index = TextIndex::from_catalog(&english);
    let matches = match_units(&locale, &index);
    print_match_summary(&locale, &matches);

    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    write_tsv(&out_dir.join("english.tsv"), &english)?;
    write_matches(&out_dir.join("matched.tsv"), &locale, &matches)?;
    write_lines(
        &out_dir.join("unmatched.txt"),
        matches.unmatched.iter().map(String::as_str),
    )?;
    write_lines(
        &out_dir.join("unused-scid-tokens.txt"),
        english
            .by_token
            .keys()
            .filter(|token| !matches.covered_tokens.contains(*token))
            .map(String::as_str),
    )?;

    let mut rows = Vec::new();
    for language in LANGUAGES {
        let catalog = read_catalog(&lang_dir, language.file, language.letter, language.encoding)?;
        write_tsv(&out_dir.join(format!("{}.tsv", language.tag)), &catalog)?;
        rows.push(coverage(language, &catalog, &english, &matches));
    }
    print_coverage(&rows, matches.covered_tokens.len());
    write_report(&out_dir.join("coverage.tsv"), &rows)?;

    println!("\ntables and report written to {}", out_dir.display());
    Ok(())
}

fn read_catalog(
    dir: &Path,
    file: &str,
    letter: &str,
    enc: Encoding,
) -> Result<tcl::Catalog, String> {
    let path = dir.join(format!("{file}.tcl"));
    let bytes = std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let text = encoding::decode(&bytes, enc);
    if text.contains(char::REPLACEMENT_CHARACTER) {
        println!(
            "  warning: {}.tcl has bytes that are not valid {}",
            file,
            enc.name()
        );
    }
    Ok(tcl::parse(&text, letter))
}

/// `folded english text -> the Scid tokens that carry it`.
struct TextIndex {
    by_text: BTreeMap<String, Vec<String>>,
}

impl TextIndex {
    fn from_catalog(catalog: &tcl::Catalog) -> TextIndex {
        let mut by_text: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (token, text) in &catalog.by_token {
            let key = fold(text);
            if key.is_empty() {
                continue;
            }
            by_text.entry(key).or_default().push(token.clone());
        }
        TextIndex { by_text }
    }

    fn tokens_for(&self, text: &str) -> Option<&[String]> {
        self.by_text.get(&fold(text)).map(Vec::as_slice)
    }
}

/// Normalizes a user-visible string so that the same label written slightly
/// differently in the two projects still matches: case, surrounding space,
/// the ellipsis of a dialog-opening command, a trailing colon of a form
/// label, and the `&`/`_` mnemonic markers.
///
/// It deliberately does **not** strip inner punctuation: "Delete game?" and
/// "Delete game" are different questions.
fn fold(text: &str) -> String {
    let mut out = String::new();
    let mut last_was_space = true;
    for c in text.chars() {
        if c.is_whitespace() {
            if !last_was_space {
                out.push(' ');
                last_was_space = true;
            }
            continue;
        }
        if c == '&' || c == '_' {
            continue;
        }
        for lower in c.to_lowercase() {
            out.push(lower);
        }
        last_was_space = false;
    }
    let mut folded = out.trim().to_owned();
    for suffix in ["...", "\u{2026}", ":"] {
        while let Some(stripped) = folded.strip_suffix(suffix) {
            folded = stripped.trim_end().to_owned();
        }
    }
    folded
}

/// The outcome of matching the MyChess keys against `english.tcl`.
#[derive(Default)]
struct Matches {
    /// `our id -> the Scid token picked for it`.
    token_of: BTreeMap<String, String>,
    /// The distinct Scid tokens that at least one of our keys maps to.
    covered_tokens: BTreeSet<String>,
    /// Units with a placeable, which a flat Scid string cannot cover.
    with_placeable: usize,
    /// Units with a plural or gender selector.
    with_selector: usize,
    /// Plain-text units that matched no Scid token.
    unmatched: Vec<String>,
    /// Units whose text matched more than one Scid token, so the token had to
    /// be picked: the text is right, the context may not be.
    ambiguous: usize,
}

fn match_units(locale: &ftl::Locale, index: &TextIndex) -> Matches {
    let mut matches = Matches::default();
    for unit in &locale.units {
        if unit.has_selector() {
            matches.with_selector += 1;
        }
        if unit.has_placeable() {
            matches.with_placeable += 1;
            continue;
        }
        match index.tokens_for(&unit.text) {
            Some([first, rest @ ..]) => {
                if !rest.is_empty() {
                    matches.ambiguous += 1;
                }
                matches.token_of.insert(unit.id.clone(), first.clone());
                matches.covered_tokens.insert(first.clone());
            }
            _ => matches.unmatched.push(unit.id.clone()),
        }
    }
    matches
}

fn print_match_summary(locale: &ftl::Locale, matches: &Matches) {
    let total = locale.units.len();
    let plain = total - matches.with_placeable;
    println!("\nMatch of the MyChess en-US units against english.tcl");
    println!("  units in total ............... {total}");
    println!(
        "  with a placeable ............. {} ({})",
        matches.with_placeable,
        percent(matches.with_placeable, total)
    );
    println!(
        "    of those, with a selector .. {} (plural or gender)",
        matches.with_selector
    );
    println!("  plain text ................... {plain}");
    println!(
        "  matched a Scid token ......... {} ({} of all units, {} of the plain ones)",
        matches.token_of.len(),
        percent(matches.token_of.len(), total),
        percent(matches.token_of.len(), plain)
    );
    println!(
        "    of those, ambiguous ........ {} (the same text in several Scid tokens)",
        matches.ambiguous
    );
    println!(
        "  distinct Scid tokens used .... {}",
        matches.covered_tokens.len()
    );
    println!(
        "  unmatched plain-text units ... {}",
        matches.unmatched.len()
    );
}

/// What one catalog can deliver for the matched keys.
struct Coverage {
    tag: &'static str,
    file: &'static str,
    encoding: &'static str,
    tokens: usize,
    /// Matched tokens this catalog defines.
    present: usize,
    /// Of those, the ones whose text differs from the English one, that is,
    /// the ones actually translated.
    translated: usize,
}

fn coverage(
    language: &ScidLanguage,
    catalog: &tcl::Catalog,
    english: &tcl::Catalog,
    matches: &Matches,
) -> Coverage {
    let mut present = 0;
    let mut translated = 0;
    for token in &matches.covered_tokens {
        let Some(text) = catalog.by_token.get(token) else {
            continue;
        };
        present += 1;
        let same_as_english = english
            .by_token
            .get(token)
            .is_some_and(|en| fold(en) == fold(text));
        if !same_as_english {
            translated += 1;
        }
    }
    Coverage {
        tag: language.tag,
        file: language.file,
        encoding: language.encoding.name(),
        tokens: catalog.len(),
        present,
        translated,
    }
}

fn print_coverage(rows: &[Coverage], matched: usize) {
    println!("\nPer locale, over the {matched} matched Scid tokens");
    println!(
        "{:<8} {:<9} {:<10} {:>7} {:>8} {:>7} {:>11} {:>7}",
        "locale", "file", "encoding", "tokens", "present", "%", "translated", "%"
    );
    for row in rows {
        println!(
            "{:<8} {:<9} {:<10} {:>7} {:>8} {:>7} {:>11} {:>7}",
            row.tag,
            row.file,
            row.encoding,
            row.tokens,
            row.present,
            percent(row.present, matched),
            row.translated,
            percent(row.translated, matched),
        );
    }
}

/// A percentage with one decimal, computed in integer arithmetic so that no
/// cast can lose precision and no overflow is possible for plausible counts.
fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "-".to_owned();
    }
    let Some(scaled) = part.checked_mul(1000) else {
        return "?".to_owned();
    };
    let tenths = scaled / whole;
    format!("{}.{}%", tenths / 10, tenths % 10)
}

fn write_tsv(path: &Path, catalog: &tcl::Catalog) -> Result<(), String> {
    let mut text = String::from("token\ttext\n");
    for (token, value) in &catalog.by_token {
        let _ = writeln!(text, "{token}\t{}", escape_tsv(value));
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// `our id -> Scid token`, the input of every later translation slice.
fn write_matches(path: &Path, locale: &ftl::Locale, matches: &Matches) -> Result<(), String> {
    let mut text = String::from("ftl-id\tfile\tscid-token\ten-US text\n");
    for unit in &locale.units {
        let Some(token) = matches.token_of.get(&unit.id) else {
            continue;
        };
        let _ = writeln!(
            text,
            "{}\t{}\t{token}\t{}",
            unit.id,
            unit.file,
            escape_tsv(&unit.text)
        );
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn write_lines<'a>(path: &Path, lines: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut text = String::new();
    for line in lines {
        let _ = writeln!(text, "{line}");
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn write_report(path: &Path, rows: &[Coverage]) -> Result<(), String> {
    let mut text = String::from("locale\tfile\tencoding\ttokens\tpresent\ttranslated\n");
    for row in rows {
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{}\t{}\t{}",
            row.tag, row.file, row.encoding, row.tokens, row.present, row.translated
        );
    }
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// TSV has no quoting, so the separators are escaped instead.
fn escape_tsv(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Parses the task arguments: `--out <dir>`.
pub(crate) fn parse_args(args: &[String]) -> Result<Option<PathBuf>, String> {
    let mut out = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--out" => {
                let value = rest
                    .next()
                    .ok_or_else(|| "`--out` needs a directory".to_owned())?;
                out = Some(PathBuf::from(value));
            }
            other => return Err(format!("unknown argument `{other}` for i18n-import")),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_ignores_case_space_ellipsis_colon_and_mnemonics() {
        assert_eq!(fold("Save PGN..."), "save pgn");
        assert_eq!(fold("Save PGN\u{2026}"), "save pgn");
        assert_eq!(fold("  Save   PGN "), "save pgn");
        assert_eq!(fold("&Save"), "save");
        assert_eq!(fold("Player name:"), "player name");
        assert_eq!(fold("Save\nPGN"), "save pgn");
    }

    #[test]
    fn folding_keeps_inner_punctuation_apart() {
        assert_ne!(fold("Delete game?"), fold("Delete game"));
        assert_ne!(fold("White wins"), fold("Black wins"));
    }

    #[test]
    fn folding_an_empty_or_punctuation_only_string_is_empty() {
        assert_eq!(fold(""), "");
        assert_eq!(fold("   "), "");
        assert_eq!(fold("..."), "");
    }

    #[test]
    fn the_index_finds_a_token_by_its_english_text() {
        let english = tcl::parse(
            "translate E Apply {Apply}\nmenuText E FileNew \"New\" 0 {Create a new Scid database}\n",
            "E",
        );
        let index = TextIndex::from_catalog(&english);
        assert_eq!(index.tokens_for("apply").map(<[String]>::len), Some(1));
        assert_eq!(
            index.tokens_for("New\u{2026}"),
            Some(&["menu:FileNew".to_owned()][..])
        );
        assert_eq!(index.tokens_for("Nothing like this"), None);
    }

    #[test]
    fn units_with_placeables_are_never_matched() {
        let english = tcl::parse("translate E Games {Games}\n", "E");
        let index = TextIndex::from_catalog(&english);
        let locale = ftl::Locale {
            units: ftl::parse("a = Games\nb = { $n } Games\n", "x.ftl"),
            messages: vec!["a".to_owned(), "b".to_owned()],
            duplicates: Vec::new(),
        };
        let matches = match_units(&locale, &index);
        assert_eq!(matches.with_placeable, 1);
        assert_eq!(matches.token_of.len(), 1);
        assert_eq!(matches.token_of["a"], "tr:Games");
    }

    #[test]
    fn a_catalog_that_repeats_the_english_text_counts_as_present_not_translated() {
        let english = tcl::parse("translate E Elo {Elo}\ntranslate E Apply {Apply}\n", "E");
        let other = tcl::parse("translate D Elo {Elo}\ntranslate D Apply {Anwenden}\n", "D");
        let index = TextIndex::from_catalog(&english);
        let locale = ftl::Locale {
            units: ftl::parse("a = Elo\nb = Apply\n", "x.ftl"),
            messages: vec!["a".to_owned(), "b".to_owned()],
            duplicates: Vec::new(),
        };
        let matches = match_units(&locale, &index);
        let row = coverage(&LANGUAGES[2], &other, &english, &matches);
        assert_eq!(row.present, 2);
        assert_eq!(row.translated, 1);
    }

    #[test]
    fn a_missing_token_lowers_the_coverage() {
        let english = tcl::parse(
            "translate E Apply {Apply}\ntranslate E Close {Close}\n",
            "E",
        );
        let other = tcl::parse("translate D Apply {Anwenden}\n", "D");
        let index = TextIndex::from_catalog(&english);
        let locale = ftl::Locale {
            units: ftl::parse("a = Apply\nb = Close\n", "x.ftl"),
            messages: vec!["a".to_owned(), "b".to_owned()],
            duplicates: Vec::new(),
        };
        let matches = match_units(&locale, &index);
        let row = coverage(&LANGUAGES[2], &other, &english, &matches);
        assert_eq!(row.present, 1);
        assert_eq!(row.translated, 1);
    }

    #[test]
    fn percentages_do_not_divide_by_zero() {
        assert_eq!(percent(0, 0), "-");
        assert_eq!(percent(1, 2), "50.0%");
    }

    #[test]
    fn tsv_separators_are_escaped() {
        assert_eq!(escape_tsv("a\tb\nc"), "a\\tb\\nc");
        assert_eq!(escape_tsv("a\\b"), "a\\\\b");
    }

    #[test]
    fn arguments_are_parsed_or_rejected() {
        assert_eq!(parse_args(&[]), Ok(None));
        assert_eq!(
            parse_args(&["--out".to_owned(), "/tmp/x".to_owned()]),
            Ok(Some(PathBuf::from("/tmp/x")))
        );
        assert!(parse_args(&["--out".to_owned()]).is_err());
        assert!(parse_args(&["--what".to_owned()]).is_err());
    }

    #[test]
    fn every_language_has_a_distinct_letter_file_and_tag() {
        let mut letters: Vec<&str> = LANGUAGES.iter().map(|l| l.letter).collect();
        letters.sort_unstable();
        let count = letters.len();
        letters.dedup();
        assert_eq!(letters.len(), count, "duplicated language letter");
        assert_ne!(count, 0);

        let mut tags: Vec<&str> = LANGUAGES.iter().map(|l| l.tag).collect();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(tags.len(), count, "duplicated BCP 47 tag");

        let mut files: Vec<&str> = LANGUAGES.iter().map(|l| l.file).collect();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), count, "duplicated catalog file");
        assert!(
            !files.contains(&"english"),
            "english.tcl is the source side"
        );
    }
}
