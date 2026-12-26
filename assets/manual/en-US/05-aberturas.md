# Openings

**In this chapter:** how to study openings with the opening tree, with the opening books (Polyglot), with the ECO classification and with the tree masks. At the end, a quick look at the opening trainer.

## The opening tree

The **opening tree** shows, for the current position on the board, **every move that has been played in it** in the games of the open database. For each move it tells you how many games chose it and how those games ended. It is the tool most people use to study openings.

### Opening the tree

Use **Tools > Opening tree** (`Ctrl+Shift+T`) or **View > Panes > Opening tree**. The tree works on the database of the current slot. Every time you change the position, the table is refreshed.

### Reading the table

Every row is a move. The columns are:

- **Move**: the move in notation.
- **Games**: how many games played that move, with a bar in three colors (White wins, draws and Black wins).
- **Score**: White's score, as a percentage (a win counts 1, a draw counts 0.5).
- **Drawn**: the percentage of draws.
- **Elo**: the average of the players' Elo in those games.
- **Perf**: the average performance, estimated from the Elo of the opponents.
- **Year**: the average year of the games.
- **ECO**: the code of the opening.

The **TOTAL** row adds everything up.

### Using the tree

- **Click a move** to play it on the board and see the next level of the tree.
- **Sort**: by **Alphabetical**, **ECO code**, **Frequency** or **Score**.
- **Search**: **Fast** answers at once, with approximate values; **Slow** examines every game and gives the exact result; **Fast, then slow** shows the fast one first and then the exact one.
- **Update**: rebuilds the table. The tree also refreshes itself when the position changes.
- **Adjust filter**: narrows the filter to the games that went through the current position. The game list then shows only those.
- **Short display**: makes the table more compact.
- **Lock**: keeps the tree on the current database even if you switch slots.
- **Open base as tree**: uses another database as the source of the tree, without changing the slot.

If a position has many moves (more than 60), MyChess says so. If no game reaches the position, the table says "No game reaches this position".

### Best games

The **Best games** section lists games that went through the position. Choose the **Result** (**All**, **1-0**, **0-1**, **1-0 and 0-1**, **Drawn**, **No result**), the **Sort** (**Best (rating)** or **Database order**) and how many **Games** to show. The **Load**, **Browse** and **Copy** buttons act on the game you picked.

### Training

The **Training** button turns the tree into an opponent: after each of your moves, it answers with a move drawn from the games of the database, in proportion to its frequency. It is a way of seeing how openings usually carry on.

### The tree cache

For large databases, MyChess keeps a summary (a "cache") of the trees it has already worked out in a `.stc` file next to the database, compatible with the Scid's. The **Cache** menu of the tree offers:

- **Save cache** and **Cache information**;
- **Fill with the database**, **Fill with the current game** and **Fill with the standard lines**, which work out the most likely trees in advance;
- **Save cache automatically**, which writes it when the tree closes and when you leave the program.

Only SI4 databases have a cache file. MyChess drops the cache by itself when the database is changed.

## Tree masks

A **mask** is a file that keeps, for every position, your own opinion about the moves: colors, annotation symbols (NAGs), markers and comments. It appears in the tree next to the statistics. Use it to build and review an opening repertoire. MyChess uses the `.stm` format of Scid vs PC, so Scid masks work.

The **Mask** button of the tree offers:

- **New**, **Open...**, **Open recent**, **Save**, **Save as...** and **Close**;
- **Display mask**: shows the whole mask as a list you expand and collapse;
- **Search the mask**: finds positions by NAG, marker, color or comment text;
- **Fill with the line**, **Fill with the game** and **Fill with the filter**: add moves to the mask from a line, from the current game or from the games of the filter;
- **Show markers**, **Show tooltips** and **Load the last mask when the tree opens**.

Right-click a move of the tree to **Add to the mask**, **Remove from the mask**, **Comment the move**, **Comment the position** and to pick **Marker 1**, **Marker 2**, **Color** or **NAG**. The markers on offer include **Include**, **Exclude**, **Main line**, **Bookmark**, **To be verified**, **To train**, **Dubious** and **To remove**.

Masks only work for standard chess. A mask with changes asks whether it should be saved before it closes.

## Opening books (Polyglot)

An **opening book** is a file that says, for every position, which moves are good and how often to play them. MyChess uses the **Polyglot** format (`.bin` files), which is the de facto standard: almost every engine and every chess program reads it.

### Opening the books window

Use **Tools > Opening books** (`Ctrl+Shift+K`). The panel can show **two books** side by side (**Book 1** and **Book 2**); the **Compare** button opens the second one.

For each book:

1. Click **Open book...** and choose a `.bin` file, or **New book** to start an empty one.
2. For the position on the board, the table shows the **Move**s of the book, the **Weight** of each one (from 1 to 65520) and the percentage (%). The greater the weight, the more the book recommends the move.
3. If the game on screen plays a move the book does not have, it appears under **Other moves**. Click it to add it to the book with weight 1.

A Polyglot book only holds standard chess. It takes neither Chess960 nor positions set up by hand.

### Editing a book

Open the tools with the **Show the tools** button. They let you:

- **Adjust the weights**: type a weight and press `Enter`; **x2** doubles it, **/2** halves it and the remove button takes the move out of the book.
- **Add move**: adds the move the game plays next, with weight 1.
- **Add line** and **Remove line**: add or remove the main line of the game from the current position on.
- **Import branch**: adds every line of the game from the position on, variations included.
- **Copy from other**: swaps the moves of this position for those of the other book.
- **Save book** and **Save book as...**: write the changes. The book shows **Changed** while there are unsaved changes, and MyChess asks about them when you close the program.

Limits of the format: a position takes at most 100 moves; the weight cannot be zero.

### Making a book from a database

In **Make from the filter**, MyChess builds a book from the games of the filter of the current database. The fields are:

- **Plies per game**: how deep to read each game.
- **Minimum games**: a move only gets in if it appears at least that many times.
- **Minimum score (%)**: drops moves with a low score.
- **Only White** and **Only Black**: keep the moves of one side only.
- **Same weight**: gives every move the same weight.

Choose **Into book 1** or **Into book 2** and click **Make book**. **Stop** interrupts it and nothing is kept.

### Merging books

In **Merge books**, choose **Keep book 1** or **Sum the weights** and click **Merge into book 1**.

### Exporting a book to PGN

**Export branch to PGN…** writes to a file the lines of the book that start at the current position, one game per line, with the moves of the greatest weight first. You choose the **Plies per line**, the **Most lines** and the **Least weight**.

### Using a book as the opening book

**Use as the opening book** marks the book for two purposes: the [automatic annotation and the game report](06-engines-e-analise.md) skip the moves that are in the book, and the game against the engine can use it. See also [Playing](07-jogar.md).

## ECO and classification

**ECO** (Encyclopaedia of Chess Openings) is a system of codes that gives every opening a short name, from `A00` to `E99`. For example, `B12` is the Caro-Kann Defence. The codes may have an extra letter for more detail (`B12j`).

For MyChess to understand the codes, it needs an ECO file (the `scid.eco` that comes with Scid vs PC). MyChess does not ship that file. Load your own in the **ECO browser** (the **Load ECO file...** button); the program remembers the path.

### Identifying the opening of the game

**Game > Identify opening** tells you what the opening of the current game is, for example "Opening B12: Caro-Kann (after half-move 4)". If no position of the game is in the file, the remark is "No position of this game is in the ECO file".

### ECO browser

**Tools > ECO browser...** shows, for every code or section, how many games of the database have that opening and how they ended (bars of wins, draws and losses).

- Click a section (A, B, C, D, E) to see the codes inside it, and **Up** to go back.
- **Find**: look for an opening by name or by code.
- **All games** or **Only the filter**: chooses whether the statistics count the whole database or only the filter.
- Click an opening in the list to import its line onto the board.

### Classifying the games of a database

**Database > ECO-classify games...** writes the ECO code into games of the database.

1. In **Games to classify**, choose: **Only games with no ECO code yet**, **All games (overwrite old ECO codes)**, **Only the games of the filter**, **All games played in the last year**, **All games played in the last month** or **Games played since** a date (`YYYY.MM.DD`).
2. In **ECO codes to use**, choose **Basic codes only ("B12")** or **Extensions ("B12j")**.
3. Click **Preview** to see how many games would change, without writing anything.
4. Click **Classify** to write.

Only editable SI4 databases can be written. In a PGN or in the Clipbase, only the preview is possible.

### Find novelty

**Game > Find novelty...** finds the first move of the current game that **no other game** of the chosen database has played. Use it to see where a game leaves known theory.

1. Choose the reference **Database**.
2. Tick **Only older games** to compare only with games earlier than the date of the game.
3. Click **Find novelty**.

The result is "Novelty: 12.Nxe5" or "No novelty was found for this game.". Games that start from a position set up by hand have no novelty search.

## The opening trainer

The **opening trainer** draws lines of your repertoire for you to repeat from memory. It lives in the **Play > Opening trainer...** menu (`Ctrl+Shift+F6`) and is described in the [Training](08-treinar.md#opening-trainer) chapter.

## See also

- [Databases](03-bancos-de-dados.md)
- [Searches](04-buscas.md)
- [Engines and analysis](06-engines-e-analise.md)
- [Training](08-treinar.md)
- [Glossary](14-glossario.md)
