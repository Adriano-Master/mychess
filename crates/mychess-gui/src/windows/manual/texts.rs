//! The embedded chapters and the index of their headings (spec M9-5, 4.7).

use std::sync::OnceLock;

use mychess_app::manual::{ManualIndex, SharedIndex};

use crate::assets::manual_chapters;
use crate::i18n::Language;

/// The chapters to show for a language of the interface, and whether they
/// are in another language (D4063): the language itself, then `en-US`, then
/// `pt-BR`. `None` only if no language has a manual.
///
/// `en-US` comes first since the M9-5d slice translated it: it is the
/// fallback of the interface texts too, so a language without a manual reads
/// it in the same language its missing messages fall back to. Before that
/// slice `pt-BR` was the only complete manual and led the chain.
#[must_use]
pub fn chapter_texts(language: Language) -> Option<(&'static [&'static str; 15], bool)> {
    if let Some(texts) = manual_chapters(language) {
        return Some((texts, false));
    }
    [Language::EnUs, Language::PtBr]
        .into_iter()
        .find_map(manual_chapters)
        .map(|texts| (texts, true))
}

/// The index of the headings for a language, built once. The text of the
/// chapters is static, so one index serves the whole session.
#[must_use]
pub fn shared_index(language: Language) -> SharedIndex {
    // One cell per language of the table, in the order of `Language::ALL`,
    // so that a language added to the table needs nothing here.
    static CELLS: [OnceLock<SharedIndex>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    let cell = &CELLS[language.index()];
    cell.get_or_init(|| {
        let (texts, fallback) =
            chapter_texts(language).map_or((&[][..], true), |(t, f)| (&t[..], f));
        SharedIndex::new(ManualIndex::build(texts, fallback))
    })
    .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both languages are translated since the M9-5d slice, so neither is a
    /// fallback. The chain itself only runs again when a language ships
    /// without a manual; the flag it sets is covered in `mychess-app`
    /// (`ManualIndex::build(.., true)` and `m9_5_manual_state.rs`).
    #[test]
    fn every_language_has_its_own_manual_and_none_is_a_fallback() {
        for language in [Language::EnUs, Language::PtBr] {
            let (texts, fallback) = chapter_texts(language).expect("a manual exists");
            assert!(!fallback, "{language:?}");
            assert_eq!(
                texts.len(),
                mychess_app::manual::CHAPTER_FILES.len(),
                "{language:?}"
            );
            assert!(!shared_index(language).get().is_fallback(), "{language:?}");
        }
    }

    #[test]
    fn the_index_of_a_language_is_built_once() {
        assert_eq!(shared_index(Language::PtBr), shared_index(Language::PtBr));
        assert_eq!(shared_index(Language::EnUs), shared_index(Language::EnUs));
        assert_ne!(shared_index(Language::PtBr), shared_index(Language::EnUs));
    }

    #[test]
    fn each_language_gets_its_own_texts() {
        let (en, _) = chapter_texts(Language::EnUs).expect("a manual exists");
        let (pt, _) = chapter_texts(Language::PtBr).expect("a manual exists");
        assert_ne!(en[0], pt[0], "the index chapter is the same in both");
    }
}
