# MyChess user manual

MyChess is a program for keeping, studying and analyzing chess games, for Linux, Windows and macOS. It is a modern reimplementation of Scid vs PC, with a game database, an opening tree, engines, training and online play.

## How to use this manual

If you have never used a chess program with a database, start with [First steps](01-primeiros-passos.md) and read the chapters in order. If you already know Scid vs PC, go straight to the subject you need: every chapter stands on its own and opens with a summary of what it covers.

A few things to keep in mind while reading:

- **Names in bold** are the exact texts on screen: menus, buttons, fields and messages. `Ctrl+Z` and other texts in a monospace font are keys or text you type. On macOS, `Ctrl` is the `Cmd` key.
- **Menu > Item** is a menu path. **File > Open...** means: open the **File** menu and choose **Open...**.
- Lines that start with *Status:* warn you that a feature **is not finished yet**. A feature without that line is ready. MyChess is under development, and this manual does not promise what does not exist yet.
- Technical terms (PGN, FEN, ECO, UCI, SI4...) are explained in the [Glossary](14-glossario.md).
- The links take you to another chapter or section.

## Chapters

1. [First steps](01-primeiros-passos.md): what MyChess is, the main window, the `MyChess` folder and how to open your first database.
2. [The board and the game](02-tabuleiro-e-partida.md): playing moves, walking through the game, variations, comments, annotation symbols, undo, copy and paste, setting up a position and Chess960.
3. [Databases](03-bancos-de-dados.md): opening and importing databases and PGN, the game list, the filter, the columns, bookmarks, export and copying between databases.
4. [Searches](04-buscas.md): finding games by position, by material, by a sequence of moves, by tactics and patterns, and saving searches.
5. [Openings](05-aberturas.md): the opening tree, Polyglot books, ECO and the masks.
6. [Engines and analysis](06-engines-e-analise.md): registering engines, analyzing, annotating games, the game report and the tablebases.
7. [Playing](07-jogar.md): playing the computer, tournaments between engines, Lichess, FICS, electronic boards and sounds.
8. [Training](08-treinar.md): tactics training, calculation of variations, the opening trainer and endgame training.
9. [Players and tournaments](09-jogadores-e-torneios.md): the finders, player information, name correction, the crosstable, statistics and the piece tracker.
10. [Maintenance and reports](10-manutencao-e-relatorios.md): compacting and sorting databases, opening and player reports, EPD files, merging games and export.
11. [Appearance and preferences](11-aparencia-e-preferencias.md): theme, colors, pieces, board, ribbon menu, language and panels.
12. [Keyboard shortcuts](12-atalhos-de-teclado.md): the complete list, by subject.
13. [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md): common questions and what to do about an error.
14. [Glossary](14-glossario.md): what the terms mean.

## Shortcuts to the most common questions

- Open a database or a PGN: [First steps](01-primeiros-passos.md).
- Find every game that went through a position: [Searches](04-buscas.md).
- See what is played in an opening position: [Openings](05-aberturas.md).
- Analyze with Stockfish: [Engines and analysis](06-engines-e-analise.md).
- Play the computer: [Playing](07-jogar.md).
- Import a large PGN: [Databases](03-bancos-de-dados.md).
- An error message appeared: [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md).

## About this manual

This manual comes with the program. You can read it in the project repository, in the `assets/manual` folder, and you should be able to open it inside the program, from the **Help** menu.

The manual opens in its own window, with the table of contents at the side: use **Help > Manual** or the `F1` key, which opens the chapter for what you are doing.

The manual describes the version of MyChess that is under development; some parts change as the program grows.
