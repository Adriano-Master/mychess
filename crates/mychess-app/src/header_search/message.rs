//! The messages, notices and answers of the header search window (spec
//! `docs/specs/m3-10-janela-busca-cabecalho.md`, D4730-D4734).

use std::path::PathBuf;
use std::time::Duration;

use mychess_db::{Filter, HeaderSearch, MaterialSearch, SearchError, SearchReport};

use crate::advanced_search::SearchOp;
use crate::bases::SlotId;
use crate::error::RequestId;
use crate::game_info::NameKind;

/// A text field of the window. Numbers and dates are typed as text and
/// checked when the search starts (D4730).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeaderField {
    /// White player (with name completion).
    White,
    /// Black player (with name completion).
    Black,
    /// Event (with name completion).
    Event,
    /// Site (with name completion).
    Site,
    /// Round (with name completion).
    Round,
    /// Lowest Elo of White.
    WhiteEloMin,
    /// Highest Elo of White.
    WhiteEloMax,
    /// Lowest Elo of Black.
    BlackEloMin,
    /// Highest Elo of Black.
    BlackEloMax,
    /// Smallest Elo difference.
    DiffMin,
    /// Largest Elo difference.
    DiffMax,
    /// Earliest date.
    DateMin,
    /// Latest date.
    DateMax,
    /// Fewest half moves.
    LengthMin,
    /// Most half moves.
    LengthMax,
    /// First ECO code.
    EcoMin,
    /// Last ECO code.
    EcoMax,
    /// First game number.
    GameNumberMin,
    /// Last game number.
    GameNumberMax,
    /// Name of the extra tag.
    ExtraTag,
    /// Value of the extra tag.
    ExtraTagValue,
    /// First text the PGN must contain.
    Pgn1,
    /// Second text the PGN must contain.
    Pgn2,
    /// Third text the PGN must contain.
    Pgn3,
}

impl HeaderField {
    /// Every field.
    pub const ALL: [HeaderField; 24] = [
        HeaderField::White,
        HeaderField::Black,
        HeaderField::Event,
        HeaderField::Site,
        HeaderField::Round,
        HeaderField::WhiteEloMin,
        HeaderField::WhiteEloMax,
        HeaderField::BlackEloMin,
        HeaderField::BlackEloMax,
        HeaderField::DiffMin,
        HeaderField::DiffMax,
        HeaderField::DateMin,
        HeaderField::DateMax,
        HeaderField::LengthMin,
        HeaderField::LengthMax,
        HeaderField::EcoMin,
        HeaderField::EcoMax,
        HeaderField::GameNumberMin,
        HeaderField::GameNumberMax,
        HeaderField::ExtraTag,
        HeaderField::ExtraTagValue,
        HeaderField::Pgn1,
        HeaderField::Pgn2,
        HeaderField::Pgn3,
    ];

    /// The kind of name the field completes (D4708), if any.
    pub fn name_kind(self) -> Option<NameKind> {
        match self {
            HeaderField::White | HeaderField::Black => Some(NameKind::Player),
            HeaderField::Event => Some(NameKind::Event),
            HeaderField::Site => Some(NameKind::Site),
            HeaderField::Round => Some(NameKind::Round),
            _ => None,
        }
    }

    /// A stable name, for ids of widgets and tests (`white`, `date-min`).
    pub fn id(self) -> &'static str {
        match self {
            HeaderField::White => "white",
            HeaderField::Black => "black",
            HeaderField::Event => "event",
            HeaderField::Site => "site",
            HeaderField::Round => "round",
            HeaderField::WhiteEloMin => "white-elo-min",
            HeaderField::WhiteEloMax => "white-elo-max",
            HeaderField::BlackEloMin => "black-elo-min",
            HeaderField::BlackEloMax => "black-elo-max",
            HeaderField::DiffMin => "diff-min",
            HeaderField::DiffMax => "diff-max",
            HeaderField::DateMin => "date-min",
            HeaderField::DateMax => "date-max",
            HeaderField::LengthMin => "length-min",
            HeaderField::LengthMax => "length-max",
            HeaderField::EcoMin => "eco-min",
            HeaderField::EcoMax => "eco-max",
            HeaderField::GameNumberMin => "game-number-min",
            HeaderField::GameNumberMax => "game-number-max",
            HeaderField::ExtraTag => "extra-tag",
            HeaderField::ExtraTagValue => "extra-tag-value",
            HeaderField::Pgn1 => "pgn-1",
            HeaderField::Pgn2 => "pgn-2",
            HeaderField::Pgn3 => "pgn-3",
        }
    }
}

/// Why a field is not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldErrorKind {
    /// Not a number.
    NotANumber,
    /// A number outside what the field takes.
    OutOfRange,
    /// Not a date (`header-search-bad-date`).
    BadDate,
    /// Not an ECO code.
    BadEco,
}

/// A field of the form the search cannot use (D4731).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldError {
    /// The field.
    pub field: HeaderField,
    /// What is wrong.
    pub kind: FieldErrorKind,
}

/// The three choices of a flag (Scid: Yes, No, Both).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FlagChoice {
    /// The game must have the flag.
    Yes,
    /// The game must not have it.
    No,
    /// No restriction.
    #[default]
    Both,
}

/// What a flag is about (the grouping of the window, D4711 and D4713).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagGroup {
    /// Properties of the game itself (start position, promotions).
    Property,
    /// The deletion mark.
    Deleted,
    /// The twelve flags of the game.
    Game,
    /// The six custom flags.
    Custom,
}

macro_rules! flags {
    ($( $(#[$m:meta])* $name:ident => $key:literal, $group:ident, $bit:ident; )+) => {
        /// A flag of the games the search can ask about. The engine knows 22
        /// (the bits of the SI4 index): the three the Scid also lists
        /// (comments, variations, annotations) have no bit and are left out.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum HeaderFlag { $( $(#[$m])* $name, )+ }

        impl HeaderFlag {
            /// Every flag, in the order of the window.
            pub const ALL: [HeaderFlag; 22] = [ $( HeaderFlag::$name, )+ ];

            /// The suffix of the Fluent key (`header-search-flag-<key>`).
            pub fn key(self) -> &'static str {
                match self { $( HeaderFlag::$name => $key, )+ }
            }

            /// The group of the flag.
            pub fn group(self) -> FlagGroup {
                match self { $( HeaderFlag::$name => FlagGroup::$group, )+ }
            }

            pub(crate) fn bit(self) -> mychess_db::si4::GameFlags {
                match self { $( HeaderFlag::$name => mychess_db::si4::GameFlags::$bit, )+ }
            }
        }
    };
}

flags! {
    /// The game starts from a position of its own.
    Start => "start", Property, START;
    /// The game has a promotion.
    Promotion => "promotion", Property, PROMOTION;
    /// The game has an under-promotion.
    UnderPromotion => "under-promotion", Property, UNDER_PROMOTION;
    /// Marked for deletion.
    Deleted => "deleted", Deleted, DELETE;
    /// White opening.
    WhiteOpening => "white-opening", Game, WHITE_OPENING;
    /// Black opening.
    BlackOpening => "black-opening", Game, BLACK_OPENING;
    /// Middlegame.
    Middlegame => "middlegame", Game, MIDDLEGAME;
    /// Endgame.
    Endgame => "endgame", Game, ENDGAME;
    /// Novelty.
    Novelty => "novelty", Game, NOVELTY;
    /// Pawn structure.
    PawnStructure => "pawn-structure", Game, PAWN_STRUCTURE;
    /// Tactics.
    Tactics => "tactics", Game, TACTICS;
    /// Play on the kingside.
    Kingside => "kingside", Game, KINGSIDE;
    /// Play on the queenside.
    Queenside => "queenside", Game, QUEENSIDE;
    /// Brilliancy.
    Brilliancy => "brilliancy", Game, BRILLIANCY;
    /// Blunder.
    Blunder => "blunder", Game, BLUNDER;
    /// User flag.
    User => "user", Game, USER;
    /// Custom flag 1.
    Custom1 => "custom-1", Custom, CUSTOM1;
    /// Custom flag 2.
    Custom2 => "custom-2", Custom, CUSTOM2;
    /// Custom flag 3.
    Custom3 => "custom-3", Custom, CUSTOM3;
    /// Custom flag 4.
    Custom4 => "custom-4", Custom, CUSTOM4;
    /// Custom flag 5.
    Custom5 => "custom-5", Custom, CUSTOM5;
    /// Custom flag 6.
    Custom6 => "custom-6", Custom, CUSTOM6;
}

impl HeaderFlag {
    /// Whether the three batch buttons change this flag (D4713).
    pub fn in_batch(self) -> bool {
        matches!(self.group(), FlagGroup::Game | FlagGroup::Custom)
    }

    /// The number (1 to 6) of a custom flag.
    pub fn custom_number(self) -> Option<usize> {
        HeaderFlag::ALL
            .iter()
            .filter(|f| f.group() == FlagGroup::Custom)
            .position(|f| *f == self)
            .map(|i| i + 1)
    }
}

/// A FIDE title, or none (D4709).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeaderTitle {
    /// Grandmaster.
    Gm,
    /// International master.
    Im,
    /// FIDE master.
    Fm,
    /// Candidate master.
    Cm,
    /// Woman grandmaster.
    Wgm,
    /// Woman international master.
    Wim,
    /// Woman FIDE master.
    Wfm,
    /// No title.
    None,
}

impl HeaderTitle {
    /// The eight toggles, in the order of the window.
    pub const ALL: [HeaderTitle; 8] = [
        HeaderTitle::Gm,
        HeaderTitle::Im,
        HeaderTitle::Fm,
        HeaderTitle::Cm,
        HeaderTitle::Wgm,
        HeaderTitle::Wim,
        HeaderTitle::Wfm,
        HeaderTitle::None,
    ];

    pub(crate) fn bit(self) -> mychess_db::TitleSet {
        use mychess_db::TitleSet;
        match self {
            HeaderTitle::Gm => TitleSet::GM,
            HeaderTitle::Im => TitleSet::IM,
            HeaderTitle::Fm => TitleSet::FM,
            HeaderTitle::Cm => TitleSet::CM,
            HeaderTitle::Wgm => TitleSet::WGM,
            HeaderTitle::Wim => TitleSet::WIM,
            HeaderTitle::Wfm => TitleSet::WFM,
            HeaderTitle::None => TitleSet::NONE,
        }
    }
}

/// A result the search accepts or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeaderResult {
    /// 1-0.
    WhiteWins,
    /// Draw.
    Draw,
    /// 0-1.
    BlackWins,
    /// No result.
    Unknown,
}

/// How the game ends (D4706 neighbours: Scid `sGameEnd`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameEndChoice {
    /// Any ending.
    #[default]
    Any,
    /// Checkmate.
    Checkmate,
    /// Stalemate.
    Stalemate,
}

/// The side to move at the end of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeaderSide {
    /// White.
    White,
    /// Black.
    Black,
}

/// The shortcuts of the game number (D4707).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameNumberPreset {
    /// `1..-1`.
    All,
    /// `1..N`.
    First(u32),
    /// `-N..-1`.
    Last(u32),
}

/// The sizes the first/last menus offer (Scid: `header.tcl`).
pub const GAME_NUMBER_SIZES: [u32; 7] = [10, 50, 100, 500, 1000, 5000, 10000];

/// What the window of the header search can be asked (D4733).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum HeaderSearchMessage {
    /// Opens the window; with it open, nothing changes (D4701).
    Open,
    /// Closes the window; a search in flight is stopped (D4719).
    Close,
    /// Types in a field.
    SetText(HeaderField, String),
    /// Takes a suggestion of the name completion for the field.
    AcceptSuggestion(HeaderField, String),
    /// "Ignore colors".
    SetIgnoreColors(bool),
    /// A title toggle of White or Black (`white == true` for White).
    SetTitle {
        /// Whose title.
        white: bool,
        /// Which.
        title: HeaderTitle,
        /// Accepted or not.
        on: bool,
    },
    /// A result toggle.
    SetResult(HeaderResult, bool),
    /// "Games with no ECO?".
    SetIncludeNoEco(bool),
    /// Fills the ECO fields with a range of the list of the window (index in
    /// [`eco_presets`](super::eco_presets)); the other fields are not touched
    /// (D4706).
    ApplyEcoPreset(usize),
    /// A side to move at the end of the game.
    SetEndSide(HeaderSide, bool),
    /// "Game end".
    SetGameEnd(GameEndChoice),
    /// A shortcut of the game number.
    SetGameNumbers(GameNumberPreset),
    /// "Initial comment".
    SetPreComment(bool),
    /// "Final comment".
    SetPostComment(bool),
    /// "Ignore case" of the PGN text.
    SetIgnoreCase(bool),
    /// One flag.
    SetFlag(HeaderFlag, FlagChoice),
    /// The batch buttons: the 12 game flags and the 6 custom ones (D4713).
    SetAllFlags(FlagChoice),
    /// Opens or closes the section of flags (D4710).
    ToggleFlags,
    /// The operation on the filter (D4714).
    SetOp(SearchOp),
    /// "Defaults": every field, but not the operation nor the section of
    /// flags (D4717).
    Defaults,
    /// "Year to today": asks for the date (D4705).
    YearToToday,
    /// Searches.
    Start,
    /// Stops the search in flight.
    Stop,
    /// A tick of the front-end while a search runs.
    Progress,
    /// Answer of the search (see [`Effect::HeaderSearch`](crate::Effect)).
    Finished {
        /// The request.
        request: RequestId,
        /// The new filter and the report, or why it could not run.
        result: Result<Box<HeaderDone>, HeaderFailure>,
    },
    /// The search was stopped; the filter was not changed.
    Cancelled {
        /// The request.
        request: RequestId,
    },
    /// Saves the search under a name (D4722).
    Save(String),
    /// Reads a `.toml` or `.sso` file into the window (D4723).
    OpenFile(PathBuf),
    /// Answer of a saved-search operation.
    SavedDone {
        /// The request.
        request: RequestId,
        /// What happened.
        result: Result<HeaderSavedOutcome, HeaderSavedFailure>,
    },
}

/// The result of a search that ran to the end.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderDone {
    /// The filter after the search (the copy that was searched).
    pub filter: Filter,
    /// The report of the search.
    pub report: SearchReport,
}

/// Why a search did not produce a filter.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum HeaderFailure {
    /// The engine refused the search.
    Search(SearchError),
    /// The search thread failed.
    Internal,
}

/// The line under the form: how the last search went (D4715).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderSummary {
    /// The slot whose filter changed.
    pub slot: SlotId,
    /// Games in the filter now.
    pub matched: u32,
    /// Games in the filter before (AND) or in the database (the others).
    pub start_count: u32,
    /// Time spent.
    pub elapsed: Duration,
    /// Games that could not be read.
    pub unreadable: u64,
}

impl HeaderSummary {
    /// Whether no game matched (the line says "empty", D4718).
    pub fn is_empty(&self) -> bool {
        self.matched == 0
    }
}

/// What a saved-search operation asks for.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum HeaderSavedCommand {
    /// Save a search (replacing one with the same name).
    Save(Box<mychess_db::SavedSearch>),
    /// Read a `.toml` or `.sso` file.
    OpenFile(PathBuf),
}

/// What a saved-search operation did.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum HeaderSavedOutcome {
    /// A search was saved.
    Saved(String),
    /// A header search was read.
    Opened {
        /// The search.
        search: Box<HeaderSearch>,
        /// Statements of a `.sso` that were ignored.
        warnings: usize,
    },
    /// A material `.sso` was read: it belongs to the advanced searches
    /// (D4724).
    Material {
        /// The search.
        search: Box<MaterialSearch>,
        /// Statements that were ignored.
        warnings: usize,
    },
}

/// Why a saved-search operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeaderSavedFailure {
    /// The name is not acceptable.
    InvalidName,
    /// The file is not a search the program understands.
    InvalidFile,
    /// A `.sso` of a kind that is not known (D4724).
    UnsupportedType,
    /// A file operation failed.
    Io,
    /// The work thread failed.
    Internal,
}

impl HeaderSavedFailure {
    pub(crate) fn from_error(error: &mychess_db::SavedSearchError) -> HeaderSavedFailure {
        use mychess_db::SavedSearchError as E;
        match error {
            E::InvalidName { .. } | E::InvalidDate { .. } => HeaderSavedFailure::InvalidName,
            E::Io { .. } | E::TooLarge { .. } => HeaderSavedFailure::Io,
            E::UnsupportedSearchType { .. } => HeaderSavedFailure::UnsupportedType,
            _ => HeaderSavedFailure::InvalidFile,
        }
    }
}

/// A remark about the header search for the status bar or the line of the
/// window. The front-end has a Fluent message for each key.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeaderSearchNotice {
    /// A field of the form is not valid.
    InvalidForm,
    /// There is no database to search.
    NoDatabase,
    /// The database has no games.
    EmptyDatabase,
    /// The database or its filter changed while the search ran: the answer
    /// was dropped.
    Stale,
    /// The search was stopped; the filter is as it was.
    Interrupted,
    /// Some games could not be read; they did not match.
    Unreadable {
        /// How many.
        count: u64,
    },
    /// The search failed for a reason that is not the user's.
    Failed,
    /// There is no folder for the saved searches.
    NoSavedFolder,
    /// A search was saved.
    Saved(String),
    /// The name of a saved search is not acceptable.
    InvalidSavedName,
    /// A saved search could not be written.
    SavedFailed,
    /// A file was read; `warnings` statements were ignored.
    Opened {
        /// How many statements were ignored.
        warnings: usize,
    },
    /// A file could not be read.
    OpenFailed,
    /// A `.sso` file of a kind that is not known.
    UnsupportedType,
}

impl HeaderSearchNotice {
    /// The Fluent key of the message.
    pub fn message_key(&self) -> &'static str {
        match self {
            HeaderSearchNotice::InvalidForm => "header-search-notice-invalid-form",
            HeaderSearchNotice::NoDatabase => "header-search-notice-no-database",
            HeaderSearchNotice::EmptyDatabase => "header-search-notice-empty-database",
            HeaderSearchNotice::Stale => "header-search-notice-stale",
            HeaderSearchNotice::Interrupted => "header-search-notice-interrupted",
            HeaderSearchNotice::Unreadable { .. } => "header-search-notice-unreadable",
            HeaderSearchNotice::Failed => "header-search-notice-failed",
            HeaderSearchNotice::NoSavedFolder => "header-search-notice-no-saved-folder",
            HeaderSearchNotice::Saved(_) => "header-search-notice-saved",
            HeaderSearchNotice::InvalidSavedName => "header-search-notice-invalid-saved-name",
            HeaderSearchNotice::SavedFailed => "header-search-notice-saved-failed",
            HeaderSearchNotice::Opened { .. } => "header-search-notice-opened",
            HeaderSearchNotice::OpenFailed => "header-search-notice-open-failed",
            HeaderSearchNotice::UnsupportedType => "header-search-notice-unsupported-type",
        }
    }
}
