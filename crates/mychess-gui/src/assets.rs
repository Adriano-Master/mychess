//! Assets embedded in the binary: Fluent files, fonts and piece SVGs.

use mychess_app::Language;

/// Expands to the `(file name, contents)` pairs of the Fluent files stored in
/// `assets/i18n/<tag>/`. The list of files is written once, here: every
/// language has the same files (a test checks the folders against it).
macro_rules! ftl_files {
    ($tag:literal) => {
        ftl_files!(@list $tag, [
        "common",
        "menu",
        "board",
        "panes",
        "status",
        "dialogs",
        "notation",
        "comment",
        "gameinfo",
        "header",
        "setup",
        "prompt",
        "nav",
        "keys",
        "pieces",
        "players",
        "appearance",
        "games",
        "bookmarks",
        "engines",
        "analysis",
        "graph",
        "tree",
        "book",
        "annotate",
        "play",
        "opening_trainer",
        "calvar",
        "tablebase",
        "sound",
        "eboard",
        "tactics",
        "tournament",
        "online",
        "arena",
        "fics",
        "eco",
        "advanced_search",
        "header_search",
        "pattern_search",
        "crosstab",
        "stats",
        "ptracker",
        "player_tools",
        "epd",
        "merge",
        "maint",
        "oprep",
        "preport",
        "export",
        "manual",
        "start"
        ])
    };
    (@list $tag:literal, [$($name:literal),+ $(,)?]) => {
        &[$((
            concat!($name, ".ftl"),
            include_str!(concat!("../../../assets/i18n/", $tag, "/", $name, ".ftl")),
        )),+]
    };
}

/// `(file name, contents)` of every Fluent file of a language. The `match` has
/// no wildcard: a language added to the table without a row here does not
/// compile.
pub(crate) fn ftl_sources(language: Language) -> &'static [(&'static str, &'static str)] {
    match language {
        Language::EnUs => ftl_files!("en-US"),
        Language::PtBr => ftl_files!("pt-BR"),
        Language::EsEs => ftl_files!("es-ES"),
        Language::FrFr => ftl_files!("fr-FR"),
    }
}

/// Noto Sans Regular (SIL OFL 1.1, see `assets/LICENSES.md`).
pub(crate) const NOTO_SANS_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");
/// Noto Sans Bold.
pub(crate) const NOTO_SANS_BOLD: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Bold.ttf");
/// Noto Sans Math: arrows and operators of the NAG symbols (SIL OFL 1.1).
pub(crate) const NOTO_SANS_MATH: &[u8] =
    include_bytes!("../../../assets/fonts/NotoSansMath-Regular.ttf");
/// Noto Sans Symbols 2: the geometric and braille NAG symbols (SIL OFL 1.1).
pub(crate) const NOTO_SANS_SYMBOLS2: &[u8] =
    include_bytes!("../../../assets/fonts/NotoSansSymbols2-Regular.ttf");

/// Expands to the twelve `(file stem, SVG bytes)` pairs of the piece set
/// stored in `assets/pieces/<set>/`, in the order white then black, king,
/// queen, rook, bishop, knight, pawn (the index order of `PieceSet`).
macro_rules! piece_files {
    ($set:literal) => {
        [
            (
                "wK",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wK.svg")),
            ),
            (
                "wQ",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wQ.svg")),
            ),
            (
                "wR",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wR.svg")),
            ),
            (
                "wB",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wB.svg")),
            ),
            (
                "wN",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wN.svg")),
            ),
            (
                "wP",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/wP.svg")),
            ),
            (
                "bK",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bK.svg")),
            ),
            (
                "bQ",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bQ.svg")),
            ),
            (
                "bR",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bR.svg")),
            ),
            (
                "bB",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bB.svg")),
            ),
            (
                "bN",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bN.svg")),
            ),
            (
                "bP",
                include_bytes!(concat!("../../../assets/pieces/", $set, "/bP.svg")),
            ),
        ]
    };
}

/// The files of a piece set: `(file stem, SVG bytes)` for the 12 pieces.
pub(crate) type PieceFiles = [(&'static str, &'static [u8]); 12];

/// Colin M.L. Burnett's set (GPL-2.0-or-later, see `assets/LICENSES.md`).
pub(crate) const CBURNETT: PieceFiles = piece_files!("cburnett");
/// Armando Hernandez Marroquin's Merida (GPL-2.0-or-later).
pub(crate) const MERIDA: PieceFiles = piece_files!("merida");
/// Alexis Luengas' Chessnut (Apache-2.0).
pub(crate) const CHESSNUT: PieceFiles = piece_files!("chessnut");
/// `RhosGFX` (CC0-1.0).
pub(crate) const RHOSGFX: PieceFiles = piece_files!("rhosgfx");
/// Maurizio Monge's Fantasy (MIT).
pub(crate) const FANTASY: PieceFiles = piece_files!("fantasy");
/// Maurizio Monge's Spatial (MIT).
pub(crate) const SPATIAL: PieceFiles = piece_files!("spatial");
/// Maurizio Monge's Celtic (MIT).
pub(crate) const CELTIC: PieceFiles = piece_files!("celtic");
/// Maxime Chupin's `MPChess` (GPL-3.0-or-later).
pub(crate) const MPCHESS: PieceFiles = piece_files!("mpchess");

/// Expands to the `(file stem, SVG bytes)` pairs of the Lucide icons stored
/// in `assets/icons/lucide/` (ISC and MIT, see `assets/LICENSES.md`), in the
/// order of the `Icon` enum.
macro_rules! lucide_files {
    ($($name:literal),+ $(,)?) => {
        [$((
            $name,
            include_bytes!(concat!("../../../assets/icons/lucide/", $name, ".svg")).as_slice(),
        )),+]
    };
}

/// Number of embedded icons.
pub(crate) const ICON_COUNT: usize = 107;

/// The Lucide icons: `(file stem, SVG bytes)`.
pub(crate) const LUCIDE_ICONS: [(&str, &[u8]); ICON_COUNT] = lucide_files!(
    "chevron-first",
    "chevron-left",
    "play",
    "pause",
    "chevron-right",
    "chevron-last",
    "arrow-down-up",
    "undo-2",
    "redo-2",
    "git-branch-plus",
    "corner-left-up",
    "git-fork",
    "flask-conical",
    "ellipsis",
    "sliders-horizontal",
    "copy",
    "save",
    "user-round",
    "grip-vertical",
    "search",
    "list-filter",
    "rotate-ccw",
    "arrow-left-right",
    "list-x",
    "list-checks",
    "columns-3",
    "chevron-up",
    "chevron-down",
    "trash",
    "x",
    "eye",
    "download",
    "zoom-in",
    "zoom-out",
    "file-plus",
    "folder-open",
    "clock",
    "bookmark",
    "bookmark-plus",
    "settings-2",
    "database",
    "eraser",
    "lock",
    "arrow-right",
    "arrow-left",
    "save-all",
    "file-down",
    "log-out",
    "clipboard-copy",
    "clipboard-paste",
    "import",
    "square-pen",
    "scissors",
    "message-square-off",
    "git-branch",
    "arrow-left-to-line",
    "arrow-right-to-line",
    "skip-back",
    "step-back",
    "step-forward",
    "skip-forward",
    "hash",
    "info",
    "bot",
    "trophy",
    "list-ordered",
    "sun-moon",
    "palette",
    "layout-grid",
    "crown",
    "grid-3x3",
    "scale",
    "users",
    "scroll-text",
    "circle-dot",
    "highlighter",
    "target",
    "pen-line",
    "timer",
    "chart-bar",
    "gauge",
    "move-up-right",
    "layout-panel-left",
    "layout-template",
    "panel-bottom",
    "languages",
    "ruler",
    "cpu",
    "zap",
    "wand-sparkles",
    "activity",
    "chart-line",
    "network",
    "file-text",
    "plug",
    "swords",
    "inbox",
    "unplug",
    "lock-open",
    "upload",
    "flag",
    "rotate-cw",
    "git-merge",
    "star",
    "star-off",
    "book-open",
    "maximize",
);

/// The chapters of the manual in a language, in the order of
/// `mychess_app::manual::CHAPTER_FILES`; `None` when the language has no
/// manual yet (spec M9-5, D4054, D4063), and then
/// `windows::manual::texts::chapter_texts` walks the fallback chain of D4063.
/// The manual is a separate translation from the interface (spec M9-10): a
/// language of the table may have every `.ftl` and no manual, as es-ES does.
pub(crate) fn manual_chapters(language: Language) -> Option<&'static [&'static str; 15]> {
    match language {
        Language::EnUs => Some(&[
            include_str!("../../../assets/manual/en-US/00-indice.md"),
            include_str!("../../../assets/manual/en-US/01-primeiros-passos.md"),
            include_str!("../../../assets/manual/en-US/02-tabuleiro-e-partida.md"),
            include_str!("../../../assets/manual/en-US/03-bancos-de-dados.md"),
            include_str!("../../../assets/manual/en-US/04-buscas.md"),
            include_str!("../../../assets/manual/en-US/05-aberturas.md"),
            include_str!("../../../assets/manual/en-US/06-engines-e-analise.md"),
            include_str!("../../../assets/manual/en-US/07-jogar.md"),
            include_str!("../../../assets/manual/en-US/08-treinar.md"),
            include_str!("../../../assets/manual/en-US/09-jogadores-e-torneios.md"),
            include_str!("../../../assets/manual/en-US/10-manutencao-e-relatorios.md"),
            include_str!("../../../assets/manual/en-US/11-aparencia-e-preferencias.md"),
            include_str!("../../../assets/manual/en-US/12-atalhos-de-teclado.md"),
            include_str!("../../../assets/manual/en-US/13-perguntas-frequentes.md"),
            include_str!("../../../assets/manual/en-US/14-glossario.md"),
        ]),
        Language::PtBr => Some(&[
            include_str!("../../../assets/manual/pt-BR/00-indice.md"),
            include_str!("../../../assets/manual/pt-BR/01-primeiros-passos.md"),
            include_str!("../../../assets/manual/pt-BR/02-tabuleiro-e-partida.md"),
            include_str!("../../../assets/manual/pt-BR/03-bancos-de-dados.md"),
            include_str!("../../../assets/manual/pt-BR/04-buscas.md"),
            include_str!("../../../assets/manual/pt-BR/05-aberturas.md"),
            include_str!("../../../assets/manual/pt-BR/06-engines-e-analise.md"),
            include_str!("../../../assets/manual/pt-BR/07-jogar.md"),
            include_str!("../../../assets/manual/pt-BR/08-treinar.md"),
            include_str!("../../../assets/manual/pt-BR/09-jogadores-e-torneios.md"),
            include_str!("../../../assets/manual/pt-BR/10-manutencao-e-relatorios.md"),
            include_str!("../../../assets/manual/pt-BR/11-aparencia-e-preferencias.md"),
            include_str!("../../../assets/manual/pt-BR/12-atalhos-de-teclado.md"),
            include_str!("../../../assets/manual/pt-BR/13-perguntas-frequentes.md"),
            include_str!("../../../assets/manual/pt-BR/14-glossario.md"),
        ]),
        // The interface is translated, the manual is not yet (spec M9-10):
        // the reader falls back to en-US.
        Language::EsEs | Language::FrFr => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use super::*;

    fn i18n_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n")
    }

    fn sorted_names(dir: &std::path::Path) -> BTreeSet<String> {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn language_table_and_i18n_folders_agree() {
        let folders: BTreeSet<String> = sorted_names(&i18n_dir())
            .into_iter()
            .filter(|name| i18n_dir().join(name).is_dir())
            .collect();
        let tags: BTreeSet<String> = Language::ALL
            .iter()
            .map(|language| language.tag().to_owned())
            .collect();
        assert_eq!(
            folders, tags,
            "assets/i18n folders (left) and the language table (right) must match"
        );
    }

    #[test]
    fn every_ftl_file_of_every_language_is_embedded() {
        for language in Language::ALL {
            let on_disk = sorted_names(&i18n_dir().join(language.tag()));
            let embedded: BTreeSet<String> = ftl_sources(language)
                .iter()
                .map(|(name, _)| (*name).to_owned())
                .collect();
            assert_eq!(on_disk, embedded, "{}", language.tag());
        }
    }
}
