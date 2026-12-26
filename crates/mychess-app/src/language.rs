//! The interface languages: one table that describes them all (spec M9-10,
//! D4883).
//!
//! Adding a language means adding one row to the `languages!` invocation
//! below, the Fluent files in `assets/i18n/<tag>/` and the `ftl_files!` row in
//! the GUI's `assets.rs`; the enums, the menu, the preference spelling and the
//! system detection all derive from the table. A GUI test fails when the
//! table and `assets/i18n/` disagree.

use serde::{Serialize, Serializer};

/// Expands the language table into [`Language`] and [`LanguagePref`].
macro_rules! languages {
    ($(
        $(#[$meta:meta])*
        $variant:ident {
            tag: $tag:literal,
            native: $native:literal,
            menu_key: $menu_key:literal,
            locales: [$($prefix:literal),+ $(,)?],
            decimal_comma: $comma:literal $(,)?
        }
    ),+ $(,)?) => {
        /// A language the interface is translated to.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Language {
            $($(#[$meta])* $variant),+
        }

        impl Language {
            /// Every language, in menu order.
            pub const ALL: [Language; [$(Language::$variant),+].len()] =
                [$(Language::$variant),+];

            /// The BCP 47 tag, also the name of the folder in
            /// `assets/i18n/` and the value stored in the preferences.
            pub fn tag(self) -> &'static str {
                match self { $(Language::$variant => $tag),+ }
            }

            /// The language written in itself (`Español`), shown in the menu.
            pub fn native_name(self) -> &'static str {
                match self { $(Language::$variant => $native),+ }
            }

            /// The Fluent key of the `View > Language` entry.
            pub fn menu_key(self) -> &'static str {
                match self { $(Language::$variant => $menu_key),+ }
            }

            /// The lower-case language subtags of the system locales that map
            /// to this language (`pt` for `pt_PT.UTF-8`).
            pub fn locale_prefixes(self) -> &'static [&'static str] {
                match self { $(Language::$variant => &[$($prefix),+]),+ }
            }

            /// Whether the decimal separator is a comma.
            pub fn decimal_comma(self) -> bool {
                match self { $(Language::$variant => $comma),+ }
            }
        }

        /// The language preference: follow the system or fix a language.
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub enum LanguagePref {
            /// Follow the operating system.
            #[default]
            System,
            $($(#[$meta])* $variant),+
        }

        impl LanguagePref {
            /// `System` followed by every language.
            pub const ALL: [LanguagePref; 1 + Language::ALL.len()] =
                [LanguagePref::System, $(LanguagePref::$variant),+];

            /// The language this preference fixes; `None` for `System`.
            pub fn language(self) -> Option<Language> {
                match self {
                    LanguagePref::System => None,
                    $(LanguagePref::$variant => Some(Language::$variant)),+
                }
            }
        }

        impl From<Language> for LanguagePref {
            fn from(language: Language) -> LanguagePref {
                match language { $(Language::$variant => LanguagePref::$variant),+ }
            }
        }
    };
}

impl Default for Language {
    /// en-US: the fallback, which has every key.
    fn default() -> Language {
        Language::EnUs
    }
}

languages! {
    /// English (United States), the fallback.
    EnUs {
        tag: "en-US",
        native: "English",
        menu_key: "menu-view-language-en-us",
        locales: ["en"],
        decimal_comma: false,
    },
    /// Portuguese (Brazil); any Portuguese locale maps here.
    PtBr {
        tag: "pt-BR",
        native: "Português (Brasil)",
        menu_key: "menu-view-language-pt-br",
        locales: ["pt"],
        decimal_comma: true,
    },
    /// Spanish (Spain); any Spanish locale maps here.
    EsEs {
        tag: "es-ES",
        native: "Español",
        menu_key: "menu-view-language-es-es",
        locales: ["es"],
        decimal_comma: true,
    },
    /// French (France); any French locale maps here.
    FrFr {
        tag: "fr-FR",
        native: "Français",
        menu_key: "menu-view-language-fr-fr",
        locales: ["fr"],
        decimal_comma: true,
    },
}

impl Language {
    /// The position in [`Language::ALL`], for a table with one entry per
    /// language (a cache cell, a counter) that needs no arm of its own.
    pub fn index(self) -> usize {
        Language::ALL
            .iter()
            .position(|language| *language == self)
            .unwrap_or_default()
    }

    /// The language with this BCP 47 tag (case-insensitive).
    pub fn from_tag(tag: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|language| language.tag().eq_ignore_ascii_case(tag.trim()))
    }
}

impl LanguagePref {
    /// The spelling stored in the preferences: `system` or the BCP 47 tag.
    pub fn as_str(self) -> &'static str {
        match self.language() {
            None => "system",
            Some(language) => language.tag(),
        }
    }

    /// Reads the stored spelling. `None` for an unknown tag (a preference
    /// from a newer version, a hand-edited file); the caller falls back to
    /// `System`, so the preferences as a whole are never refused.
    pub fn from_name(text: &str) -> Option<LanguagePref> {
        if text.trim().eq_ignore_ascii_case("system") {
            return Some(LanguagePref::System);
        }
        let found = Language::from_tag(text).map(LanguagePref::from);
        if found.is_none() {
            tracing::warn!(
                tag = text,
                "unknown interface language, following the system"
            );
        }
        found
    }

    /// The language to use, asking the system when needed.
    pub fn resolve(self) -> Language {
        match self.language() {
            Some(language) => language,
            None => language_from_locale(sys_locale::get_locale().as_deref()),
        }
    }
}

impl Serialize for LanguagePref {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Maps a system locale (`pt_BR.UTF-8`, `es_AR`, `fr-CA`, `de_CH@euro`...) to
/// a language by its language subtag, ignoring the region (D4886). No match
/// yields the default language (en-US).
pub fn language_from_locale(locale: Option<&str>) -> Language {
    let Some(raw) = locale else {
        return Language::default();
    };
    // Strip the POSIX encoding and modifier (`pt_BR.UTF-8@euro`), then keep
    // the language subtag.
    let base = raw.split(['.', '@']).next().unwrap_or_default();
    let subtag = base.split(['_', '-']).next().unwrap_or_default();
    let subtag = subtag.to_ascii_lowercase();
    Language::ALL
        .into_iter()
        .find(|language| language.locale_prefixes().contains(&subtag.as_str()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_unique_and_round_trip() {
        for language in Language::ALL {
            assert_eq!(Language::from_tag(language.tag()), Some(language));
            let pref = LanguagePref::from(language);
            assert_eq!(LanguagePref::from_name(pref.as_str()), Some(pref));
        }
        assert_eq!(LanguagePref::ALL.len(), Language::ALL.len() + 1);
    }

    #[test]
    fn preference_spelling_is_the_bcp47_tag() {
        assert_eq!(LanguagePref::System.as_str(), "system");
        assert_eq!(LanguagePref::PtBr.as_str(), "pt-BR");
        assert_eq!(LanguagePref::from_name("pt-br"), Some(LanguagePref::PtBr));
    }

    #[test]
    fn unknown_tag_is_not_recognised() {
        assert_eq!(LanguagePref::from_name("xx-YY"), None);
        assert_eq!(LanguagePref::from_name(""), None);
    }

    #[test]
    fn locale_matches_by_language_subtag() {
        for (locale, expected) in [
            ("pt_BR.UTF-8@euro", Language::PtBr),
            ("PT-br", Language::PtBr),
            ("pt", Language::PtBr),
            ("en_GB", Language::EnUs),
            ("de_DE.UTF-8", Language::EnUs),
            ("ptolemaic", Language::EnUs),
            ("", Language::EnUs),
            ("C", Language::EnUs),
        ] {
            assert_eq!(language_from_locale(Some(locale)), expected, "{locale}");
        }
        assert_eq!(language_from_locale(None), Language::EnUs);
    }
}
