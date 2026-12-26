# Players and tournaments

**In this chapter:** how to find players and tournaments inside a database, see the information of a player, correct the spelling of names, build the table of a tournament, see statistics and graphs of the filter and use the piece tracker.

*Status of this chapter: in development. The windows described here already exist, but the final review and the visual check in a real window are still missing. What is pending for each feature is marked below.*

All these tools are in the **Statistics** menu and act on the database of the current slot.

## Player finder

*Status: in development (the window works; the review of the last round of fixes is missing).*

The **player finder** lists the players of a database, with the number of games of each one. Open it with **Statistics > Player finder...** (`Ctrl+Shift+F5`).

The columns are **#** (rank), **Games**, **Oldest**, **Newest**, **Country**, **Elo** and **Name**. Click a header to sort.

The fields above the list filter what you see:

- **Games**: the smallest and the largest number of games of the player.
- **Player**: part of the name.
- **Elo**: the highest rating of the player in the database. Some values come from the spelling file (and are estimated).
- **Country**: `no` hides the column; `yes` shows the country of everybody; or type the start of a country code (such as `BRA`).
- **List size**: how many players to show.

**Defaults** restores the starting values and **Update** builds the list again. If the database changed while the list was being built, the notice is "The database changed while the list was made; ask again."

A double click on a player opens the player information (see the **Player information** section, below).

## Tournament finder

*Status: in development (same as the player finder).*

**Statistics > Tournament finder...** (`Ctrl+Shift+F4`) lists the tournaments the database holds. A tournament is a set of games with the same event, site and nearby dates. The columns are **#**, **Date**, **Players**, **Games**, **Elo**, **Event**, **Site**, **Winner** and **Runner-up**.

Filter with the fields **Games**, **Players**, **Mean Elo**, **Date**, **Event**, **Site**, **Player** and **Country**.

Click a tournament and choose:

- **Crosstable** (or double click): opens the [crosstable](#crosstable).
- **Show in filter**: the filter is left with the games of the tournament only.
- **Load first game**.

## Player information

*Status: in development (the photo of the player and the Edit name button are missing).*

**Statistics > Player information...** opens the summary of a player, the last one you looked up or the White player of the current game.

The window shows:

- the **Title**, the **Country**, the **Born** date, the **Peak rating** and the **Biography**, when the spelling file (see the next section) has that data;
- a link to the **FIDE profile**, which opens in the browser;
- the total of games, their period and how many are wins, losses and draws, with **White** and **Black** apart;
- the **Most common openings as White** and **as Black**;
- the **Rating history**;
- the buttons **Lookup name**, **Tournaments** (opens the tournament finder for the player), **Edit ratings** and **Recent players**.

The numbers can be for **All games** or only for the **Filter games**. **Against** *name* shows the record against one opponent.

If the database does not hold that name, the notice is "This name is not in the database." Without a spelling file there is no title, country or biography. When the name matches only in part, the window warns "Approximate data: the name only starts like the player's." and lists the "Possible matches".

## Spell-check names

*Status: in development (a test with the real spelling file of Scid vs PC and a progress bar while the file is read are missing).*

A database full of imported games usually has the same player written in several ways: "Kasparov, Garry", "Kasparov, G." and "Garry Kasparov". The **spell-check** replaces every variant with the correct form.

It uses a **spelling file** (`spelling.ssp`), which is a list of correct names. The file comes with Scid vs PC; MyChess **does not include it**. `.ssp.gz` is accepted as well.

### Loading the spelling file

1. Choose **Database > Spelling file > Load spelling file...** and pick the `spelling.ssp`.
2. MyChess reads the file and says "Spelling file loaded: N players, N events, N sites, N rounds."
3. The other commands of the menu: **Reload spelling file**, **Unload spelling file** and **Cancel loading the spelling file**.

### Correcting the names

1. Choose **Database > Spell-check names** and then **Player names...**, **Event names...**, **Site names...** or **Round names...**.
2. MyChess scans the database and lists the corrections: **Name in the database**, **Correct name**, **Games** and **Life** (the years of the player's life, used so that names from different periods are not swapped).
3. Tick the corrections you want to apply (**Tick all** and **Untick all** help). The **Ambiguous** ones (names that match more than one correct name) are never ticked, and you see them by turning **Ambiguous** on. **Surnames** also looks at names that are only a surname.
4. Click **Make corrections** and confirm. **Careful: this cannot be undone.** Make a copy of the database first.

MyChess only corrects editable SI4 databases; on a read-only database the notice is "This database cannot be changed."

### Adding Elo ratings to the games

**Database > Add Elo ratings...** adds the Elo of the players to the games that have none, using the ratings of the spelling file (the `%Elo` lines). Choose **All games** or **Games of the filter**, tick **Overwrite existing ratings** if you want and click **Check** to see how many ratings would be added before **Add ratings**.

## Crosstable

*Status: in development (the interface still needs a review, the title, country and age of the players are missing, and tournaments with hundreds of players need to be faster).*

The **crosstable** (or tournament table) shows the result of each player against each other. Open it with **Statistics > Crosstable** with a tournament game loaded, or from the tournament finder. If the current game is not from a tournament, the notice is "Load a game from a database to see its tournament."

### Formats

In **Format**, choose:

- **All-play-all**: a grid with the results of each pair;
- **Swiss**: one row per player, with the opponent and the result of each round;
- **Rounds** (knockout);
- **Automatic**: MyChess chooses.

### Options

- **Sort by**: **Score**, **Name**, **Country** or **Rating**.
- Extra columns: **Ratings**, **Titles**, **Ages in years**, **Nationalities** and **Win/Loss/Draw**.
- **Tie-break scores**, with the criteria **Tie-break by head-to-head** and **Tie-break by wins** (and also Sonneborn-Berger and Buchholz).
- **3 points for a win**.
- **Include deleted games**.
- **Color information (Swiss only)** and **Numbered columns (all-play-all only)**.
- **Group scores** and **Color alternate rows**.

### Using the table

- Click a cell to see the game it stands for and **Load** or **Browse** it.
- **Set filter** leaves only the games of the tournament in the filter; **Add to filter** adds them.
- **Copy** copies the table as text. **Save as text**, **Save as HTML** and **Save as LaTeX** write files.
- **Refresh** builds the table again after the database changed.

The table takes up to 1000 players. Beyond that the notice is "Player limit of 1000 reached. The table is incomplete." For tournaments too large for a grid, use the **Swiss** format.

## Statistics and graphs of the filter

*Status: in development (review and visual check are missing).*

The **Statistics** menu shows numbers and graphs about the games of the filter.

### Statistics

**Statistics > Statistics** shows a table with the score of White in groups of games: all games, games in which both players have a minimum rating (**Both rated:** 2200, 2300...) and ranges of years. The columns are **Criterion**, **Games**, **1-0**, **=-=**, **0-1** and **Score**. In **Options** you choose the rating and year values.

### Filter graphs

**Statistics > Relative filter graph** and **Absolute filter graph** show how the games of the filter are spread by **Decade**, **Year**, **Rating** or **Moves**:

- The **relative** one shows the frequency per thousand games of each bin, to compare with the rest of the database.
- The **absolute** one shows the number of games.

In **Options**: the axis (**From**, **To**, **Step**), **Estimate** and **Show dots**.

### Player ratings

**Statistics > Player ratings** draws how the rating of up to 9 players changed over the years. Type a name and click **Add**, or use **Players of the game** to add both players of the current game. In **Options**: **First year**, **Lowest rating**, **Only games in the filter** and **Show dots**.

## Piece tracker

*Status: in development (review and visual check are missing).*

The **piece tracker** shows, as a heat map over the board, **where a piece usually goes** in the games of the filter. It is useful to see, for example, where White's light-squared bishop stands in the games of an opening. Open it with **Statistics > Piece tracker**.

1. Click a piece on the picking board: the left button chooses one piece; the right button also chooses its "sisters" (both knights, for instance).
2. In **Statistic**, choose **% of games with a move to the square** or **% of time on each square**.
3. In **Moves**, choose which move to start from and which to stop at.
4. In **Color**, choose the color scheme (**Black**, **Red**, **Yellow**, **Cyan**, **Blue** and the **inverted** versions).
5. Click **Update**. The heat map paints each square; hover the mouse to see the count and the percentage. The **Squares by count** list sorts the squares.

The count uses the games of the filter; the panel says how many games were followed and how many were left out ("own start position, too short or unreadable").

## See also

- [Databases](03-bancos-de-dados.md)
- [Searches](04-buscas.md)
- [Maintenance and reports](10-manutencao-e-relatorios.md)
- [Glossary](14-glossario.md)
