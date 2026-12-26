# Playing

**In this chapter:** how to play the computer (a normal game, with a clock, or the tactical game), how to run tournaments between engines, how to play over the internet on Lichess and FICS, how to use an electronic board, how to set the sounds and how to resign, ask for a rematch and offer a draw.

## Playing the computer

Choose **Play > Play against the engine...** (`Ctrl+Shift+P`). You need at least one UCI engine registered (see [Engines and analysis](06-engines-e-analise.md#managing-engines)). If there is none, the window says "There is no UCI engine registered" and offers the **Open Engines...** button.

### Setting up the game

1. **Engine**: choose your opponent. **Configure engine...** opens the engines window.
2. **You play**: **White**, **Black** or **Random**.
3. **Time control**: choose the **Mode**:
   - **Clock with increment**: each side has a total time (**White time**, **Black time**, in minutes) plus an increment per move (in seconds). This is the serious game, with a clock.
   - **Time per move**: the engine thinks for the same time on every move.
   - **Fixed depth**: the engine searches to a depth (in plies).
   - **Fixed nodes**: the engine calculates a fixed number of positions.
4. **Start position**: **New game**, **Current position** (the one on the board) or **Specific opening**. For the last one, write one line per opening, as `Sicilian: 1.e4 c5 2.Nf3 d6`; the engine plays the moves of the line.
5. **Opening book**: tick **Play from a book**, choose the file (**Choose file...**) and whether the engine uses the **Weighted random** or the **Best move** of the book.
6. **Engine strength**: if the engine declares them, you can **Limit strength (UCI_Elo)** or use the **Skill Level**.
7. **Help and thinking**:
   - **Let the engine think on my time (ponder)**: the engine keeps calculating while you think. The engine has to offer the Ponder option.
   - **Coach watches my moves (a second engine)**: a second engine comments on every move of yours ("good move", "inaccuracy", "mistake", "blunder"). It has to be an engine other than your opponent. The **Show the better move when mine was weak** and **Show the loss in pawns** options set what it says.
8. **Record**: **Store the clock in the move comments**.
9. Click **Play**.

### During the game

The panel shows "Against *the engine's name*", whose turn it is and the clocks. The buttons are:

- **Resign**: gives up the game; it is saved as a loss (MyChess asks first).
- **Offer draw**: proposes a draw to the engine. If it declines, "The engine declined the draw." appears.
- **Take back**: undoes your last move and the engine's reply. It is switched off while the coach is on.
- **Restart**: starts again with the same settings.
- **Quit**: leaves the game without a result and without saving.
- **Resume**: goes on with a paused game.

If you leave the book while it still has moves, MyChess asks "Leave the book?". The same goes for leaving a specific opening ("Leave the line?").

While the engine is playing, the game cannot be edited ("The game cannot be edited while the engine plays."). If the engine stops answering, the game is paused and you can **Continue with** another engine or **End game**.

**Premove against the engine.** On the engine's turn you can already drag a piece to set your next move (a *premove*). `Esc` or the right mouse button cancels it. The **Premove** box under the board turns the feature on and off. Castling is accepted too, and a promotion set in advance becomes a queen against the engine.

### Chess960 game

**Play > New Chess960 game...** asks for the number of the starting position (from 0 to 959; 518 is the standard arrangement) or draws one with **Random**, and **Start game** puts the position on the board. To play the engine, use **Play > Play against the engine...** afterwards with **Current position**. The engine has to offer the `UCI_Chess960` option; if it does not, MyChess says so and does not start the game.

### Game over

The game ends by checkmate, stalemate, insufficient material, the 50-move rule, threefold repetition, time, resignation or a draw by agreement. In the **Game over** box, click **Save game** to keep it in the database of the current slot (or in a PGN, if the database is read-only). The result stays with the game. To play again with the colors swapped, use **Rematch**.

## Tactical game

The **tactical game** is a game against an engine whose **strength is limited to an Elo**, so you can train against an opponent at your own level. Choose **Play > Tactical game...** (`Ctrl+Shift+F7`).

- **Elo of the engine**: the strength you want. MyChess uses the engine's `UCI_Elo` option; if it has none, it uses `Skill Level`; if it has neither, it caps the depth (and the strength is then only approximate).
- **Change the Elo after each game**: the Elo goes up when you win and down when you lose, by the **Step** you chose.
- **Start position**: **New game**, **Current position**, **Specific opening**, **Problem of the tactics training**, a **FEN** or a random position from a file or from the current database.
- MyChess keeps your **score** (wins, draws, losses, best streak and the highest Elo you beat). **Reset the score** asks for confirmation.

## Tournaments between engines

To compare engines, or to test one of them against several, choose **Play > Tournament between engines...** (`Ctrl+Shift+R`).

1. Under **Participants**, **Add engine** (at least two). Each one can have its own options, in the form `Name=Value; Name=Value`.
2. Under **Tournament**, choose the **Format**: **Round robin**, **Carousel** or **Gauntlet** (for that one, choose the **Tested engine**), and the **Games per pair**.
3. Under **Time**, the same control as in a normal game (clock with increment, time per move, depth or nodes). MyChess shows an estimate ("12 games, at most 1 h").
4. Under **Openings**, the games start from the **Initial position**, the **Current position**, a **Book** or a **Suite of openings** (an EPD or PGN file, in order or at random). **Same opening for both games of a pair** keeps the duel fair.
5. Under **Engines**: **Think on the opponent's time (ponder)**, **Start the engines again before every game**, **Hash** and **Threads**.
6. Under **Adjudication**, MyChess can end decided games without waiting: **Adjudicate a won game** (the score and the number of moves in a row), **Adjudicate a drawn game**, **Draw at a number of plies** and **Adjudicate with the Syzygy tablebase**.
7. Under **Failures**, choose what to do with a game in which an engine crashes or loses on time.
8. Under **Recording**, choose the format of the comment with the score and whether the clock and the time of each move are stored.
9. Click **Start**.

The **Tournament panel** (**Play > Tournament panel**) has the **Live**, **Pairings**, **Standings**, **Crosstable** and **Log** tabs, and the **Pause**, **Continue**, **Stop after this game**, **Skip game** and **End** buttons. The standings table also shows the Elo and the LOS (the probability that one engine is stronger than another).

The tournament is saved. To carry on with an interrupted tournament, use **Play > Resume a tournament...**. At the end, **Open PGN as database** opens the games that were played.

## Playing on Lichess

MyChess plays on [Lichess](https://lichess.org) through the official board interface. You need an ordinary user account (bot accounts do not work). Only standard chess is accepted; the Lichess variants do not work.

### Connecting

1. Choose **Online > Connect to Lichess...** (`Ctrl+Shift+O`).
2. The simplest way is **Log in with the browser**: MyChess opens lichess.org so you can authorize the program there. If the browser does not open, copy the authorization link.
3. The other way is to create a **personal access token**: click **Copy the link to create the token**, open it in the browser, create the token with the scopes shown and paste it into **Personal access token**. The token is never displayed and never written into the settings.
4. Choose where to keep the token: **In the keychain of the system (recommended)**, **In a file only you can read** or **Do not keep it (this session only)**.
5. Click **Connect**.

**Online > Sign out** disconnects. To revoke the token for good, go to lichess.org/account/oauth/token.

### Fair play: what gets blocked

To respect the Lichess rules, **while you play an online game** MyChess switches off engines, the opening tree, tablebases and position searches. The remark is "Online game: assistance disabled". It holds from the moment the game starts until it ends. If a game ends oddly and the lock gets stuck, use **Online > Remove the assistance lock...** (only once you are sure the game is over).

### Finding a game

1. **Online > Find a game...** (`Ctrl+Shift+U`).
2. Choose **Minutes** and **Increment (s)**, whether the game counts for the rating (**Rated game**) and the color (**Random**, **White** or **Black**).
3. Click **Search**. MyChess shows "Looking for an opponent...". **Stop looking** cancels it.

Lichess only accepts rapid or slower time controls for a search.

### Challenging a user and answering challenges

- **Online > Challenge a user...**: type the name on Lichess and the time control (blitz or slower). You can **Withdraw the challenge**. If the user declines, MyChess shows the reason.
- **Online > Incoming challenges (N)...**: lists the challenges with **Accept** and **Decline**. Challenges of variants or time controls MyChess does not play show up as "MyChess cannot play this one".

### During the game

The clock is the server's. The buttons of the panel are: **Resign**, **Abort** (only before the game really starts), **Offer draw**, **Accept draw** and **Decline**, **Ask for a takeback** (plus **Accept takeback** and **Decline takeback**), **Claim victory** and **Claim a draw** (when the opponent leaves) and **Rematch**.

The **premove** lets you set your next move during the opponent's turn; `Esc` cancels it. If the move calls for a promotion, MyChess asks which piece.

A finished game is kept in the Clipbase ("The game was stored in the Clipbase."). If you close the program in the middle of a game, the clock keeps running on the server.

### Watching

**Online > Watch a game...** opens a game in progress or one that is over. Paste the link or the 8-character id. Games in progress arrive delayed by 3 moves. **Stop watching** closes it.

### Lichess Arena tournaments

*Status: planned. It does not exist yet.* The plan is to join Arena tournaments by link or code, play, follow the standings and create tournaments. Only the time controls the Lichess board interface accepts (8 minutes or more) would work.

## Playing on FICS

**FICS** (Free Internet Chess Server) is a free chess server, old and well attended. Open it with **Online > FICS...**.

1. Leave the name empty to play as a guest, or type your FICS handle and password. **Careful**: the FICS protocol is not encrypted and the password travels in clear text. Use a password that you use nowhere else.
2. Click **Connect** (or **Connect as guest**).

The FICS window offers:

- **Seek graph**: every dot is a player looking for a game (with the rating and the time control). Click a dot to see the details, then click **Play this seek** to accept it.
- **Find an opponent**: **Seek** posts an advertisement of your own and **Withdraw** cancels it. **Challenge** invites a player by name.
- **Offers**: challenges, draws, takeback and abort requests, with **Accept** and **Decline**.
- **Observe**, **Follow** and **Examine**: follow other people's games (up to 8 at once), follow one player from game to game or examine a game. **Show** brings an observed game onto the board and **Stop** leaves it.
- **Lectures (channel 24)** and the command line for any FICS command.
- **Settings**: **Premove**, **Save the time spent on each move ([%emt])**, **Save the clock of each move ([%clk])** and automatic **Promotion**.

As on Lichess, the assistance is switched off while you play ("A game started: assistance is disabled."). On FICS you can only resign; there is no rematch. MyChess shows the response time ("ping").

## Electronic board

*Status: ready in the program; testing with real boards is still missing.*

**Tools > Electronic board...** ties MyChess to a physical board, so the moves made with the pieces show up on screen.

- **Novag Citrine (serial port)**: choose the **Serial port** (**Refresh** looks for the ports) and click **Connect**.
- **DGT or other (driver program)**: choose the **Driver program** and the **Driver parameters** (two letters: `l` or `r` for the side of the clock; `a`, `b` or `w` for the moves sent for both, Black or White).

Once it is connected, the window shows the clocks, the last move received and whether the board and the game match ("The board and the game agree."). **Synchronise** fixes differences, **Rotate** turns the board around and **Moves sent for** filters the side. Illegal moves from the board are ignored and appear in the **Console**.

Only boards of those two kinds are supported.

## Sounds

Open **View > Sounds…**.

- **Play sounds** turns every sound on and off, and **Volume** sets the volume.
- **Sound for each new move**, **Sound when moving forward** and **Sound when moving back**.
- **Same tick for every move** uses a single sound for every move.
- **Sound pack**: choose the set of sounds. The **Default (synthesized)** one comes with the program; other packs appear here. To add a pack of your own, open the folder with **Open sounds folder** and copy one folder per pack. The pack shows its author and license.
- **Say the move** announces the move out loud, if you have the word files in the **Sounds folder** (names such as `King.wav`, `a.wav`, `1.wav`, `Check.wav`, `Mate.wav`, as in Scid vs PC).
- **Test** plays a sample sound.

Without a sound card the program works as usual, only silently.

## Resigning, rematch and draws

These commands work in every mode of live play:

- **Game > Resign** (or the **Resign** button): gives up the game in progress, after a question. Against the engine and on Lichess, the game is saved as a loss.
- **Game > Rematch** (or the **Rematch** button): plays again against the same opponent **with the colors swapped**. It does not exist on FICS.
- **Offer draw**: proposes a draw. The engine or the opponent accepts or declines.

## Limits

- There is no correspondence chess (Xfcc, relays, e-mail). For long games, use Lichess.
- Online, only standard chess is accepted.
- Only UCI engines play against you; XBoard engines are for analysis.

## See also

- [Engines and analysis](06-engines-e-analise.md)
- [Training](08-treinar.md)
- [Openings](05-aberturas.md)
- [Keyboard shortcuts](12-atalhos-de-teclado.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
