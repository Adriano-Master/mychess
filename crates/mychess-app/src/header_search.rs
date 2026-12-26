//! The header search window, "General Search" of the Scid (spec
//! `docs/specs/m3-10-janela-busca-cabecalho.md`, slice b: the controller side
//! over `mychess_db::search_header`).
//!
//! - `message`: [`HeaderSearchMessage`], the answers of the search and the
//!   [`HeaderSearchNotice`] with its Fluent keys;
//! - `view`: [`HeaderSearchView`], a snapshot of the window without
//!   `mychess-db` types (D4730);
//! - `work`: what [`perform`](crate::perform) runs on a blocking thread.
//!
//! The flow itself (open, fields, start, answers, the first game, saved
//! searches) is in `state/header_search_flow.rs`. The search works on a copy
//! of the filter of the current slot and replaces it only when it ends; a
//! stop leaves the filter as it was (D4720, D328).
//!
//! Numbers and dates are kept as the text typed (D4730); [`HeaderSearchUi::query`]
//! is the only place that turns the form into a `mychess_db` query (D4731).

mod message;
mod view;
mod work;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::str::FromStr;

use mychess_core::{Eco, PartialDate};
use mychess_db::{
    EcoRange, FlagFilter, GameEndKind, HeaderSearch, MinMax, ResultSet, TitleSet, Tri,
    complete_max_date, complete_min_date,
};

pub use message::{
    FieldError, FieldErrorKind, FlagChoice, FlagGroup, GAME_NUMBER_SIZES, GameEndChoice,
    GameNumberPreset, HeaderDone, HeaderFailure, HeaderField, HeaderFlag, HeaderResult,
    HeaderSavedCommand, HeaderSavedFailure, HeaderSavedOutcome, HeaderSearchMessage,
    HeaderSearchNotice, HeaderSide, HeaderSummary, HeaderTitle,
};
pub use view::{EcoPreset, FlagView, HeaderSearchView, SuggestionView, eco_presets};

pub(crate) use work::{run_saved, run_search};

use crate::bases::{OpenControl, SharedSource, SlotId};
use crate::error::RequestId;
use crate::game_info::NameMatch;

/// The most elo the form takes (the engine's default maximum).
const MAX_ELO: u16 = 4000;
/// The most saved-search operations kept waiting behind the one in flight.
pub(crate) const SAVED_QUEUE_MAX: usize = 8;

/// A search in flight.
#[derive(Debug)]
pub(crate) struct Running {
    pub(crate) request: RequestId,
    /// The slot whose filter the search changes.
    pub(crate) slot: SlotId,
    /// The database searched; the answer is dropped if the slot no longer
    /// holds it.
    pub(crate) source: SharedSource,
    /// What the filter looked like when the search began, to notice a change
    /// under the search.
    pub(crate) len: u32,
    pub(crate) count: u32,
    pub(crate) control: OpenControl,
}

/// The saved-search operation in flight and what its answer needs.
#[derive(Debug)]
pub(crate) struct SavedPending {
    pub(crate) request: RequestId,
    /// The operation reads a file.
    pub(crate) open: bool,
}

/// The fields of the form, as typed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HeaderForm {
    texts: Vec<String>,
    pub(crate) ignore_colors: bool,
    pub(crate) white_titles: TitleSet,
    pub(crate) black_titles: TitleSet,
    pub(crate) results: ResultSet,
    pub(crate) include_no_eco: bool,
    pub(crate) end_white: bool,
    pub(crate) end_black: bool,
    pub(crate) game_end: GameEndChoice,
    pub(crate) pre_comment: bool,
    pub(crate) post_comment: bool,
    pub(crate) ignore_case: bool,
    pub(crate) flags: FlagFilter,
}

fn index(field: HeaderField) -> usize {
    HeaderField::ALL
        .iter()
        .position(|f| *f == field)
        .unwrap_or(0)
}

impl Default for HeaderForm {
    fn default() -> HeaderForm {
        HeaderForm::from_search(&HeaderSearch::default())
    }
}

impl HeaderForm {
    pub(crate) fn text(&self, field: HeaderField) -> &str {
        self.texts.get(index(field)).map_or("", String::as_str)
    }

    pub(crate) fn set_text(&mut self, field: HeaderField, text: String) {
        if let Some(slot) = self.texts.get_mut(index(field)) {
            *slot = text;
        }
    }

    /// The form that shows `search` (the defaults, a saved search, a `.sso`).
    pub(crate) fn from_search(search: &HeaderSearch) -> HeaderForm {
        let mut form = HeaderForm {
            texts: vec![String::new(); HeaderField::ALL.len()],
            ignore_colors: search.ignore_colors,
            white_titles: search.white_titles,
            black_titles: search.black_titles,
            results: search.results,
            include_no_eco: search.eco.is_none_or(|r| r.include_none),
            end_white: search.end_white_to_move,
            end_black: search.end_black_to_move,
            game_end: match search.game_end {
                GameEndKind::Any => GameEndChoice::Any,
                GameEndKind::Checkmate => GameEndChoice::Checkmate,
                GameEndKind::Stalemate => GameEndChoice::Stalemate,
            },
            pre_comment: search.pre_comment,
            post_comment: search.post_comment,
            ignore_case: search.ignore_case,
            flags: search.flags,
        };
        let mut put = |field, text: String| form.set_text(field, text);
        put(HeaderField::White, search.white.clone());
        put(HeaderField::Black, search.black.clone());
        put(HeaderField::Event, search.event.clone());
        put(HeaderField::Site, search.site.clone());
        put(HeaderField::Round, search.round.clone());
        put(HeaderField::WhiteEloMin, search.white_elo.min.to_string());
        put(HeaderField::WhiteEloMax, search.white_elo.max.to_string());
        put(HeaderField::BlackEloMin, search.black_elo.min.to_string());
        put(HeaderField::BlackEloMax, search.black_elo.max.to_string());
        put(HeaderField::DiffMin, search.elo_diff.min.to_string());
        put(HeaderField::DiffMax, search.elo_diff.max.to_string());
        put(HeaderField::DateMin, search.date.min.to_string());
        put(HeaderField::DateMax, search.date.max.to_string());
        if let Some(length) = search.length {
            put(HeaderField::LengthMin, length.min.to_string());
            put(HeaderField::LengthMax, length.max.to_string());
        }
        if let Some(eco) = search.eco {
            put(HeaderField::EcoMin, eco.min.to_string());
            put(HeaderField::EcoMax, eco.max.to_string());
        }
        put(
            HeaderField::GameNumberMin,
            search.game_number.min.to_string(),
        );
        put(
            HeaderField::GameNumberMax,
            search.game_number.max.to_string(),
        );
        put(HeaderField::ExtraTag, search.extra_tag.clone());
        put(HeaderField::ExtraTagValue, search.extra_tag_value.clone());
        for (field, text) in [HeaderField::Pgn1, HeaderField::Pgn2, HeaderField::Pgn3]
            .into_iter()
            .zip(&search.pgn_text)
        {
            put(field, text.clone());
        }
        form
    }

    /// The date of a field as the search will read it (D4704).
    pub(crate) fn effective_date(&self, field: HeaderField) -> Option<PartialDate> {
        let text = self.text(field).trim();
        if !text.is_empty() && !PartialDate::is_valid_str(text) {
            return None;
        }
        Some(if field == HeaderField::DateMin {
            complete_min_date(text)
        } else {
            complete_max_date(text)
        })
    }

    /// The query, or every field that is not acceptable (D4731).
    #[allow(clippy::too_many_lines)] // one flat list of fields reads best
    pub(crate) fn query(&self) -> Result<HeaderSearch, Vec<FieldError>> {
        let mut errors = Vec::new();
        let mut number = |field: HeaderField, default: i64, lo: i64, hi: i64| -> i64 {
            let text = self.text(field).trim();
            if text.is_empty() {
                return default;
            }
            match i64::from_str(text) {
                Ok(n) if (lo..=hi).contains(&n) => n,
                Ok(_) => {
                    errors.push(FieldError {
                        field,
                        kind: FieldErrorKind::OutOfRange,
                    });
                    default
                }
                Err(_) => {
                    // A number too long for `i64` is out of range, not text.
                    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
                    let kind = if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                        FieldErrorKind::OutOfRange
                    } else {
                        FieldErrorKind::NotANumber
                    };
                    errors.push(FieldError { field, kind });
                    default
                }
            }
        };
        let elo = i64::from(MAX_ELO);
        let word = |n: i64| u16::try_from(n).unwrap_or(0);
        let white_elo = MinMax::new(
            word(number(HeaderField::WhiteEloMin, 0, 0, elo)),
            word(number(HeaderField::WhiteEloMax, elo, 0, elo)),
        );
        let black_elo = MinMax::new(
            word(number(HeaderField::BlackEloMin, 0, 0, elo)),
            word(number(HeaderField::BlackEloMax, elo, 0, elo)),
        );
        let narrow = |n: i64| i32::try_from(n).unwrap_or(0);
        let elo_diff = MinMax::new(
            narrow(number(HeaderField::DiffMin, -elo, -elo, elo)),
            narrow(number(HeaderField::DiffMax, elo, -elo, elo)),
        );
        let length = if self.text(HeaderField::LengthMin).trim().is_empty()
            && self.text(HeaderField::LengthMax).trim().is_empty()
        {
            None
        } else {
            let top = i64::from(u16::MAX);
            Some(MinMax::new(
                word(number(HeaderField::LengthMin, 0, 0, top)),
                word(number(HeaderField::LengthMax, top, 0, top)),
            ))
        };
        let game_number = MinMax::new(
            number(HeaderField::GameNumberMin, 1, i64::MIN, i64::MAX),
            number(HeaderField::GameNumberMax, -1, i64::MIN, i64::MAX),
        );
        let mut date = |field| {
            self.effective_date(field).unwrap_or_else(|| {
                errors.push(FieldError {
                    field,
                    kind: FieldErrorKind::BadDate,
                });
                PartialDate::UNKNOWN
            })
        };
        let date = MinMax::new(date(HeaderField::DateMin), date(HeaderField::DateMax));
        let eco = self.eco_range(&mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(HeaderSearch {
            white: self.text(HeaderField::White).to_owned(),
            black: self.text(HeaderField::Black).to_owned(),
            event: self.text(HeaderField::Event).to_owned(),
            site: self.text(HeaderField::Site).to_owned(),
            round: self.text(HeaderField::Round).to_owned(),
            date,
            results: self.results,
            white_elo,
            black_elo,
            elo_diff,
            white_titles: self.white_titles,
            black_titles: self.black_titles,
            end_white_to_move: self.end_white,
            end_black_to_move: self.end_black,
            eco,
            length,
            game_number,
            ignore_colors: self.ignore_colors,
            op: HeaderSearch::default().op,
            flags: self.flags,
            extra_tag: self.text(HeaderField::ExtraTag).to_owned(),
            extra_tag_value: self.text(HeaderField::ExtraTagValue).to_owned(),
            pgn_text: [HeaderField::Pgn1, HeaderField::Pgn2, HeaderField::Pgn3]
                .into_iter()
                .map(|f| self.text(f))
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect(),
            ignore_case: self.ignore_case,
            game_end: match self.game_end {
                GameEndChoice::Any => GameEndKind::Any,
                GameEndChoice::Checkmate => GameEndKind::Checkmate,
                GameEndChoice::Stalemate => GameEndKind::Stalemate,
            },
            pre_comment: self.pre_comment,
            post_comment: self.post_comment,
        })
    }

    fn eco_range(&self, errors: &mut Vec<FieldError>) -> Option<EcoRange> {
        let (min, max) = (
            self.text(HeaderField::EcoMin).trim(),
            self.text(HeaderField::EcoMax).trim(),
        );
        if min.is_empty() && max.is_empty() && self.include_no_eco {
            return None;
        }
        let mut code = |field, text: &str, default: &str| {
            let text = if text.is_empty() { default } else { text };
            let parsed = Eco::from_str(text).ok();
            if parsed.is_none() {
                errors.push(FieldError {
                    field,
                    kind: FieldErrorKind::BadEco,
                });
            }
            parsed
        };
        let min = code(HeaderField::EcoMin, min, "A00");
        let max = code(HeaderField::EcoMax, max, "E99");
        Some(EcoRange {
            min: min?,
            max: max?,
            include_none: self.include_no_eco,
        })
    }
}

/// The state of the window of the header search (D4734).
#[derive(Debug, Default)]
pub struct HeaderSearchUi {
    pub(crate) open: bool,
    pub(crate) form: HeaderForm,
    /// The section of flags is open (only for the session, D4710).
    pub(crate) flags_open: bool,
    /// The fields of the form that cannot be used (kept up to date).
    pub(crate) errors: Vec<FieldError>,
    pub(crate) suggestions: Option<(HeaderField, Vec<NameMatch>)>,
    pub(crate) running: Option<Running>,
    pub(crate) progress: (u64, u64),
    pub(crate) summary: Option<HeaderSummary>,
    pub(crate) issue: Option<HeaderSearchNotice>,
    /// The "Year to today" request in flight.
    pub(crate) pending_today: Option<RequestId>,
    /// The saved-search operation in flight; one at a time (D4725).
    pub(crate) saved_op: Option<SavedPending>,
    /// The operations asked while one was in flight, in order (short).
    pub(crate) saved_queue: VecDeque<(Option<PathBuf>, HeaderSavedCommand)>,
}

impl HeaderSearchUi {
    /// Whether the window is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether a search is running.
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Games done and games to do of the search in flight.
    pub fn progress(&self) -> Option<(u64, u64)> {
        self.running.as_ref().map(|r| {
            let live = r.control.progress();
            if live == (0, 0) { self.progress } else { live }
        })
    }

    /// The query the form describes, or the fields that are not acceptable
    /// (D4731). The operation on the filter is [`HeaderSearch::default`]'s;
    /// the flow sets it from the preferences.
    ///
    /// # Errors
    ///
    /// Every field that is not a number, a date or an ECO code the search
    /// takes.
    pub fn query(&self) -> Result<HeaderSearch, Vec<FieldError>> {
        self.form.query()
    }

    /// Stops the search in flight, if any.
    pub(crate) fn cancel(&self) {
        if let Some(running) = &self.running {
            running.control.cancel();
        }
    }

    pub(crate) fn revalidate(&mut self) {
        self.errors = self.form.query().err().unwrap_or_default();
    }

    /// Puts a loaded search into the form.
    pub(crate) fn apply_search(&mut self, search: &HeaderSearch) {
        self.form = HeaderForm::from_search(search);
        self.suggestions = None;
        self.revalidate();
    }

    pub(crate) fn set_flag(&mut self, flag: HeaderFlag, choice: FlagChoice) {
        let tri = match choice {
            FlagChoice::Yes => Tri::Yes,
            FlagChoice::No => Tri::No,
            FlagChoice::Both => Tri::Both,
        };
        self.form.flags.set(flag.bit(), tri);
    }
}
