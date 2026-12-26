# Frequently asked questions and troubleshooting

**In this chapter:** answers to the most common questions and what to do when an error message appears. The questions are grouped by subject.

## Getting started

### Where do I start?

Open a file with **File > Open...** (`Ctrl+O`) and double click a game in the list. See [First steps](01-primeiros-passos.md).

### Where is the MyChess folder with Stockfish and the sample database?

That feature is not ready yet: MyChess does not create the folder or install Stockfish by itself. See the section on the MyChess folder in [First steps](01-primeiros-passos.md). For now, download an engine yourself and register it in **Tools > Engines...**.

### The game list is gone. How do I get it back?

Press `Ctrl+L`, or tick **View > Panes > Game list**. If the screen is in a mess, use **View > Reset layout**.

### Can I use the databases of Scid vs PC?

Yes. MyChess opens and writes `.si4` databases (with their `.sn4` and `.sg4` files) without any conversion. Databases in the old `.si3` format have to be upgraded first, in Scid vs PC itself.

## Databases and games

### Why can't I change the database?

It is probably marked read-only. PGN files, the Clipbase and databases written with protection are always read-only. If the database is an ordinary `.si4`, untick **Database > Read-only**. The typical message is "This database cannot be changed".

### "Too many databases are open; close one first"

MyChess opens up to eight databases at the same time. Close one with **File > Close database**.

### "The database has an unfinished operation and must be repaired first"

The database was being written when the program or the computer stopped. MyChess performs the large operations so that they can be either finished or undone, but this database was left halfway. The maintenance window that repairs this does not exist yet; see [Maintenance and reports](10-manutencao-e-relatorios.md). Opening the database for writing (with `mychess-cli compact`, for instance) finishes the operation. If that does not help, restore a copy.

### "The database files are damaged or have an unsupported version"

Check that the three files of the database (`.si4`, `.sn4` and `.sg4`) are together, in the same folder and with the same name. If one is missing or truncated, MyChess does not open the database. Restore from a copy.

### "The database is open for writing elsewhere"

Another program (or another copy of MyChess) is using the database. Close it and try again.

### "The database changed on disk; it was reloaded and nothing was written"

Someone changed the database from outside while you were using it. Do the operation again.

### I deleted a game, but it is still in the database

Deleting only **marks** the game. It leaves the file when the database is compacted. See [Databases](03-bancos-de-dados.md#deleted-games).

### I imported the same PGN twice and the games are now duplicated

MyChess does not check for repeats when it imports. The search for duplicates is still in development (see [Maintenance and reports](10-manutencao-e-relatorios.md)).

### How do I write the game I edited back into the database?

That command (like the "Replace game" of Scid) is not in the menu yet. Save the game as PGN (**File > Save as...**) and import the file with **File > Import PGN file...**.

### The PGN shows strange letters instead of accents

MyChess detects the encoding (UTF-8, Latin-1, Windows-1252) by itself. If the text still comes out wrong, the file is probably in some other encoding. Open it in a text editor, save it as UTF-8 and open it again.

## Searches

### The search does not find a game I know is there

- Check that the filter is complete: use **Reset the filter: all games** and search with **Reset filter**. A search with **Restrict filter (AND)** only looks among the games already in the filter.
- In the search by position, MyChess does not compare castling rights or en passant, and the search inside variations is off by default.
- In the search by a sequence of moves, the moves must be in SAN notation with the English piece letters (`Nf3`, not `Cf3`). If you get the notice about a move that was not understood, check the spelling.

### The search is slow

On large databases that is normal. Watch the progress bar; **Stop** interrupts it and leaves the filter as it was. In the search for tactics and patterns, MyChess warns you beforehand when the search may be slow.

## Engines and analysis

### "The command was not found on this computer"

The path of the engine changed or is wrong. Open **Tools > Engines...**, click **Edit** and pick the right file with **Browse...**.

### "The file cannot be run"

On Linux and macOS, the engine file needs the execute permission (`chmod +x file`).

### "The file is not an engine, or it speaks neither UCI nor XBoard"

The program you picked is not a chess engine, or it is an engine that speaks another protocol. Use **Detect protocol** to check.

### The engine starts and quits right away

Look at the **Log** of the analysis pane: it shows the error message of the engine. Common causes: files the engine needs are missing (such as the neural network), the program is for another architecture, or the `Hash` asked for is larger than the free memory. In **UCI options...**, lower the `Hash`.

### "N engines are running; this uses a lot of CPU"

Every engine uses processor and memory. Stop the ones you do not need in **Tools > Engines...** (the **Stop** button).

### The engine plays too weakly / too strongly

In **Play against the engine**, turn **Limit strength (UCI_Elo)** on, or use the **Tactical game**, which sets the strength to an Elo. Not every engine accepts a strength limit.

### The numbers of the analysis keep changing

That is normal: the engine refines the result as it calculates deeper. Wait for the depth to rise before you trust the numbers. See [Engines and analysis](06-engines-e-analise.md).

## Playing online

### "Online game: assistance disabled"

During a game on Lichess or on FICS, MyChess blocks engines, the opening tree, tablebases and searches, so that nobody plays with help. This ends when the game ends. If the block is stuck after a game is over, use **Online > Remove the assistance lock...**.

### "Lichess refused the token"

The token expired or was revoked. Create another one (or sign in through the browser) in **Online > Connect to Lichess...**.

### "The token lacks a permission"

Create the token again with the permissions named in the link of the connection window.

### I want to play a Lichess variant (Chess960, King of the Hill...)

MyChess plays only standard chess online. Carry on with the game in the browser.

### I closed the program in the middle of an online game

The clock keeps running on the server. Reopen MyChess and sign in: it picks the game up again ("A game in progress was resumed.") or, if that is not possible, carry on in the browser.

## Appearance and other things

### The program is in English

Choose **View > Language > Português**, or **System** to follow the language of the computer.

### I cannot hear the sounds

Open **View > Sounds...** and check that **Play sounds** is ticked and the **Volume** is not at the minimum. Without a sound card the program works, but stays silent.

### I changed the theme and nothing happened

In the **View > Theme...** window, the choices only count after you press **Apply**.

### MyChess says "The preferences file could not be read; the defaults are used"

The preferences file was damaged. MyChess kept a copy with the `.corrupt` extension and went back to the defaults. You can make your choices again.

### A shortcut key does not work

Check that no dialog is open and that the focus is not in a text box. Some shortcuts (such as `Space`) only work outside text boxes. The complete list is in [Keyboard shortcuts](12-atalhos-de-teclado.md).

## What MyChess does not do

- **Correspondence chess** (Xfcc, relays, e-mail): will not be implemented.
- **Score (evaluation) graph** of the game: does not exist. Use the [game report](06-engines-e-analise.md) and the evaluation bar.
- **MultiPV traffic lights**: do not exist.
- **CQL**, the search language of Scid vs PC: will not be implemented; the search for [tactics and patterns](04-buscas.md) takes its place.
- **Chess variants** (King of the Hill, Crazyhouse...): are not supported.

## See also

- [First steps](01-primeiros-passos.md)
- [Databases](03-bancos-de-dados.md)
- [Engines and analysis](06-engines-e-analise.md)
- [Glossary](14-glossario.md)
