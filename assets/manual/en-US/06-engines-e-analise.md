# Engines and analysis

**In this chapter:** what engines are, how to register and start them, how to use the analysis panel, the evaluation bar and the arrows, how to see several lines (MultiPV), how to annotate a game automatically, how to generate the game report and how to consult tablebases.

## What an engine is

An **engine** is a program that calculates moves and evaluates positions. MyChess does not calculate moves on its own: it talks to the engine you choose. The best known one is **Stockfish**.

Engines speak two "languages" (protocols). MyChess understands both:

- **UCI**: used by the great majority of modern engines, Stockfish among them.
- **XBoard**: an older protocol, used by some classic engines.

To use an engine, you need the engine's program on your computer (an executable file) and you have to **register** it in MyChess.

## Managing engines

Open **Tools > Engines...** (`Ctrl+Shift+E`). The **Engines** window shows the list with **Name**, **Key**, **Type** (the protocol), **Elo** and **Last used**.

### Adding an engine

There are three ways:

1. **Find installed engines**: MyChess looks for known engines on this computer. Click the one you want under **Engines found (click to add)**. To identify it, MyChess runs the program once.
2. **New**: fill it in by hand. Fields in bold are required.
   - **Name**: how the engine appears in the lists.
   - **Command**: the executable file of the engine. Use **Browse...** to pick it.
   - **Parameters**: command-line arguments, if the engine needs any.
   - **Folder**: the working folder (by default, the program's own).
   - **Web page**: the address of the engine's site (optional).
   - **Elo**: its approximate strength (0 to 4000, optional).
   - **Protocol**: **UCI** or **XBoard**. The **Detect protocol** button runs the engine to find out.
   - **Key**: ties the engine to a function key (see below).
   - **Test engine** runs the program, reads its name and options and shows "OK: Stockfish (UCI, 30 options)".
3. **Import engines.dat from Scid...**: brings in the list of engines you had in Scid vs PC. MyChess tells you what was imported, what was already there and what cannot be used.

The other buttons of the window: **Edit**, **Copy**, **Delete**, **Up** and **Down** (the order of the list).

If the engine's program is not found, the window says "The command was not found on this computer." or "The file cannot be run.". On Linux and macOS, check that the file has permission to run.

### Engine options

With the engine selected, **UCI options...** opens the list of options the engine offers (Hash, Threads, MultiPV and others). Each option shows its default value and checks what you type. **Restore defaults** goes back to the start. The action buttons of the options only work while the engine is running. Changes take effect the next time the engine starts: the remark is "Restart the engine to apply the change.".

### Analysis options

**Analysis options** opens the settings shared by every engine:

- **Log size (lines, 0 = off)**
- **Max ply (0 = unlimited)**
- **Add the engine name to comments**
- **Low CPU priority**
- **Wrap long lines**
- **Show extra information**

## Starting and stopping an engine

- In **Tools**, the items **Start engine 1**, **Start engine 2** and **Start engine 3** start the engines tied to the keys `F2`, `F3` and `F4`. In the **Engines** window, use **Start**, **Stop** and **Restart**.
- Several engines can run at once; each one gets a section in the analysis panel. MyChess warns you when there are many ("4 engines are running; this uses a lot of CPU.").
- `Space` turns the analysis of the first running engine on and off (it does nothing while you type in a text box).

## The analysis panel

Open it with **Tools > Analysis window** (`Ctrl+Shift+Y`) or **View > Panes > Analysis**. Every running engine appears in a section. The engine analyzes the position on the board and refreshes itself when you move to another move.

### Reading the lines

Every line shows the **evaluation**, the **depth** (how many half moves the engine looked at), the **nodes** (positions calculated), the **time** and the **main line** (the sequence of moves the engine thinks is best).

The evaluation is in **pawns**: `+1.50` means White is better by 1.5 pawns; `-0.80` favors Black; `#5` is mate in five moves. The engine is not infallible: the numbers are estimates.

### Buttons of the panel

- **Start engine** and **Stop engine**.
- **+ Move**: adds the engine's best move to the game. The right button adds the score.
- **+ Line**: adds the whole line as a variation of the game.
- **+ All**: adds every line (when you use MultiPV).
- **Lines**: the number of lines (MultiPV) the engine shows, so you can compare alternatives.
- **Lock**: pins the engine to the current position, even as you move through the game. It shows **Locked**, and a second click unlocks it.
- **Exclude**: keeps the engine from considering certain moves (type them in SAN, as `Nf3, d4`), handy for seeing the second best idea.
- **Low CPU**: runs the engine at low priority so it does not bog the computer down (it restarts the engine).
- **Info**: shows extra information (NPS, Hash, load, tablebase).
- **No wrap / Wrap / Hidden**: how the lines are shown.
- **Log**: shows the conversation between MyChess and the engine, with **Find** and **Save as...**.
- **Arrows**: shows the engine's moves on the board (see below).

Not every engine offers everything. The panel says "Not supported by this engine." when that is the case.

### Special modes

- **Threat**: passes the turn to the opponent (a null move) and analyzes. It shows what the opponent threatens to do. The remark "There is no threat in check" appears when your king is in check.
- **Finish game** (a *shoot-out*): the engine plays both sides until the game ends, starting from the current position.
- **Training**: the engine answers each move you play, after the time you chose (0.1 to 300 seconds per move).

Only one of these modes, the automatic annotation or the autoplay runs at a time.

## Evaluation bar and arrows

The **evaluation bar** is a vertical bar next to the board that shows who stands better: whiter when White is better, blacker when Black is. Turn it on in **View > Evaluation bar** (`Ctrl+Shift+S`). In **Evaluation bar options** you set **Scale (pawns)**, **Logarithmic**, **Ticks** and **Numeric label**.

The **engine arrows** draw the suggested moves on the board. The **Arrows** button of each engine turns them on and off. In **Engine arrows** you choose between:

- **Arrows**: one arrow per line;
- **Sequence**: the main line drawn as a series of arrows, for **Sequence: both sides**, **Sequence: White's moves** or **Sequence: Black's moves** (and **Moves in the sequence** sets the length).

**View > Number the engine arrows** (`Ctrl+Shift+M`) puts a number on each arrow. **Click an arrow to play its move** makes a click on an arrow play that move.

## Several lines (MultiPV)

**MultiPV** makes the engine show the *N* best lines instead of just one. Use the **Lines** button of the analysis panel or the **Number of lines (MultiPV)** option in the engine's options. The more lines, the slower each one gets.

## Annotating the game automatically

**Tools > Annotate game...** (or the **Annotate** button of the panel) makes the engine analyze the game and write the results into the comments.

1. Choose the **Engine** (**Automatic** uses the one that is running, or the one on the `F2` key).
2. In **Move control**, choose **Depth** (**Depth per move**) or **Time** (**Seconds per move**). XBoard engines only take time.
3. **Threshold**: the drop in evaluation, in pawns, from which a move counts as a blunder (1.0 by default). **Cut off**: the evaluation, in pawns, from which the position already counts as decided, so further drops stop counting as blunders (5.0 by default).
4. **Add score**: **All moves**, **Blunders/Not best**, **Variations** or **No**.
5. **Add variations**: the engine adds the best alternative **When move is a blunder**, **When move is not the best**, on **All moves** or **No**.
6. **Missed/shorter mates**: tells you when a quicker mate was there.
7. **Which side**: **Both**, **White** or **Black**.
8. **Score format**: `+1.5`, `[% +1.5]` or `[%eval +1.5]`. The last one is the standard other programs use, and the game report reads it.
9. **Use book**: skips the moves that are in the opening book (choose the book in **Tools > Opening books**). **Opening errors only** and **Moves of the opening** keep the analysis to the start of the game.
10. Extra options: **Add annotator tag**, **Process variations** and **Mark tactical exercises** (it flags games with a serious blunder as an exercise for the [tactics training](08-treinar.md)).
11. **Configure informant values...** sets the limits used to hand out the `!?`, `?`, `??`, `?!`, `+=`, `+/-`, `+-` and `++-` symbols.
12. Click **Start**. The panel shows "Annotating... move 12 of 40" and an estimate of the time left.

**Stop** (or `Esc`) interrupts the annotation and **keeps** the edits made so far. While it annotates, the game cannot be edited. Annotating in trial mode is not possible.

### Annotating every game of the filter

Tick **Annotate every game of the filter (saves in the database)**. MyChess annotates each game and writes it into the database. It needs an editable SI4 database in the current slot, and the game that is open must have no pending changes ("Save or discard the current game before annotating a batch.").

## Game report

The **game report** analyzes the whole game and judges the quality of every move, as chess websites do. Open it with **Tools > Game report**.

1. Click **Generate report**. Before that, **Configure...** lets you choose the engine, the depth or the time (the **Fast**, **Standard** and **Deep** presets) and the limits of the classes.
2. Follow the progress ("Analyzing... move 12 of 40, about 3 min left"). The game cannot be edited meanwhile.
3. The result shows the **Accuracy** of each side and the class of every move.

The move classes are:

- **Brilliant**, **Great**, **Best**, **Excellent**, **Good**: moves that run from very good to excellent;
- **Book**: a move known from theory;
- **Inaccuracy**, **Mistake**, **Blunder**: moves that give away win probability, from the lightest to the heaviest;
- **Miss**: the move let a good chance slip.

The classes and the accuracy are **estimates** built from public models and **do not match any website**.

### Reviewing the mistakes

The **Moves to look at again** list shows the critical moments. Choose whose moves to review (**Review the moves of:** with **Both**, **White** or **Black**; **I played:** sets your own side). At each moment:

- The board goes to the position and shows the move that was played.
- MyChess asks you to "Find a better move than ... on the board." Play whatever you think is better.
- If you get it wrong, a hint appears. **Try again** starts over and **See the best move** reveals the answer (with a green arrow, if **Show the arrow of the best move** is on).
- **Previous**, **Next** and the `Left arrow` and `Right arrow` keys move between the moments. **Exit** ends the review.

Other actions:

- **Write to game**: writes the evaluations, the marks and the best line of every fault into the game itself (it can be undone).
- **Use the game's evaluations**: builds the report without an engine, from the `[%eval]` comments the game already has. The best move is not known this way.
- **Continue analysis**: if you interrupted it, analyzes only what was left.
- **Analyze again** and **Clear**.

## Tablebases

A **tablebase** is a database with the exact result of every endgame position with few pieces. MyChess uses the **Syzygy** tablebases.

Open it with **Tools > Tablebases** (`Ctrl+Shift+F8`). For every move of the current position, the panel shows the **Result** (**Win**, **Draw**, **Loss**, and also **Cursed win** and **Blessed loss**, which the 50-move rule turns into a draw) and the **DTZ**, the distance to the next zeroing (a capture or a pawn move). The DTZ is not the number of moves to mate. The best move comes marked.

There are two sources, which you turn on in **Settings**:

- **Local tablebases (Syzygy files)**: `.rtbw` and `.rtbz` files on your computer. The files **are not included** with MyChess. Download them from `tablebase.lichess.ovh/tables` (3, 4 and 5 pieces take about 1 GB; 6 pieces, about 150 GB). Add the folder under **Folders with .rtbw and .rtbz files**. The extension has to be in lower case.
- **Online tablebase (Lichess)**: a lookup over the internet. When you turn it on, MyChess sends the position (FEN) to tablebase.lichess.ovh. Nothing is sent while the option is off.

The panel says so when it cannot look a position up: "N pieces: the tablebase covers up to M", "A castling right is left: tablebases do not cover it", "The table KRvKP is not available".

**Train** plays the current position against the tablebase, with the results hidden. See [Training](08-treinar.md#endgame-training).

Tablebases are not available during an online game, so that they give no advantage.

## Limits

- MyChess **has no** score (evaluation) graph and no MultiPV traffic lights. The game report and the evaluation bar serve the same purpose.
- The Syzygy tablebase does not give the distance to mate (DTM). Only the online source gives that value, and only for some positions.
- During an online game (Lichess or FICS), engines and assistance tools are blocked.

## See also

- [Openings](05-aberturas.md)
- [Playing](07-jogar.md)
- [Training](08-treinar.md)
- [Keyboard shortcuts](12-atalhos-de-teclado.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
