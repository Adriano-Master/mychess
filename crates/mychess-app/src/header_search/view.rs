//! A ready-to-draw snapshot of the header search window. It holds values the
//! front-end can name (no `mychess-db` types, D4730).

use std::path::PathBuf;

use mychess_db::si4::bytes_to_string;
use mychess_db::{GameSource, Tri};

use super::message::{
    FieldErrorKind, FlagChoice, GameEndChoice, HeaderField, HeaderFlag, HeaderResult,
    HeaderSearchNotice, HeaderSummary, HeaderTitle,
};
use super::{HeaderForm, HeaderSearchUi};
use crate::advanced_search::SearchOp;
use crate::bases::{BaseKind, Bases};

/// The common ranges of ECO codes of the Scid (`chooseEcoRange`), as
/// `(first, last, name)`; the name is the suffix of the Fluent key
/// `header-search-eco-<name>` (D4706).
const ECO_PRESETS: [(&str, &str, &str); 59] = [
    ("A04", "A09", "reti"),
    ("A10", "A39", "english"),
    ("A40", "A49", "d4-nf6-misc"),
    ("A45l", "A45z", "trompowsky"),
    ("A51", "A52", "budapest"),
    ("A53", "A55", "old-indian"),
    ("A57", "A59", "benko-gambit"),
    ("A60", "A79", "modern-benoni"),
    ("A80", "A99", "dutch"),
    ("B00", "C99", "e4"),
    ("B01", "B01", "scandinavian"),
    ("B02", "B05", "alekhine"),
    ("B07", "B09", "pirc"),
    ("B10", "B19", "caro-kann"),
    ("B12i", "B12z", "caro-kann-advance"),
    ("B20", "B99", "sicilian"),
    ("B22", "B22", "sicilian-alapin"),
    ("B23", "B26", "sicilian-closed"),
    ("B30", "B39", "sicilian-nc6"),
    ("B40", "B49", "sicilian-e6"),
    ("B60", "B69", "sicilian-rauzer"),
    ("B70", "B79", "sicilian-dragon"),
    ("B80", "B89", "sicilian-scheveningen"),
    ("B90", "B99", "sicilian-najdorf"),
    ("C00", "C19", "french"),
    ("C02", "C02", "french-advance"),
    ("C03", "C09", "french-tarrasch"),
    ("C15", "C19", "french-winawer"),
    ("C20", "C99", "open-game"),
    ("C25", "C29", "vienna"),
    ("C30", "C39", "kings-gambit"),
    ("C42", "C43", "russian-game"),
    ("C44", "C49", "open-game-nc6"),
    ("C50", "C59", "italian-two-knights"),
    ("C60", "C99", "spanish"),
    ("C68", "C69", "spanish-exchange"),
    ("C80", "C83", "spanish-open"),
    ("C84", "C99", "spanish-closed"),
    ("D00", "D99", "queens-pawn"),
    ("D10", "D19", "slav"),
    ("D20", "D29", "qga"),
    ("D30", "D69", "qgd"),
    ("D35", "D36", "qgd-exchange"),
    ("D43", "D49", "semi-slav"),
    ("D50", "D69", "qgd-bg5"),
    ("D60", "D69", "qgd-orthodox"),
    ("D70", "D99", "grunfeld"),
    ("D85", "D89", "grunfeld-exchange"),
    ("D96", "D99", "grunfeld-russian"),
    ("E00", "E09", "catalan"),
    ("E02", "E05", "catalan-open"),
    ("E06", "E09", "catalan-closed"),
    ("E12", "E19", "queens-indian"),
    ("E20", "E59", "nimzo-indian"),
    ("E32", "E39", "nimzo-indian-classical"),
    ("E40", "E59", "nimzo-indian-rubinstein"),
    ("E60", "E99", "kings-indian"),
    ("E80", "E89", "kings-indian-samisch"),
    ("E90", "E99", "kings-indian-main-line"),
];

/// A range of the list that "Choose..." of the ECO shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcoPreset {
    /// First code.
    pub min: &'static str,
    /// Last code.
    pub max: &'static str,
    /// The suffix of the Fluent key of the name.
    pub name: &'static str,
}

/// The list of ranges of the window (index of
/// [`HeaderSearchMessage::ApplyEcoPreset`](super::HeaderSearchMessage)).
pub fn eco_presets() -> impl Iterator<Item = EcoPreset> {
    ECO_PRESETS
        .iter()
        .map(|(min, max, name)| EcoPreset { min, max, name })
}

/// A flag of the section of flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagView {
    /// The flag.
    pub flag: HeaderFlag,
    /// The choice.
    pub choice: FlagChoice,
    /// For a custom flag, `"<description> (n)"` if the database has a
    /// description; the front-end writes "Custom n" when it is `None` (D4712).
    pub label: Option<String>,
}

/// The suggestions of the name completion for a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestionView {
    /// The field.
    pub field: HeaderField,
    /// The names with their counts, at most `MAX_NAME_MATCHES`.
    pub names: Vec<(String, u32)>,
}

/// What the header search window draws.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderSearchView {
    fields: Vec<String>,
    /// The fields the search cannot use.
    pub errors: Vec<(HeaderField, FieldErrorKind)>,
    /// The date of the minimum field as the search reads it (`None` while
    /// the text is not a date), D4704.
    pub date_min_effective: Option<String>,
    /// The date of the maximum field as the search reads it.
    pub date_max_effective: Option<String>,
    /// "Ignore colors".
    pub ignore_colors: bool,
    /// The title toggles of White, in the order of [`HeaderTitle::ALL`].
    pub white_titles: [bool; 8],
    /// The title toggles of Black.
    pub black_titles: [bool; 8],
    /// The toggles are usable only with a spelling file loaded (D4709).
    pub titles_enabled: bool,
    /// Results accepted: 1-0, draw, 0-1, none.
    pub results: [bool; 4],
    /// "Games with no ECO?".
    pub include_no_eco: bool,
    /// White to move at the end.
    pub end_white: bool,
    /// Black to move at the end.
    pub end_black: bool,
    /// How the game ends.
    pub game_end: GameEndChoice,
    /// "Initial comment".
    pub pre_comment: bool,
    /// "Final comment".
    pub post_comment: bool,
    /// "Ignore case".
    pub ignore_case: bool,
    /// The flags, in the order of [`HeaderFlag::ALL`].
    pub flags: Vec<FlagView>,
    /// The section of flags is open.
    pub flags_open: bool,
    /// The operation on the filter.
    pub op: SearchOp,
    /// "Search" is enabled: a database with games, a form without errors and
    /// no search running (D4703).
    pub can_start: bool,
    /// Games done and games to do, while a search runs.
    pub running: Option<(u64, u64)>,
    /// How the last search went.
    pub summary: Option<HeaderSummary>,
    /// The last remark.
    pub notice: Option<HeaderSearchNotice>,
    /// The suggestions of the field being typed in.
    pub suggestions: Option<SuggestionView>,
    /// The folder of the saved searches, where "Open..." should start.
    pub saved_dir: Option<PathBuf>,
}

impl HeaderSearchView {
    /// The text of a field.
    pub fn text(&self, field: HeaderField) -> &str {
        let index = HeaderField::ALL
            .iter()
            .position(|f| *f == field)
            .unwrap_or(0);
        self.fields.get(index).map_or("", String::as_str)
    }

    /// Why a field is not accepted, if it is not.
    pub fn error(&self, field: HeaderField) -> Option<FieldErrorKind> {
        self.errors
            .iter()
            .find(|(f, _)| *f == field)
            .map(|(_, k)| *k)
    }

    /// Whether a result is accepted.
    pub fn result(&self, result: HeaderResult) -> bool {
        let index = match result {
            HeaderResult::WhiteWins => 0,
            HeaderResult::Draw => 1,
            HeaderResult::BlackWins => 2,
            HeaderResult::Unknown => 3,
        };
        self.results.get(index).copied().unwrap_or(false)
    }
}

fn titles(set: mychess_db::TitleSet) -> [bool; 8] {
    HeaderTitle::ALL.map(|t| set.contains(t.bit()))
}

fn date_text(form: &HeaderForm, field: HeaderField) -> Option<String> {
    form.effective_date(field).map(|d| d.to_string())
}

/// The descriptions of the custom flags of the current database.
fn custom_labels(bases: &Bases) -> [Option<String>; 6] {
    let mut out: [Option<String>; 6] = Default::default();
    let Some(slot) = bases
        .slot(bases.current())
        .filter(|s| s.kind == BaseKind::Si4)
    else {
        return out;
    };
    let Some(db) = slot.source.try_read() else {
        return out;
    };
    for (n, (label, desc)) in out
        .iter_mut()
        .zip(GameSource::header(&*db).custom_flag_descriptions())
        .enumerate()
    {
        let text = bytes_to_string(desc);
        let text = text.trim();
        if !text.is_empty() {
            *label = Some(format!("{text} ({})", n + 1));
        }
    }
    out
}

impl HeaderSearchUi {
    pub(crate) fn build_view(
        &self,
        op: SearchOp,
        bases: &Bases,
        spelling_loaded: bool,
        saved_dir: Option<PathBuf>,
    ) -> HeaderSearchView {
        let form = &self.form;
        let labels = custom_labels(bases);
        let games = bases
            .slot(bases.current())
            .is_some_and(|s| !s.needs_reload && s.total() > 0);
        let flags = HeaderFlag::ALL
            .iter()
            .map(|flag| FlagView {
                flag: *flag,
                choice: match form.flags.get(flag.bit()) {
                    Tri::Yes => FlagChoice::Yes,
                    Tri::No => FlagChoice::No,
                    Tri::Both => FlagChoice::Both,
                },
                label: flag
                    .custom_number()
                    .and_then(|n| labels.get(n - 1).cloned().flatten()),
            })
            .collect();
        HeaderSearchView {
            fields: HeaderField::ALL
                .iter()
                .map(|f| form.text(*f).to_owned())
                .collect(),
            errors: self.errors.iter().map(|e| (e.field, e.kind)).collect(),
            date_min_effective: date_text(form, HeaderField::DateMin),
            date_max_effective: date_text(form, HeaderField::DateMax),
            ignore_colors: form.ignore_colors,
            white_titles: titles(form.white_titles),
            black_titles: titles(form.black_titles),
            titles_enabled: spelling_loaded,
            results: [
                form.results.white,
                form.results.draw,
                form.results.black,
                form.results.none,
            ],
            include_no_eco: form.include_no_eco,
            end_white: form.end_white,
            end_black: form.end_black,
            game_end: form.game_end,
            pre_comment: form.pre_comment,
            post_comment: form.post_comment,
            ignore_case: form.ignore_case,
            flags,
            flags_open: self.flags_open,
            op,
            can_start: games && self.errors.is_empty() && self.running.is_none(),
            running: self.progress(),
            summary: self.summary.clone(),
            notice: self.issue.clone(),
            suggestions: self
                .suggestions
                .as_ref()
                .map(|(field, names)| SuggestionView {
                    field: *field,
                    names: names.iter().map(|m| (m.name.clone(), m.count)).collect(),
                }),
            saved_dir,
        }
    }
}
