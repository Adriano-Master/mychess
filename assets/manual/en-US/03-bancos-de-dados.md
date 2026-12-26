# Databases

**In this chapter:** how to open, create and close databases, how the database slots and the Clipbase work, how to use the game list, the filter, the columns and the sorting, how to keep bookmarks, how to import and export PGN and how to copy games between databases.

## What a database is

A **database** keeps many games and lets you find them quickly. MyChess uses the **SI4** format of Scid vs PC. An SI4 database is made of **three files** that travel together:

- `name.si4`: the index, with the main data of every game;
- `name.sn4`: the names (players, events, sites);
- `name.sg4`: the moves and comments of every game.

If you copy or move a database, take all three files. You can open any of the three: MyChess finds the others.

Scid vs PC databases work without conversion. Databases in the old SI3 format have to be upgraded to SI4 first; MyChess says "This database is in the old SI3 format; upgrade it to SI4 first".

## The slots and the Clipbase

MyChess can have up to **eight databases open at once**, each one in a **slot** (a space numbered from 1 to 8). There is also a ninth space, the **Clipbase**.

The **Clipbase** is a temporary database that exists only in memory. It works as a clipboard for games: you collect games from several databases in it and then work with them. The Clipbase holds up to 5 million games and is never saved to disk. It is never closed, only emptied.

To switch databases:

- `Ctrl+1` to `Ctrl+8`: goes to the slot with that number (only the ones in use).
- `Ctrl+9` or `` Ctrl+` ``: goes to the Clipbase.
- `Ctrl+Tab` and `Ctrl+Shift+Tab` (or `Ctrl+Page Down` and `Ctrl+Page Up`): cycle through the open databases.
- **Database > Open databases**: lists the slots and the Clipbase; click the one you want. The menu also has **Next database** and **Previous database**.

The game list shows one tab per open database, with its name, the **read-only** remark where it applies and the count of games in the filter (`120/5000`, for example). Each database remembers its own current game, filter, sorting and selection when you switch tabs.

## Opening a database

1. Choose **File > Open...** (`Ctrl+O`).
2. Select a `.si4` file or a PGN file (`.pgn`, `.pgn.gz`) and click **Open**.
3. MyChess shows the progress ("Opening name...") and puts the database in the next free slot.

If all eight slots are taken, MyChess says "Too many databases are open; close one first".

Databases you opened recently stay in **File > Open recent**. The **Clear list** item empties the list.

When a database has an unfinished operation from an earlier session (the program was closed in the middle of a write, for example), MyChess says "The database has an unfinished operation and must be repaired first".

### Opening a PGN file as a database

A `.pgn` or `.pgn.gz` file (a compressed PGN) opens as a **read-only** database, loaded into memory. You can search it, open games and copy them to other databases, but you cannot change it. The limits: up to 5 million games and 2 GiB of games in memory. Above that, MyChess says "The file has more games than can be opened" or "The games take too much memory".

To edit a large PGN, import it into an SI4 database (see below).

## Creating a database

*Status: under development (a "New database" command in the menu is still missing; today a new database is born from a PGN import).*

Today the way to create a new database is to **import a PGN file** (see the next section) when the current slot takes no games. MyChess asks for the name of the new database ("Name of the new database"), creates the three `.si4`, `.sn4` and `.sg4` files and opens the database. MyChess never overwrites an existing database: if the name is already taken, it says "A database with that name exists already; nothing was created".

## Importing PGN files

Use **File > Import PGN file...**.

1. Select one or more `.pgn` or `.pgn.gz` files.
2. If the current slot holds an editable SI4 database, the games go **at the end of it**. If not, MyChess asks for the name of a new database.
3. The **Importing PGN files** window shows the progress ("File 1 of 3 - 500 games stored - 40%"). The **Stop** button interrupts it: the games already stored remain.
4. At the end a summary appears: games found, imported, not imported and warnings. The window lists the first problems, with the file, the game number and the line. If there was a single file and no problem, the window closes by itself.

Tips:

- Importing the same file twice **duplicates** the games. MyChess does not check for repeats during the import (see [Maintenance and reports](10-manutencao-e-relatorios.md) for the search for twins).
- Games of unsupported chess variants and games that are too large are skipped, and the report says so.
- Text outside the games is skipped.

## Exporting games

Use **File > Export games...** to write games to a PGN file.

1. In **What to export**, choose: **All the games of the database**, **The games of the filter**, **The selected games** or **The current game**.
2. Tick the options: **Include comments**, **Include variations**, **Include commands such as [%eval] and [%clk]** and, if you want, **Only games with the Tactics (T) flag**.
3. Tick **Append to the end of the file** to add to a PGN that already exists instead of replacing it.
4. Click **Choose destination...** and give the file a name.

MyChess writes to a temporary file first and only then swaps it for the final one. If you click **Stop**, the original file stays as it was. MyChess refuses to export into the file of an open database.

To export to HTML, LaTeX or EPD, see [Maintenance and reports](10-manutencao-e-relatorios.md).

## Saving the current game

- **Save** (`Ctrl+S`) and **Save as...** write the current game to a PGN file.
- **Append to PGN file...** adds the game to the end of an existing PGN.

*Status: under development (writing the edited game back into the SI4 database, as the Scid's "Add game" and "Replace game" commands do, is still missing).* For now, to get an edited game into an SI4 database, save it as PGN and import the file.

## The game list

The list shows the games of the **filter** of the current database. Open it with `Ctrl+L` or **View > Panes > Game list**. Only the visible rows are read, which is why the list is fast even with millions of games.

- **Double-click** (or `Enter`) a row: loads the game on the board. If the current game has changes, MyChess asks whether to save them.
- **Click** selects; `Shift` and `Ctrl` select several.
- `Ctrl+Shift+A` selects every visible game.
- The mouse wheel scrolls the list; so do `Page Up`, `Page Down`, `Home` and `End`.
- The counter shows `games in the filter / total`.

### Moving between the games of the filter

`Ctrl+Down arrow` loads the next game of the filter, `Ctrl+Up arrow` the previous one, `Ctrl+Home` the first and `Ctrl+End` the last. The same commands are in the **Game** menu.

### Columns and order

Click a column header to sort by it; click again to reverse it. Some columns do not sort (**Nº** and **Flags**, for example).

Right-click a column header (or use the **Choose the columns** button of the list bar) to:

- **Columns**: choose which ones appear. There are 22: **Nº**, **White**, **Black**, **Result**, **Date**, **Event**, **ECO**, **Moves**, **WElo**, **BElo**, **Round**, **Site**, **Del** (deleted), **Var** (variations), **Com** (comments), **Ann** (annotations), **Opening**, **Flags**, **Start**, **Ctry** (country), **Event date** and **End material**.
- **Align left**, **Align center** or **Align right**.
- **Wider** and **Narrower**.
- **Move left** and **Move right**.
- **Hide this column** and **Reset the columns**.

MyChess remembers the columns you chose.

## The filter

The **filter** is the set of games the list shows. It starts with every game. The searches (see [Searches](04-buscas.md)) narrow the filter, and the opening tree uses it too.

Above the list there is a quick search box (**White, Black, Event, Site or Date**) and these buttons:

- **Find the next game that contains the text**: moves the selection to the next game that matches.
- **Keep only the games that contain the text**: drops from the filter everything that does not match. Join terms with `+` (the filter requires all of them). For example, `Kasparov+Karpov`.
- **Ignore case**: when it is ticked, the search makes no difference between upper and lower case.
- **Reset the filter: all games**.
- **Negate the filter**: now it shows the games that were left out.
- **Remove the selected games from the filter** (`Shift+Delete`).
- **Keep only the selected games in the filter**.
- **Copy the selected games to the Clipbase**.
- **Mark or unmark the selected games as deleted** (`Ctrl+Delete`).
- `Ctrl+Shift+J` puts the cursor in the search box.

A long search, sort or copy shows its progress ("Filtering: 40%") and can be cancelled.

The context menu of a game (right button) gathers the same commands and adds **Load game**, **Browse**, **Remove the games above from the filter** and **Remove the games below from the filter**.

### Deleted games

**Deleting** a game only puts a **deleted mark** on it (the **Del** column). The game stays in the file, greyed out in the list, and you can unmark it. Games only disappear for good when the database is **compacted** (see [Maintenance and reports](10-manutencao-e-relatorios.md)). Read-only databases do not take that mark.

## The game browser

The **Browse the selected games** button (or the `B` key with the pointer over the list) opens a window with the game on a board. With several games selected, it shows a grid of small boards.

The window has buttons for the start, the previous move, the next one, the end, **Play the moves**, **Turn the board**, larger or smaller boards and **Load this game in the main board**. The browser shows at most the first games asked for and says so when it cuts the list.

## Copying games between databases

There are three ways:

- **To the Clipbase**: the **Copy the selected games to the Clipbase** button, or **Database > Copy game to Clipbase** for the current game. **Database > Paste game from Clipbase** brings a game out of the Clipbase.
- **By dragging**: drag the tab of one database onto the tab of another. MyChess copies **every game of the filter** of the source database to the target. The message "Drop to copy N games from A to B" appears.
- **From the context menu of the tab**: **Copy the filter to** *name*.

MyChess asks for confirmation before it copies into a database other than the Clipbase (the **Confirm before copying** option of the tab menu controls this). The copy shows its progress and can be interrupted; whatever was copied stays.

Copies that are refused, with the reason:

- the source and the target are the same database;
- the target is read-only;
- the filter of the source is empty, or no game is selected.

In SI4 databases, names longer than the format allows are shortened, and the remark says how many.

## Read-only

**Database > Read-only** marks the current database read-only: it takes no more changes. You can untick it to edit again. PGN files, the Clipbase and databases that cannot be written are always read-only. A remark appears if you try to change one: "This database cannot be changed".

## Closing a database

**File > Close database** closes the database of the current slot. In the Clipbase the command becomes **Clear the Clipbase**. If the current game has changes, MyChess asks whether to save them.

## Bookmarks

**Bookmarks** keep the place of a game so you can come back to it later, even after the database is sorted again.

- **File > Bookmarks > Add current game** (`Ctrl+D`): makes a bookmark of the game that is open. It only works for games of an open database.
- **File > Bookmarks > Manage...** (`Ctrl+Shift+D`): opens the editor.
- Click a bookmark in the menu to go to it. If the database is not open, MyChess opens it.

In the **Bookmarks** editor you can **Add**, **Delete**, move items **Up** and **Down**, **Indent** and **Outdent** them (to arrange them in folders), make a **New folder** and **Go to** the game. Type the name in the **Title of the selected entry** box.

If the database of a bookmark is gone, the remark is "Cannot open the database of bookmark".

## Shortcuts for this part

- `Ctrl+O`: open. `Ctrl+L`: show or hide the game list.
- `Ctrl+1` to `Ctrl+9`: switch databases.
- `Ctrl+Delete`: mark as deleted. `Shift+Delete`: remove from the filter.

The complete list is in [Keyboard shortcuts](12-atalhos-de-teclado.md).

## See also

- [Searches](04-buscas.md)
- [Maintenance and reports](10-manutencao-e-relatorios.md)
- [Openings](05-aberturas.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
- [Glossary](14-glossario.md)
