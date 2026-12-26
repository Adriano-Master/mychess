# Keyboard shortcuts

**In this chapter:** the complete list of the keyboard shortcuts of MyChess, grouped by subject, with a tip on how to change them.

## How to read this list

In this manual, `Ctrl` means the **Ctrl** key on Linux and Windows and the **Cmd** key (⌘) on macOS. Every shortcut that uses `Ctrl` works that way; on macOS, read `Cmd` for `Ctrl`.

The shortcuts appear beside the menu entries. In the ribbon, they appear in the tooltip of the button.

Some keys, such as `Space`, the letters `V` and `Z` and the typing of moves, only work when the focus is **not** in a text box.

If a shortcut does nothing, the command may be unavailable at that moment (during an online game or with a dialog open, for instance).

## Moving through the game

- `Right arrow`: go forward one move.
- `Left arrow`: go back one move.
- `Down arrow`: go forward ten moves.
- `Up arrow`: go back ten moves (or leave the variation, if you are in one).
- `Home`: go to the start of the game (inside a variation, to the start of the variation).
- `End`: go to the end of the game (or of the variation).
- `Ctrl+G`: go to a move, by its number.
- `V`: enter the variation (asks which one when there is more than one).
- `Z`: leave the variation.
- `Esc`: clear the move being typed, cancel a promotion or a gesture under way.

## Editing the game

- `Ctrl+A`: create a new variation.
- `Ctrl+T`: turn trial mode on or off.
- `Ctrl+Z`: undo.
- `Ctrl+Y`: redo.
- `Ctrl+Shift+Z`: redo (alternative).
- `Delete`: delete the moves after the current one.
- `Ctrl+Backspace`: the same, on the Mac keyboard that has `Backspace` instead of `Delete`.
- `Ctrl+E`: show the comment editor.
- `Ctrl+Shift+H`: edit the game information (players, event, date).
- `Ctrl+Shift+B`: set up a position.
- `Ctrl+F`: flip the board.
- `Ctrl+Shift+Left arrow`: smaller board.
- `Ctrl+Shift+Right arrow`: larger board.

### Typing moves and symbols

With the board in focus, you can play by typing:

- Letters and numbers, such as `Nf3` or `e2e4` (the piece letters are the English ones: `K` king, `Q` queen, `R` rook, `B` bishop, `N` knight): they build the move. `Enter` confirms it and `Esc` clears it.
- `--`: null move.
- Annotation symbols: `!`, `!!`, `?`, `??`, `!?`, `?!`, `=` and `~` (each one followed by `Enter`), and `+-`, `+/`, `+=`, `-+`, `-/` and `=+` (without `Enter`). See [The board and the game](02-tabuleiro-e-partida.md).

## Files and games

- `Ctrl+Shift+N`: new game.
- `Ctrl+O`: open a file (database or PGN).
- `Ctrl+S`: save the game as PGN.
- `Ctrl+Shift+C`: copy the position as FEN.
- `Ctrl+Shift+V`: paste a FEN.
- `Ctrl+Shift+I`: paste a game as PGN.
- `Ctrl+D`: add the current game to the bookmarks.
- `Ctrl+Shift+D`: manage the bookmarks.
- `Ctrl+Q`: quit the program.

Without a default shortcut (use the menu): **Save as...**, **Append to PGN file...**, **Import PGN file...**, **Export games...**, **Copy PGN**, **Merge into current game...**, **Player information...** and every search of the **Search** menu.

## Moving between the games of the filter

- `Ctrl+Down arrow`: next game.
- `Ctrl+Up arrow`: previous game.
- `Ctrl+Home`: first game.
- `Ctrl+End`: last game.

## Open databases

- `Ctrl+1` to `Ctrl+8`: go to the database in the slot of that number.
- `Ctrl+9`: go to the Clipbase.
- `` Ctrl+` ``: go to the Clipbase (alternative).
- `Ctrl+Tab`: next open database.
- `Ctrl+Page Down`: next open database (alternative, which works on macOS).
- `Ctrl+Shift+Tab`: previous database.
- `Shift+Tab`: previous database (alternative).
- `Ctrl+Page Up`: previous database (alternative, which works on macOS).
- `Ctrl+L`: show or hide the game list.

## In the game list

- `Ctrl+Shift+A`: select all visible games.
- `Shift+Delete`: remove the selected games from the filter.
- `Ctrl+Delete`: mark or unmark the selected games as deleted.
- `Ctrl+Shift+J`: go to the search box of the list.
- `Enter`: load the selected game.
- `B`: browse the selected games (with the pointer over the list).

## Panes and windows

- `Ctrl+I`: show or hide the game information pane.
- `Ctrl+P`: show the move list (notation).
- `Ctrl+Shift+T`: opening tree.
- `Ctrl+Shift+K`: opening books.
- `Ctrl+Shift+Y`: analysis pane.
- `Ctrl+Shift+F8`: tablebase pane.
- `Ctrl+Shift+F5`: player finder.
- `Ctrl+Shift+F4`: tournament finder.
- `F11`: full screen.
- `F1`: help.

## Engines and analysis

- `F2`, `F3` and `F4`: start engine 1, 2 and 3 (the engines you bound to those keys).
- `Ctrl+Shift+E`: manage engines.
- `Space`: turn the analysis of the first running engine on or off.
- `Ctrl+Shift+S`: show or hide the evaluation bar.
- `Ctrl+Shift+M`: number the engine arrows or not.

## Playing and training

- `Ctrl+Shift+P`: play against the engine.
- `Ctrl+Shift+F7`: tactical game.
- `Ctrl+Shift+R`: tournament between engines.
- `Ctrl+Shift+X`: tactics training.
- `Ctrl+Shift+F6`: opening trainer.
- `Ctrl+U`: calculation of variants.
- `Ctrl+Shift+O`: connect to Lichess.
- `Ctrl+Shift+U`: find a game on Lichess.
- `Ctrl+Shift+F9`: electronic board.

Without a default shortcut: **Resign** and **Rematch** (use the **Game** menu or the buttons of the panel).

## EPD files

- `Ctrl+Shift+Home`: first record of the EPD file.
- `Ctrl+Shift+Up arrow`: previous record.
- `Ctrl+Shift+Down arrow`: next record.
- `Ctrl+Shift+End`: last record.

## Inside the dialogs

- `Enter` confirms and `Esc` cancels in most dialogs.
- In the confirmations, `Enter` picks the main option.
- In the tactics training, `Enter` goes to the next problem.
- In the review of the game report, `Left arrow` and `Right arrow` move between the moments.

## Changing a shortcut

The shortcuts can be changed in the preferences file (see [Appearance and preferences](11-aparencia-e-preferencias.md#custom-keyboard-shortcuts)). If you choose a key that already belongs to another action, MyChess ignores the change and says so.

Some shortcuts cannot be changed: those from `Ctrl+1` to `Ctrl+9`, those from `F2` to `F4` and those of the recent files list.

## See also

- [First steps](01-primeiros-passos.md)
- [The board and the game](02-tabuleiro-e-partida.md)
- [Appearance and preferences](11-aparencia-e-preferencias.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
