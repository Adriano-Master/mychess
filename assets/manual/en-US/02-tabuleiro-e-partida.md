# The board and the game

**In this chapter:** how to play moves on the board, walk through the game, create variations, write comments, use annotation symbols, undo mistakes, turn the board around, choose how the moves are shown, copy and paste games and positions, set up a position and what to do about Chess960.

## Playing a move

You have three ways to play:

1. **Click and click**: click the piece (the target squares are marked) and click the target square.
2. **Drag**: hold the piece, drag it to the target square and drop it. If you drop it outside the board, nothing happens.
3. **Type**: with the board in focus, type the move, such as `Nf3` or `e2e4`. The piece letters are the English ones: `K` king, `Q` queen, `R` rook, `B` bishop and `N` knight (the pawn has no letter). The status bar shows what you typed and the moves that are possible. Press `Enter` to confirm and `Esc` to clear what you typed.

MyChess only accepts legal moves. If you try an illegal move, the remark **Illegal move** appears in the status bar.

### Pawn promotion

When a pawn reaches the last rank, a column with the pieces **Queen**, **Rook**, **Bishop** and **Knight** appears. Click the piece you want. `Enter` picks the queen and `Esc` cancels the move.

### Null move

Dragging the king onto the other king plays a **null move** (passing the turn). It is meant for analysis and is not a real move. It is not allowed while the king is in check.

### When there is already a move in the position

If you play a move other than the one already in the game, MyChess asks what to do (**Replace move?**):

- **Replace move**: swaps the move and **deletes** every move that follows.
- **New main line**: your move becomes the main line, and the old one becomes a variation.
- **Add variation**: your move becomes a variation and the main line stays as it is.
- **Try variation**: opens trial mode (see below).

At the end of the game, the move is simply added, with no question. If you play a move that is already in the game (in the main line or in a variation), MyChess just goes to it.

## Walking through the game

Use the buttons of the command bar, below the move list, or the keyboard.

- `Right arrow`: one move forward.
- `Left arrow`: one move back.
- `Down arrow`: ten moves forward.
- `Up arrow`: ten moves back (or out of the variation, if you are in one).
- `Home`: the start of the game. `End`: the end of the game.
- `Ctrl+G`: asks for a move number and goes to it. Add `...` or `b` to go to Black's move.
- A click on any move in the list goes straight to it.
- The **Autoplay** button walks forward on its own, one move every 5 seconds by default. Click it again to pause.

When the game has variations, the command bar offers **Enter variation** (`V`) and **Exit variation** (`Z`). On the way in, if there is more than one variation, MyChess shows the **Variations** window so you can pick the line.

## Variations

A **variation** is an alternative line from a position.

### Creating a variation

There are two ways:

- Play a move other than the one already there and choose **Add variation** in the question.
- Use **Add variation** in the command bar (`Ctrl+A`) and then play the first move of the variation.

### Changing existing variations

Right-click a move in the move list to open the context menu:

- **Promote variation**
- **Make first variation**
- **Delete variation**

### Trial mode

**Trial mode** lets you try moves out without spoiling the game. Turn it on with **Try variation** (`Ctrl+T`). When you leave the mode, everything you did in it is discarded. Inside it, **Undo** is switched off and some tools (such as automatic annotation) ask you to leave first.

## Comments

Every move can carry a **comment** before or after it. There is also a comment at the start of the game.

1. Go to the move (or right-click it and choose **Edit comment**).
2. Open the **Comment** tab, or press `Ctrl+E` to open the **Comment editor**.
3. Type the text in the **Type a comment…** box.
4. The comment is saved when you leave the box or move to another move. You can also click **Save**.

To erase it, click **Clear** or use **Delete comment** in the move menu.

A comment may hold markup codes, which MyChess draws on the board (see the next section).

### Drawing arrows and colored squares

You can mark the board to explain an idea:

- **Right-click a square**: draws or erases a circle.
- **Right-click and drag from one square to another**: draws or erases an arrow.
- The color depends on the key you hold: no key, green; `Shift`, red; `Ctrl` (`Cmd` on macOS), yellow; `Alt`, blue.

The marks are stored in the comment on the move, as codes such as `[%csl ...]` and `[%cal ...]` (a standard other programs use as well). If you would rather not see those codes in the move list, turn on **Hide square/arrow codes** in the display options of the notation. To hide the marks on the board, untick **View > Show colored squares and arrows**.

## Annotation symbols (NAGs)

**NAGs** are the symbols that judge the quality of a move or of a position, such as `!` (good move), `?` (mistake), `!?` (interesting), `+-` (White is winning) or `=` (equal position).

There are three ways to add them:

- In the **Comment editor**, in the **Annotation symbols** section, click the symbol.
- In the move menu, under **Annotations**.
- By **typing** with the board in focus. The symbols `!`, `!!`, `?`, `??`, `!?`, `?!`, `=` and `~` need `Enter` at the end (type `!` and `Enter`, for example). The symbols `+-`, `+/`, `+=`, `-+`, `-/` and `=+` take effect as soon as you type the last character. A sequence only counts if you type the keys within 1.5 seconds.

A move can carry several symbols. If you would rather see numbers (`$1`, `$2`) instead of the symbols, turn off **Symbolic annotations** in the display options of the notation.

## Undo and redo

- **Undo**: `Ctrl+Z` (or **Edit > Undo**).
- **Redo**: `Ctrl+Y` or `Ctrl+Shift+Z`.

MyChess keeps the last 20 editing steps.

## Removing parts of the game

In the **Edit > Remove** menu (and in the context menu of the move list) you find:

- **Comments**: removes every comment in the game.
- **Variations**: removes every variation.
- **Moves after this position**: removes what comes after the current move (the `Delete` key does the same).
- **Moves before this position**: the game now starts at the current position.

Each one asks for confirmation before it removes anything. You can undo it afterwards with `Ctrl+Z`.

## Flipping the board

Use the **Flip board** button, **Game > Flip board** or `Ctrl+F`.

## The move list (notation)

The notation panel shows the moves of the game. Click a move to go to it. Hover the mouse over a move to see a preview of the position (the **Board preview on hover** option).

In **View > Notation list** and in the options button of the panel you choose:

- **Layout**: **Table** (two columns, White and Black), **Indented text** (variations are indented) or **Running text**.
- **Piece symbols**: shows piece icons (♘♗) instead of letters (N, B). See the [Glossary](14-glossario.md).
- **Time column**: shows the time spent, when the game has it.
- Other options: **Indent comments**, **Bold main line**, **Show comments**, **Show variations**, **Show result**, **Space after move numbers** and **Header** (**Full**, **Short (3 lines)** or **Hidden**).

The **Copy game to clipboard** and **Save game as…** buttons are in the same panel.

## Game information

The **Information** tab shows the players, the event, the result and the ECO code. To edit that data, choose **Game > Game information...** (`Ctrl+Shift+H`). The window has these fields:

- **White**, **Black**, **Event**, **Site**, **Round**: as you type, MyChess suggests names that already exist in the database.
- **Date** and **Event date**: year, month and day. Use `?` for what you do not know (`2024.??.??`, for example). **Today** fills in today's date and **=Date** copies the date of the game into the date of the event.
- **Result**.
- **ECO code**: **Classify** fills in the code from the moves (it needs the ECO file; see [Openings](05-aberturas.md)).
- **Extra tags**: name and value pairs, such as `Annotator "Anand"`.

MyChess warns you when a field holds an invalid value, for example "The year must be between 0 and 2047." or "Rating must be between 0 and 4000.".

## Copy and paste

- **Copy FEN** (`Ctrl+Shift+C`): copies the current position. A **FEN** is a line of text that describes a position.
- **Paste FEN** (`Ctrl+Shift+V`): starts a new game from the copied position. If the text is not a valid FEN, MyChess says so and changes nothing.
- **Copy PGN**: copies the whole game as PGN text.
- **Paste PGN...** (`Ctrl+Shift+I`): opens a window where you paste the text of a game. If the text holds more than one game, MyChess shows the list so you can choose. The **Insert current game** button puts the game that is open into the field. The window lists the problems found in the text.

If the current game has changes, MyChess asks before it replaces it: **Save**, **Don't save** or **Cancel**.

## Setting up a position

To study a problem or an endgame, build the position piece by piece:

1. Choose **Edit > Set up position...** (`Ctrl+Shift+B`).
2. Click a piece in the palette and then the squares of the board. Click the same piece again to erase it. The right button clears a piece, the middle button picks up the piece on a square and the mouse wheel changes the piece.
3. Set the **Side to move**, the castling rights (**White O-O**, **White O-O-O**, **Black O-O**, **Black O-O-O**), the **En passant file**, the **Move number** and the **Half moves**.
4. Use the **Clear board**, **Initial board**, **Swap colors**, **Invert** and **Transpose** shortcuts when they make sense. **Paste FEN** fills everything in from a line of text.
5. Click **OK**.

The window warns you about positions that cannot happen: "There must be exactly one white king", "The kings cannot touch each other", "The side that is not to move is in check", "A pawn cannot stand on the first or the eighth rank". Fix the problem to go on.

When you confirm, MyChess opens a **new game** that starts from that position.

## Chess960

**Chess960** (also called Fischer Random chess) starts with the pieces in a drawn order. MyChess reads and writes Chess960 games in PGN and plays them correctly, castling included. When it reads a Chess960 PGN, it shows the remark "The game is Chess960".

*Status: under development (setting up a Chess960 position by hand and storing it in SI4 databases is still missing).*

Current limits:

- In **Setup board**, the remark "Chess960 positions cannot be set up by hand yet" appears.
- The Scid database format (SI4) makes no room for Chess960. Use PGN files to keep those games.
- Polyglot opening books do not take Chess960.

## See also

- [Databases](03-bancos-de-dados.md)
- [Openings](05-aberturas.md)
- [Engines and analysis](06-engines-e-analise.md)
- [Keyboard shortcuts](12-atalhos-de-teclado.md)
- [Glossary](14-glossario.md)
