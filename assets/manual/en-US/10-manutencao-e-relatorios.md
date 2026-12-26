# Maintenance and reports

**In this chapter:** the tools that take care of a database (compacting, sorting, finding duplicates), the opening and player reports, the work with EPD files, the merging of games and the export to other formats.

*Status of this chapter: in development. The items below are at different stages, and each section says where it stands. Where there is no window yet, the chapter says what to use meanwhile.*

## Database maintenance

*Status: the maintenance window opens from the menu **Database > Maintenance...**, and the tasks (**Compact...**, **Sort...**, **Find duplicates...**, **Cleaner...**, **Check games...**, **Repair database...**, **Database type...**, **Description...**, **Custom flags...**, **Extra tags...** and **Name editor...**) also have their own entry in that menu. The main tasks are still available in the command line program `mychess-cli`.*

**Maintenance** gathers the tasks that keep a database healthy:

- **Compact** the database: remove for good the games marked as deleted and the unused names, making the files smaller.
- **Sort** the games by up to 15 criteria (date, event, site, round, white, black, ECO, result, length, rating and others).
- **Find duplicate games** (same players, date, result and moves).
- **Check** whether the games of the database can be read.
- **Edit names in bulk**, **mark games in bulk**, **remove comments and variations** from several games, **edit extra tags**, change the **database type** and the description.

For those who prefer the terminal, these tasks also work in the command line program. To use it, open a terminal (on Windows, the Command Prompt or PowerShell) and type the commands. `BASE` is the name of the database with or without the extension (`mybase` or `mybase.si4`).

- `mychess-cli info BASE`: shows the description, the number of games and of names. With `--compact`, shows how much smaller the database would get if it were compacted.
- `mychess-cli compact BASE`: compacts the games (removes the deleted ones). With `--names`, removes the unused names.
- `mychess-cli sort FIELDS BASE`: sorts. For example, `mychess-cli sort date,white mybase`. With `-r`, the order is reversed.
- `mychess-cli describe BASE "Text"`: replaces the description of the database.
- `mychess-cli names BASE player Kasp`: lists the player names that start with `Kasp`.
- `mychess-cli import file.pgn BASE`: creates a database from a PGN.
- `mychess-cli merge TARGET SOURCES...`: joins several databases into a new one.
- `mychess-cli export BASE file.pgn`: writes every game to a PGN.

Tips:

- **Always make a copy of the database before compacting or sorting.** MyChess does both safely (if something fails halfway, the database comes back as it was), but a copy protects you against other problems.
- Compacting and sorting do not work while the database is open for writing in another program.
- `mychess-cli` is a program separate from MyChess; it is built together with the source code and should ship with the installation packages once they exist.

More about deleting games is in [Databases](03-bancos-de-dados.md#deleted-games).

### ECO-classify games

*Status: ready in the menu **Database > ECO-classify games...**; described in [Openings](05-aberturas.md).*

## Opening report

*Status: in development (the window exists; the full manual test and the final review are missing).*

The **opening report** gathers everything the database knows about a position: how many games reach it, who plays them, how they end, the typical themes, the move orders and a theory table with the main continuations. Open it with **Statistics > Opening Report...**. The report starts from the current position of the board.

### Reading the report

The window shows the report in numbered sections:

- **Statistics and History**: the result (score) of White in all the games of the report, in the highly rated ones on both sides and in the most recent ones; the oldest and the newest games; the **Current popularity** (the frequency in all years, in the last 10, 5 and 1 year, and whether it is rising or falling); the **Most frequent players**.
- **Ratings and Performance**: the average rating and performance of each side, and the games with the highest average rating.
- **Result Trends**: the length of the games, the frequency of the results and the **Shortest wins**.
- **Moves and Themes**: the **Move orders** that reach the position, the moves that follow and the **Positional Themes** (for instance, **Opposite castling**, **Queens exchanged**, **White isolated queen pawn**).
- **Endgames**: the material left at the end of the games.
- **Report games**.
- **Theory Table**: the main continuations, with numbered notes. Click a note ("Note [3]") to select the games of that line.

Right click a row of the table to **Copy line** (the moves). The numbers and the clickable games set the filter of the database, and MyChess says "The filter now holds the games you chose". If the database changed after the report was generated, you see "The report is out of date": click **Update**.

### Buttons

- **Options**: choose what goes into the report (**Statistics**, **Popularity**, **Average rating and performance**, **Results (lengths and frequencies)**, **Moves from the position**, **Positional themes**, **Endgames**, **Move orders** and others) and the **Maximum games in theory table**. **Defaults** restores them.
- **Exclude**: takes the games that play a chosen move out of the theory table.
- **Find in the report**: finds a text and counts the occurrences.
- **Merge games**: joins the best games of the report (up to 50) into a single game, with variations.
- **Save**: writes the report. In **Part of the report**, choose **Full report**, **Compact report** or **Theory table only**. In **Format**, **Text**, **HTML** or **LaTeX**. MyChess does not write over an open database ("That file is an open database; choose another name").
- **View HTML**: opens the report in the browser. **View LaTeX** needs an external program and is not available yet.
- **Favorites**: keeps opening positions to generate reports later. Give a **Name of this position** and **Add this position**; reorder with **Move up** and **Move down**; **Generate reports...** produces all of them at once, in a folder you choose; **Import reports.dat...** brings the favorites of Scid vs PC.
- **Stop**: interrupts the generation. The report stays partial ("The report was interrupted").

The generation has two phases, shown in the window: "1. Searching the database for the report games" and "2. Generating the report information".

## Player report

*Status: planned. The engine of the report is ready, but there is no window or menu entry yet.*

The **player report** will be like the opening one, but from the point of view of a person: statistics, frequent opponents, rating and performance, openings by ECO group, themes, endgames and a theory table of the openings the person plays. The window cannot be opened yet.

Meanwhile, see the **Player information** in [Players and tournaments](09-jogadores-e-torneios.md).

## EPD files

*Status: in development (the window works; the full manual test and the final review are missing).*

An **EPD** (Extended Position Description) file is a list of positions, one per line, each one with **opcodes**: marks such as `bm Qxh7+` (best move), `ce 35` (evaluation in centipawns) or `id "position 12"`. It is the format used by problem collections and by engine test suites.

### Opening and creating

- **File > EPD > Open EPD file...**, **New EPD file...**, **Save EPD file**, **Save EPD file as...** and **Recent EPD files**.
- Or open the panel with **Tools > EPD files** (**Annotation and EPD** group).

You can have up to 4 EPD files open at the same time, each one in a tab. Lines MyChess cannot read are ignored, and the notice "N lines were ignored when the file was read" leads to a report (**Ignored lines**).

### Working with the positions

- **First position**, **Previous position**, **Next position**, **Last position** (`Ctrl+Shift+Home`, `Ctrl+Shift+Up arrow`, `Ctrl+Shift+Down arrow`, `Ctrl+Shift+End`) and **Random position** take the board to the position of the record.
- Edit the opcodes of the position in the **Opcodes of the position** box: one opcode per line.
- **Add position** creates a record with the position on the board and **Remove position** deletes it (with a confirmation).
- **Find** looks for text in the positions, and the **Show only the positions that contain...** box filters them.
- **Order**: **File**, **Position**, `id` or `ce`.
- **Paste analysis**, **Sort opcodes**, **Strip opcodes** (from every position) and **Find the deepest position of the game** round out the tools.

### Analyzing with an engine

**Analyze positions** asks a UCI engine to analyze the positions of the file. Choose:

- the **Engine** and the **Seconds per position** (from 1 to 300);
- the **Mode**: **Count best moves** (checks how many positions have the `bm` the engine found), **Annotate** (writes the result into the opcodes) or **Both**;
- the **Positions**: **All**, **From the selected one** or **Only those without ce**.

The progress appears in the window. **Stop the analysis** interrupts it. **Undo analysis** puts the file back as it was before the last analysis.

The EPD file is only written when you choose **Save**. When you close an altered tab, MyChess asks whether you want to save it.

## Merging games

*Status: in development (the window and the menus exist; the entries in the game browser, in the best games of the tree and in the tournament tables are missing, as is the manual test).*

**Merge** adds to the current game, as variations, the moves of another game that passes through the same position. It is useful to gather several games of an opening into a single study.

1. Select a game in the game list.
2. Choose **Edit > Merge into current game...**, or the same command in the context menu of the list.
3. The **Merge preview** window shows the resulting game, with the added moves highlighted. In **Up to move (of the merged game)**, choose **All** or a number, to merge only the beginning.
4. Click **Merge**.

With several games selected, MyChess asks "Merge N games into the current game?" and says how many were merged and how many were skipped, with the reason for each kind: without a matching position, a game that ends at the matching position, the current game itself or a game that could not be read.

Merging is not available in trial mode.

## Export

*Status: in development. The PGN export is ready; HTML, LaTeX, EPD, list text and board image have no window yet.*

Today you export games as **PGN** with **File > Export games...** (see [Databases](03-bancos-de-dados.md#exporting-games)). For the reports, the report window saves to text, HTML and LaTeX (see above). The crosstable saves to text, HTML and LaTeX (see [Players and tournaments](09-jogadores-e-torneios.md)).

Planned, in a single export window:

- games as **HTML**, with a game viewer that runs in the browser;
- games as **LaTeX**;
- the filter as **EPD**;
- the text of the game list (and CSV);
- the image of the board (**PNG** or **SVG**).

## See also

- [Databases](03-bancos-de-dados.md)
- [Openings](05-aberturas.md)
- [Players and tournaments](09-jogadores-e-torneios.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
