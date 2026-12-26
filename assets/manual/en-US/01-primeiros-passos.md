# First steps

**In this chapter:** what MyChess is, what you should know before you use it, what the main window looks like, where the program keeps your files and how to open your first game.

## What MyChess is

MyChess is a program for **keeping, studying and analyzing chess games**. It is a modern reimplementation of Scid vs PC, a classic chess database program. It runs on Linux, Windows and macOS.

With it you can:

- keep thousands (or millions) of games in **databases** and find any one of them in seconds;
- open and save **PGN** files, the common format for chess games;
- consult the **opening tree** and the opening books;
- analyze positions with **engines** (programs that play chess, such as Stockfish);
- play the computer, and play other people on Lichess and FICS;
- train tactics, openings and the calculation of variations.

MyChess opens and writes Scid vs PC databases (the `.si4`, `.sg4` and `.sn4` files) without converting them. If you already use Scid vs PC, you can carry on with the same databases.

> MyChess is under development. In this manual, every feature that is not finished yet carries a line in italics that starts with *Status:*. Features without that line are ready.

## Terms you will meet

A few names turn up all the time. Each one is explained again in the [Glossary](14-glossario.md).

- **Game**: a chess game with its moves, comments and data such as the players, the date and the result.
- **Database**: a set of games kept in files. It may hold anything from one game to millions.
- **PGN**: a text format for chess games. Almost every chess program reads and writes PGN.
- **Engine**: a program that calculates moves and evaluates positions. MyChess has no brain of its own: it uses the engines you install.
- **Variation**: an alternative line inside a game ("what if I played that move instead of this one?").

## The main window

The main window is divided into **panels**. The board sits on the left and the move list (the notation) next to it. You can open other panels, such as the game list, the analysis and the opening tree, and you can drag, close and rearrange all of them.

From top to bottom, the window has:

- **The menu bar**: File, Edit, Game, Database, Search, Statistics, Play, View, Tools, Online and Help. If you prefer a bar of buttons with icons, see [Appearance and preferences](11-aparencia-e-preferencias.md#menu-style).
- **The panels**: the board, the bands with the players' names, the notation and the rest.
- **The status bar**, at the bottom, which shows whose turn it is, remarks and the progress of long tasks. To hide it, use **View > Status bar**.

### The panels you use most

- **Board**: where you play the moves. See [The board and the game](02-tabuleiro-e-partida.md).
- **Notation** (the **Moves** tab): the move list of the game. The **Information** and **Comment** tabs show the data of the game and the comment on the current move.
- **Games**: the game list of the open database. Show or hide it with `Ctrl+L`.
- **Analysis**, **Opening tree**, **Opening books**, **Tablebases** and others: they open from the **Tools** menu and from **View > Panes**; the **Database** menu gathers maintenance, names and the Clipbase.

To show or hide a panel, use **View > Panes** and tick or untick its name. Every panel also has a **×** button that closes it. If the screen gets messy, use **View > Reset layout** to go back to the original arrangement.

### Organizing the panels

- **Change the size**: drag the divider between two panels.
- **Join panels into tabs**: drag a panel and drop it on another one.
- **Pull a tab out**: use the **Detach to a new panel** button.
- **Larger or smaller board**: `Ctrl+Shift+Right arrow` and `Ctrl+Shift+Left arrow`.
- **Full screen**: `F11`.

MyChess remembers the arrangement of the panels when you close the program.

## Installation

*Status: planned. The installation packages are not ready yet.*

Today MyChess is shipped as source code, and anyone who wants to use it has to build it. The `README.md` file of the project explains how. The plan is to ship:

- on **Windows**: an installer and a portable version in a `.zip` file;
- on **Linux**: a `.deb` package and an AppImage file, which runs without being installed;
- on **macOS**: for now, only the source code.

The packages will not be digitally signed yet. On Windows, SmartScreen may warn you that the program comes from an unknown publisher. That is expected while there is no signature. Every published file will have a checksum (SHA-256) so you can verify it.

## The MyChess folder and the example files

*Status: planned. Nothing in this section works yet. Once it is built, it should behave as described here, but the details may change.*

The idea is that anyone who installs MyChess can use it right away, without setting anything up. The **first time** the program opens, it should create a folder called `MyChess` in your home folder (for example, `C:\Users\yourname\MyChess` on Windows or `/home/yourname/MyChess` on Linux), with three subfolders:

- `Engine`: the engines. Stockfish would go here, already registered in the list of engines.
- `Databases`: the databases. An example database with public-domain games would come with it.
- `Books`: the opening books. An example book would come with it.

Important points of the plan:

- MyChess **never** overwrites or recreates a file of yours. If you change, rename or delete an example file, it does not come back on its own.
- A command in the Help menu would copy back the examples that are missing.
- Uninstalling the program does **not** delete the `MyChess` folder.
- In **portable mode** (a `portable.flag` file next to the program), everything would stay in the program's folder. That is the option for carrying MyChess on a USB stick.
- If you build the program from source, you do not get the examples automatically.

Until this exists, you add an engine yourself (see [Engines and analysis](06-engines-e-analise.md#managing-engines)) and open your own databases (see [Databases](03-bancos-de-dados.md)).

## Opening a database or a game

1. Choose **File > Open...** (`Ctrl+O`).
2. In the dialog, select a Scid database (`.si4`) or a PGN file (`.pgn` or `.pgn.gz`).
3. Click **Open**.

MyChess opens the file in one of the **database slots** (see [Databases](03-bancos-de-dados.md#the-slots-and-the-clipbase)) and shows the games in the game list. If the list is not visible, press `Ctrl+L`.

To see a game on the board, **double-click** it in the list. Then use the arrow keys to walk through the moves: `Right arrow` goes forward, `Left arrow` goes back, `Home` goes to the start and `End` goes to the end.

A PGN file opens as a read-only database, with the list of its games (see [Databases](03-bancos-de-dados.md#opening-a-pgn-file-as-a-database)).

To start from scratch, choose **File > New** (`Ctrl+Shift+N`): it creates an empty game.

## When something goes wrong

MyChess shows remarks in the status bar and, in more serious cases, in a window. Some examples:

- **"File not found"** or **"Permission denied"**: the file has moved or you have no permission for it.
- **"The database files are damaged or have an unsupported version"**: the database is corrupt, or it is in a format MyChess does not know.
- **"This database is in the old SI3 format"**: old databases have to be upgraded to the SI4 format before they can be opened.

For more help, see [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md).

## See also

- [The board and the game](02-tabuleiro-e-partida.md)
- [Databases](03-bancos-de-dados.md)
- [Appearance and preferences](11-aparencia-e-preferencias.md)
- [Keyboard shortcuts](12-atalhos-de-teclado.md)
- [Glossary](14-glossario.md)
