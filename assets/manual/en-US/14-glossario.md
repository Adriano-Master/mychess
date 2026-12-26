# Glossary

**In this chapter:** the meaning of the chess and computing terms that appear in this manual and in the program, in alphabetical order.

## A

- **Arena**: a kind of Lichess tournament in which the players play several games in a row within a set time. Not supported yet.

## B

- **Base**: another word for **database**.
- **Book**: see **opening book**.
- **Bookmark**: a saved shortcut to a game of a database. See [Databases](03-bancos-de-dados.md).

## C

- **Centipawn**: one hundredth of a pawn. It is the unit many engines use to measure the evaluation (100 centipawns = 1 pawn).
- **Chess960**: a chess variant in which the pieces of the first rank start in a drawn order (also called Fischer Random). See [The board and the game](02-tabuleiro-e-partida.md).
- **Clipbase**: a temporary database, held in memory only, used to gather games. See [Databases](03-bancos-de-dados.md).
- **Coach**: a second engine that comments on your moves during a game against the computer.

## D

- **Database**: a set of games stored in files and arranged for fast searching. MyChess uses the [SI4](#s) format.
- **Depth**: how many half moves the engine looked ahead.
- **DTZ**: "distance to zeroing". In the Syzygy tablebases, the number of half moves until the next capture or pawn move with the result kept. It is not the number of moves to mate.
- **Duplicate**: a game repeated in a database.

## E

- **ECO**: short for *Encyclopaedia of Chess Openings*. The system of codes, from `A00` to `E99`, that classifies the openings. Extended codes add a letter (`B12j`).
- **Elo**: the system that scores the strength of players. An Elo of 1500 is a beginning club player, 2000 a good club player, and 2500 or more a grandmaster. Many sites call the Elo a **rating**.
- **Endgame**: the phase of the game with few pieces. Also the set of positions of that phase, such as "rook and pawn endgame".
- **Engine**: a program that calculates moves and evaluates positions, such as Stockfish.
- **EPD**: *Extended Position Description*. A text format that lists positions (one per line) with marks called **opcodes**, such as `bm` (best move) and `ce` (evaluation).

## F

- **FEN**: *Forsyth-Edwards Notation*. A single line of text that describes a whole position: the pieces, whose turn it is, the castling rights, the en passant square and the move counters.
- **FICS**: *Free Internet Chess Server*, a free and long-standing chess server. See [Playing](07-jogar.md).
- **Figurines**: small piece drawings used instead of the letters in the move list (♘ for N).
- **Filter**: the set of games of a database that the game list shows at the moment. Searches narrow the filter.
- **Flag**: a mark put on a game of a database, such as "deleted" (D) or "tactics" (T).
- **Fork**: a tactic in which one piece attacks two or more pieces at the same time.

## G

- **Gambit**: an opening in which one side offers material (usually a pawn) in exchange for development or initiative.

## H

- **Hash**: the engine option that sets how much memory the engine uses to remember positions it has already calculated. More memory usually gives a better analysis.

## I

- **Increment**: the time added to a player's clock after each move made.
- **Informant (informant values)**: the symbols the *Chess Informant* uses to evaluate moves and positions (`!?`, `?`, `+=`, `+-`...). The automatic annotation picks them with thresholds you can adjust.

## L

- **Lichess**: a free online chess site. See [Playing](07-jogar.md).
- **LOS**: *likelihood of superiority*, the probability that one engine is stronger than another, worked out from the results of a tournament.

## M

- **Mask (of the tree)**: an `.stm` file with the colors, symbols, markers and comments of the moves of an opening tree.
- **Material**: the set of pieces of each side.
- **MultiPV**: the mode in which the engine shows the *N* best lines, not only the best one.

## N

- **NAG**: *Numeric Annotation Glyph*. The numeric code of an annotation symbol (`$1` is `!`, `$2` is `?`). See [The board and the game](02-tabuleiro-e-partida.md).
- **Nodes**: the number of positions the engine has calculated.
- **Novelty**: the first move of a game that no other game of the database has played.
- **Null move**: passing the turn, without moving a piece. It does not exist in real chess, but it is used in analysis (to see the opponent's threat, for instance).

## O

- **Opcode**: a mark of an EPD record, such as `bm` or `id`.
- **Opening**: the first moves of a game. Every known opening has a name and an [ECO](#e) code.
- **Opening book**: a file with the recommended moves for each position, used to play or to analyze openings. The most common format is [Polyglot](#p).
- **Opening tree**: the table that shows, for a position, every move played in it across a database and the results of each one. See [Openings](05-aberturas.md).

## P

- **Performance (Perf)**: the rating a player would have shown over a set of games, estimated from the results and from the rating of the opponents.
- **PGN**: *Portable Game Notation*. The standard text format for chess games, with a header (players, event, date...) and the moves. Almost every program reads and writes PGN. `.pgn.gz` files are compressed PGN.
- **Polyglot**: an opening book format in a `.bin` file, used by many engines and programs.
- **Ponder**: thinking on the opponent's time. The engine calculates while you think.
- **Premove**: setting your next move before your turn comes, in online games.
- **PV**: *principal variation*, the sequence of moves the engine holds to be best.

## R

- **Rating**: another word for Elo.
- **Repertoire**: the set of openings a player chooses to play.

## S

- **SAN**: *Standard Algebraic Notation*. The usual way of writing moves (`Nf3`, `exd5`, `O-O`, `e8=Q+`). The piece letters are the English ones: `K` king, `Q` queen, `R` rook, `B` bishop, `N` knight.
- **Score**: the score, as a percentage, of one side (a win counts 1, a draw 0.5).
- **SI4**: the database format of Scid vs PC (version 4). One database is made of three files: `.si4` (the index), `.sn4` (the names) and `.sg4` (the games).
- **Skewer**: a tactic in which a valuable piece is attacked and, when it moves away, leaves another piece behind it exposed.
- **Slot**: one of the eight numbered places in which MyChess keeps open databases.
- **Spelling**: the `.ssp` file with the correct names of players, used to fix the spelling of the names of a database.
- **Stockfish**: one of the strongest chess engines, free and open source.
- **Syzygy**: the format of the endgame tablebases with up to 7 pieces.

## T

- **Tablebase**: a database with the exact result of every endgame position with few pieces. See [Engines and analysis](06-engines-e-analise.md).
- **Tag**: a name-and-value pair from the header of a game (for example, `Event "Summer Tournament"`).
- **Token**: a "password" that Lichess creates for a program to use your account.
- **Transposition**: reaching the same position through a different move order.
- **Tree cache**: an `.stc` file that keeps opening trees already calculated, so that the database answers faster.

## U

- **UCI**: *Universal Chess Interface*. The protocol that a chess program and an engine talk in, used by most modern engines. See also **XBoard**.

## V

- **Variation**: an alternative line inside a game. A kind of chess that changes the rules (such as Chess960) is called a *variant* instead.

## W

- **WDL**: *win, draw, loss*. In the Syzygy tablebases, the `.rtbw` files hold the WDL and the `.rtbz` files hold the DTZ.

## X

- **XBoard**: the older protocol between a program and an engine, also called CECP.

## See also

- [Manual index](00-indice.md)
- [First steps](01-primeiros-passos.md)
- [Frequently asked questions and troubleshooting](13-perguntas-frequentes.md)
