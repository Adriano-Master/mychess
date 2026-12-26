# Searches

**In this chapter:** how to find games in a database: by the data of the game (the header), by the position on the board, by material and by patterns, by a sequence of moves and by tactics. It also shows how to combine searches and how to save a search to repeat it later.

## How the searches work

Every search acts on the **filter** of the current database (see [Databases](03-bancos-de-dados.md#the-filter)). After the search, the game list shows only the games that matched, and the counter says how many there are ("12/5000").

Every search window asks what to do with the filter that is already there:

- **Reset filter** (or **Search all games**): ignores the current filter and searches everything. That is the starting choice.
- **Restrict filter (AND)**: searches only among the games that are already in the filter. Use it to narrow things down: first by position, then by material, for example.
- **Add to filter (OR)**: adds the games found to the current filter.

During a long search a progress bar appears ("1200 / 5000 games") along with the **Stop** button. If you stop it, the filter stays as it was. If the database changes during the search, the result is dropped and MyChess tells you.

The searches live in the **Search** menu and only work with a database open. The **Advanced search** window names the database to search in the **Search in database** field.

## Search by header

*Status: under development (the header search window is missing; the search engine itself is ready).*

The header search finds games by the data of the header: players, event, site, date, result, Elo, ECO code and other fields. There is no window for it in the **Search** menu yet.

While the window does not exist, use the **quick search of the game list**, which has a text box and two buttons:

1. Type part of a name, event, site or date in the **White, Black, Event, Site or Date** box.
2. Click **Find the next game that contains the text** to jump from one game to the next, or **Keep only the games that contain the text** to narrow the filter.
3. To require several terms at once, separate them with `+`: `Kasparov+Karpov`.

The details are in the [Databases](03-bancos-de-dados.md#the-filter) chapter.

## Search by position

Choose **Search > Current board...** to find games that went through the position on the board. The **Advanced search** window opens on the **Position** tab.

1. In **Position**, choose where the position comes from: **From the board** (the current position) or **From a FEN** (type or paste a FEN in the **Type a FEN** box).
2. In **Search type**, choose how strict it is:
   - **Exact**: every piece on the same square.
   - **Pawns**: the same material, with every pawn on the same square.
   - **Files**: the same material, with the pawns on the same files.
   - **Any**: the same material, with pieces and pawns on any square.
3. Tick **Look in variations** if you want the search to look at the variations of the games too, and not only at the main line.
4. Tick **Ignore colors** to find the position with the colors swapped as well (the "mirrored" position).
5. Choose the filter setting and the database to search.
6. Click **Search**.

One thing matters here: the search **does not compare** the castling rights or the en passant square. Two positions that differ only in those count as the same.

The result appears below, as "340 / 5000 (1.2 s)". If some games could not be read, MyChess says how many ("3 unreadable"). To look at a game that was found, double-click it in the list; the board goes to the position you searched for.

Tips:

- To study an opening, go to the position in the game and search. The [opening tree](05-aberturas.md) does this on its own at every move.
- With **Pawns**, the search finds every game with the same pawn structure, which helps when you study the typical plans of a structure.

## Search by material and patterns

Choose **Search > Material and patterns...** (the **Material** tab). This search finds games by the **number of pieces** or by **patterns** of placement.

### Material

In **Material** you set, for **White** and for **Black**, how many pieces of each kind (**Queen**, **Rook**, **Bishop**, **Knight**, **Minor**, **Pawn**) the game must have. Each kind has a range (from so many to so many pieces). The shortcuts help:

- **Zero**: no piece of that kind.
- **Any**: no restriction.
- **Current board**: uses the material of the current position.
- **Common endings**: fills in the range for a known ending. There are 13, such as **Pawn endings**, **Rook and pawn against rook**, **Rook endings**, **Bishop endings**, **Bishop against knight**, **Knight endings**, **Queen endings**, **Queen and pawn against queen** and **Bishop pair against knight pair**.

Other options:

- **Material difference**: White minus Black, counting queen 9, rook 5, bishop 3, knight 3 and pawn 1.
- **Bishops on squares**: **Either**, **Same color** or **Opposite color**.
- **Move number range**: the moves over which the position must hold.
- **Match for at least**: how many half moves in a row the material must last (to skip brief passages).
- **End position only**: looks at the end of the game alone.

### Patterns

In **Patterns** you set, for each piece (White king, White queen... Black pawn), a file, a rank or both, and you choose **Yes**, **No** or **?** (either way). The **Common patterns** button offers 14 ready-made patterns, such as **White isolated queen pawn**, **Maroczy bind**, **Fianchetto on light squares**, **Kings on c1 and g8** and **Pawn couple c3 and d4**. **Clear** empties everything. A pattern needs a file, a rank or both.

## Search by a sequence of moves

Choose **Search > Moves...** (the **Moves** tab) to find games that hold a sequence of moves.

1. Type the moves in the **Moves** box, in SAN, separated by spaces: `e4 e5 Nf3`. The piece letters are the English ones: `K` king, `Q` queen, `R` rook, `B` bishop and `N` knight.
2. Use `?` in place of a move that may be any move. The first move cannot be `?`.
3. In **Side to move**, choose **White**, **Black** or **Both**.
4. **Check test**: with **Check** or **Mate**, the `+` and `#` signs are compared too (slower).
5. Tick **Look in variations** if you want.
6. Click **Search**.

If a move cannot be read, the remark says which one ("`Xyz` is not a move in SAN").

## Tactics and patterns

Choose **Search > Tactics and patterns...** to find games with a tactical motif or a structure. It is a search of MyChess's own, and you do not have to write any code: you choose and click.

The window has two tabs: **Ready-made** and **Custom**.

### Ready-made

Pick a tactic and click **Search**. The choices are:

- **Mate in N** (choose the number of moves to mate, and whether it is a mate that was played or any mate that was available)
- **Pin**, **Fork**, **Skewer**, **Discovered attack**, **Double attack**
- **Sacrifice**, **Hanging piece**, **Passed pawn**, **Exposed king**, **Back-rank mate**, **Promotion**
- Structures: **Isolated queen's pawn** (White, Black or both sides), **Hanging pawns**, **Maróczy bind**, **Fianchetto** (light-squared bishop, dark-squared bishop or double) and **Opposite-side castling**

Every tactic shows a short explanation ("A piece attacks two targets worth taking at once."). Some have parameters, such as **Who** (White, Black or Either side), **Piece** and **Target piece**.

### Custom

To describe a scenario of your own, open the **Custom** tab (or click **Customize** on a ready-made tactic to copy it over). You build the pattern out of **cards**:

1. Click **Add condition** and pick a condition, grouped by kind: **Pieces and squares** (**Piece on squares**, **Material**, for example), **Relations** (**Attacks**, **Defends**, **Pins**, **Skewers**, **Forks**), **Tactics** (**Discovered attack**, **Double attack**, **Sacrifice**, **Mate in N**), **Structure and king safety** (**Passed pawn**, **Isolated pawn**, **Doubled pawns**, **Exposed king**, **Bishop pair**) and **Move and state** (**Side to move**, **Phase**, **State**, **Previous move**, **Next move**, **Game result**).
2. Click the card and fill in its fields. To pick squares, click them on the board (**Click squares to choose them**) or use the squares you marked on the board (**Use marked squares**).
3. Group conditions with the **All of these (AND)**, **Any of these (OR)** and **Not this (NOT)** groups. **Move up**, **Move down**, **Wrap in**, **Unwrap** and **Remove** rearrange the cards.
4. Give the pattern a **Name** and, if you want, a description.

In **Where to look**, set the filter setting, the database, the **Move number** (a range of moves) and **Must hold for at least** (how many half-moves the condition must last). **Final position only** looks at the end of the game alone.

Before you run it on the whole database, click **Test on this game**: MyChess says at how many positions of the game on the board the pattern holds ("Holds at 3 positions of this game"), without touching the filter.

### Results and occurrences

When the search is done, the window shows "N / total games (time)". If the search is a big one, MyChess warns you first ("This search may take a long time...") and you choose **Search anyway** or **Cancel**.

When you load a game that was found, a bar shows **Occurrence 1 of 3**, with buttons for the **Previous occurrence** and the **Next occurrence**. The board highlights the pieces and squares involved. **Show the board** hides the search window so you can look at the board, and **Tactics and patterns** brings it back.

### My patterns

The **Save pattern...** button keeps the pattern under the name you choose, and the **My patterns** section lists the saved ones so you can open them again or delete them. **Export...** and **Import...** exchange patterns with other people, in MyChess files.

*Status: ready; still without full hands-on checking in a real window and with large databases.*

## Saved searches

In the **Advanced search** window, the **Saved searches** section keeps the searches of each tab (position, material and moves):

1. Build the search.
2. Type a name in **Name of the search** and click **Save**.
3. To repeat it, pick the search in the list and click **Load this search**. The **Delete this search** button removes it.
4. **Import .sso** reads a material search saved by Scid vs PC.

For tactics and patterns, use **My patterns** (above).

## Limits

- MyChess does not reproduce CQL, the pattern search language of Scid vs PC. In its place it offers the tactics and patterns search described above.
- Searching very large databases can take a while. The progress bar and the **Stop** button are always at hand.

## See also

- [Databases](03-bancos-de-dados.md)
- [Openings](05-aberturas.md)
- [Training](08-treinar.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
