# Training

**In this chapter:** the four trainings of MyChess: tactics, calculation of variants, openings and endgames. For each one you see how to open it, the options, what a session looks like and what the score means.

The trainings are in the **Play** menu (**Training** group), except the endgame training, which is in the **Tablebases** panel. During any training the board is "locked" (you only play the answers of the exercise), and the game you are editing is set aside and given back when you close the training. The trainings do not run during an online game, and MyChess asks you to finish a game, a tournament or an analysis that is under way first.

## Tactics training

The tactics training shows a problem position and you have to find the solution. Open it with **Play > Tactics training...** (`Ctrl+Shift+X`).

### Setting it up

1. In **Training**, choose the kind:
   - **Mate in N**: you get a position with a forced mate and you have to play the right sequence.
   - **Best move**: find the best move of the position, as played in the game the problem came from.
2. In **Problems from**, choose the source:
   - **File (SI4 or PGN)**: click **Choose...** and pick the file.
   - **Current database (filter)**: uses the games in the filter of the open database.
3. **Only games with the Tactics flag (databases)**: uses only games marked as exercises (by the automatic annotation, for instance, which flags tactical exercises).
4. **Look for mates in the games without markers**: MyChess finds the mates in the games, even the ones that were never flagged.
5. **Order**: **In sequence** or **Random**.
6. For mates, **Shortest mate** and **Longest mate** limit the size of the problem. If any problem is longer than the limit, the notice says how many were skipped.
7. Level filters: **Easiest difficulty**, **Hardest difficulty**, **Lowest rating**, **Highest rating**.
8. **Attempts per problem** and **Time limit (seconds)**; "off" turns the limit off.
9. **Show the problems already solved**, **Allow hints** and **Accept a mate that is up to two moves longer**.
10. **Ask the engine when my move is not the one of the game** (second opinion): if your move differs from the one played in the original game, an engine checks whether it is good as well.
11. Click **Start**.

### During the training

The title says "Mate in 3" or "Find the best move". Play the move on the board. MyChess answers:

- **Correct! Keep going: mate in 2**: the move is right; carry on.
- **Not that one: the forced mate is gone**, **A shorter mate exists** or **Not the best move**: try again.

The buttons:

- **Hint**: shows which piece to move and, on the second click, the move itself.
- **Show solution**: gives up and shows the solution on the board.
- **Try again**: sets the same problem up once more.
- **Next problem** (`Enter`): goes to the next one (skips this one if it is not solved).
- **Continue**: plays on against the engine from the position.
- **Close**: ends the training and gives your game back.

The result of each problem is "Solved at the first try!", "Solved, after some mistakes", "Solved, with a hint" or "The solution is on the board".

### Score

MyChess keeps your history: "Solved 40 of 50 (80%), streak 6 (best 11), average 24 s". **Reset score** erases the history of the mode and the problems solved from the current source (click again to confirm).

*Status: ready; still without a full manual check in a real window.*

## Calculation of variants

The **calculation of variants** trains a rare skill: calculating lines in your head, without moving the pieces. The method comes from the trainer Stoyko. Open it with **Play > Calculation of variants...** (`Ctrl+U`).

### How it works

1. Choose the **Position**: **Current position of the game** or a **FEN**.
2. Choose the **Engine** (**Automatic** uses a UCI engine from the list) and how many **Lines asked for** you have to give.
3. Engine options: **Engine lines at the start (MultiPV)**, **Engine thinking time at the start (seconds)** and **Time for each search of a line (seconds)**. **Time limit** sets how long you have.
4. **Show the pieces of the line on the board**: off, the board stays still and you calculate in your head (the hardest mode).
5. Click **Start**.

While the exercise runs, the engine analyzes the position in the background. You do the following:

1. Type a line in the **Moves** box in SAN or UCI notation, with the English piece letters (`N` knight, `B` bishop, `R` rook, `Q` queen, `K` king), for example `Nf3 d5 d4`. Press `Enter`. The board does not move.
2. End the line with your **evaluation** by clicking one of the symbols: `-+` (Black is winning), `-/+` (Black is clearly better), `=+` (Black is slightly better), `=` (equal), `+=`, `+/-` and `+-` (White is winning).
3. Repeat until you have given the lines asked for. **Take back** undoes the last move of the line in progress, and **Remove** drops a whole line.
4. Click **Done**. MyChess asks the engine to evaluate your lines.

### The result

MyChess shows:

- **Score: N out of 100**, made of three parts: the candidates you considered, how accurate your evaluations were and the quality of the lines, minus a penalty if you missed the crucial move.
- **Good moves found**: how many of the engine's good moves you included.
- **Crucial move missed**, if that happened.
- **Other good moves you did not consider**.
- For each line, what you said, what the engine says and whether the line holds ("the line holds" or "the line loses ground").

**Add to the game** adds your lines and the missed moves to the game as variations. **New exercise** sets up another one. The **Past exercises** section keeps the history, and **Review** shows the lines of an exercise again, without an engine. **Clear history** erases everything.

*Status: ready; the weights of the score still need tuning against real games, and a test with a real engine is missing.*

## Opening trainer

The opening trainer draws lines from your repertoire and you repeat them from memory. Open it with **Play > Opening trainer...** (`Ctrl+Shift+F6`).

### The repertoire

In **Repertoire**, choose where it comes from:

- **By database type**: uses the open databases whose type is "Openings for White", "Openings for Black" or "Openings for either color". That type is a property of the database in the Scid format. MyChess does not have a window to change the type of a database yet. If no database has that type, you see "No database of the type 'Openings for ...' is open".
- **Current database**: uses the games of the current database as the repertoire.
- **File...**: a Polyglot book (`.bin`), a tree mask (`.stm`), an SI4 database or a PGN. With a mask, only the moves marked "to train" or green count (the option **From a mask: only the moves marked "to train" or green** controls this).

### The options

- **Side to train**: **White**, **Black** or **Both**.
- **Maximum depth (plies)**.
- **Allow only the best moves**: accepts only the strongest moves of the repertoire.
- **The opponent plays the best moves**: the computer always answers with the main move, without drawing one.
- **Do not repeat a line**: draws a different line each time.
- **Only flagged lines**.
- **Show the candidate moves**: shows the list of repertoire moves (a crutch; turn it on only to study).
- **Reset statistics**: erases the score of the repertoire.

### During the training

The trainer draws a line, more often the ones you know least (a spaced repetition system), and plays the opponent's side. When it is your turn ("Your move"), you play the move of the repertoire.

- A move outside the repertoire is refused: "Move not in the repertoire".
- A repertoire move marked as dubious is refused with "This move is in the repertoire but is marked as dubious".
- **Hint**: shows the piece to move and then the move.
- **Repeat line** starts the same line again; **Next line** (`Enter` at the end of a line) draws another one.
- **Report**: shows how much of the repertoire you know, with positions never played, played, due (they need review) and learned.
- **Close**: ends the training and gives your game back.

The score is kept in your training file. If the repertoire has moves for one side only, MyChess says so and trains that side.

*Status: ready; still without a full manual check with real databases, books and masks.*

## Endgame training

The endgame training plays an endgame position against a **tablebase**, the database that knows the exact result of any position with few pieces. The tablebase always answers with the best move, so the training shows whether you can convert a win or hold a draw. See how to turn tablebases on in [Engines and analysis](06-engines-e-analise.md#tablebases).

1. Open the **Tablebases** panel (**Tools > Tablebases**) and turn a tablebase source on.
2. Go to an endgame position that is not over and click **Train**. The results of the table are hidden during the training.
3. For a random position, type the material in **Material, for example KRvKP** (`K` king, `R` rook, `P` pawn, `v` separates the sides) and click **Go**; **New position** replaces the position with a random one of the same material.
4. Play. At each move the tablebase answers ("The tablebase is answering...") and the panel shows your moves and your "slips" (moves that spoil the theoretical result).
5. At the end the verdict can be "You converted the win.", "You held the draw.", "You let the result slip." or "The position was lost and the tablebase won."

**Stop training** ends it. During an online game the training is blocked.

*Status: ready in the program; a manual test with real tables is missing.*

## See also

- [Searches](04-buscas.md)
- [Openings](05-aberturas.md)
- [Engines and analysis](06-engines-e-analise.md)
- [Playing](07-jogar.md)
- [Glossary](14-glossario.md)
