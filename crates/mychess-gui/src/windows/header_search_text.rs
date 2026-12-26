//! The texts of the header search window ("General search"): chosen from the
//! state of the application, never written in the code (spec M3-10, D4750).
//! Pure functions, so the tests need no window.

use fluent_bundle::FluentArgs;
use mychess_app::{
    FieldErrorKind, FlagView, HeaderFlag, HeaderSearchNotice, HeaderSummary, HeaderTitle,
};

use crate::i18n::I18n;

/// The translated text of a remark about the header search.
pub fn notice_text(i18n: &I18n, notice: &HeaderSearchNotice) -> String {
    let mut args = FluentArgs::new();
    match notice {
        HeaderSearchNotice::Unreadable { count } => {
            args.set("count", i64::try_from(*count).unwrap_or(i64::MAX));
        }
        HeaderSearchNotice::Saved(name) => args.set("name", name.as_str()),
        HeaderSearchNotice::Opened { warnings } => {
            args.set("warnings", i64::try_from(*warnings).unwrap_or(i64::MAX));
        }
        _ => {}
    }
    i18n.tr_args(notice.message_key(), &args)
}

/// Whether a remark is a failure (drawn in the error colour).
pub fn is_failure(notice: &HeaderSearchNotice) -> bool {
    !matches!(
        notice,
        HeaderSearchNotice::Interrupted
            | HeaderSearchNotice::Unreadable { .. }
            | HeaderSearchNotice::Saved(_)
            | HeaderSearchNotice::Opened { .. }
    )
}

/// `N / M  (s,cc s)` with the decimal separator of the language (D342,
/// D4715); an empty filter says so (D4718).
pub fn summary_text(i18n: &I18n, summary: &HeaderSummary) -> String {
    let mut args = FluentArgs::new();
    args.set("matched", i64::from(summary.matched));
    args.set("total", i64::from(summary.start_count));
    args.set(
        "seconds",
        i18n.decimal(&format!("{:.2}", summary.elapsed.as_secs_f64())),
    );
    let key = if summary.is_empty() {
        "header-search-result-empty"
    } else {
        "header-search-result"
    };
    i18n.tr_args(key, &args)
}

/// The label of a flag. The labels of the 13 flags of the games and of the
/// custom ones are the ones of the maintenance window (D4752); only the three
/// properties are new.
pub fn flag_label(i18n: &I18n, flag: &FlagView) -> String {
    let key = match flag.flag {
        HeaderFlag::Start => "header-search-flag-start",
        HeaderFlag::Promotion => "header-search-flag-promotion",
        HeaderFlag::UnderPromotion => "header-search-flag-under-promotion",
        HeaderFlag::Deleted => "maint-flag-delete",
        HeaderFlag::WhiteOpening => "maint-flag-white-opening",
        HeaderFlag::BlackOpening => "maint-flag-black-opening",
        HeaderFlag::Middlegame => "maint-flag-middlegame",
        HeaderFlag::Endgame => "maint-flag-endgame",
        HeaderFlag::Novelty => "maint-flag-novelty",
        HeaderFlag::PawnStructure => "maint-flag-pawn-structure",
        HeaderFlag::Tactics => "maint-flag-tactics",
        HeaderFlag::Kingside => "maint-flag-kingside",
        HeaderFlag::Queenside => "maint-flag-queenside",
        HeaderFlag::Brilliancy => "maint-flag-brilliancy",
        HeaderFlag::Blunder => "maint-flag-blunder",
        HeaderFlag::User => "maint-flag-user",
        HeaderFlag::Custom1
        | HeaderFlag::Custom2
        | HeaderFlag::Custom3
        | HeaderFlag::Custom4
        | HeaderFlag::Custom5
        | HeaderFlag::Custom6 => {
            // `label` already holds "<description> (n)" when the base has one.
            if let Some(label) = &flag.label {
                return label.clone();
            }
            let mut args = FluentArgs::new();
            let number = flag.flag.custom_number().unwrap_or(1);
            args.set("number", i64::try_from(number).unwrap_or(1));
            return i18n.tr_args("maint-flag-custom", &args);
        }
    };
    i18n.tr(key)
}

/// The Fluent key of the message of a field that is not acceptable.
pub fn error_key(kind: FieldErrorKind) -> &'static str {
    match kind {
        FieldErrorKind::BadDate => "header-search-bad-date",
        FieldErrorKind::BadEco => "header-search-bad-eco",
        FieldErrorKind::OutOfRange => "header-search-out-of-range",
        _ => "header-search-not-a-number",
    }
}

/// The Fluent key of the name of a title.
pub fn title_key(title: HeaderTitle) -> &'static str {
    match title {
        HeaderTitle::Gm => "header-search-title-gm",
        HeaderTitle::Im => "header-search-title-im",
        HeaderTitle::Fm => "header-search-title-fm",
        HeaderTitle::Cm => "header-search-title-cm",
        HeaderTitle::Wgm => "header-search-title-wgm",
        HeaderTitle::Wim => "header-search-title-wim",
        HeaderTitle::Wfm => "header-search-title-wfm",
        HeaderTitle::None => "header-search-title-none",
    }
}

/// The Fluent key of the name of a range of ECO codes of the chooser (D4706).
pub fn eco_key(name: &str) -> String {
    format!("header-search-eco-{name}")
}
