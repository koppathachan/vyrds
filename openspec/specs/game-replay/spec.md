# game-replay Specification

## Purpose
A game as the fold of its seed and moves, turn order, and the purity of the rules crate.
## Requirements
### Requirement: A game is the fold of its seed and moves
The state of a game SHALL be a pure function of its ruleset, its number of players, its seed, its lexicon and the ordered list of moves it accepted. Replaying that list from a fresh game MUST give a state equal in every part: board, racks, bag order, scores, player to move and result.

#### Scenario: The referee rebuilds a stored game
- **WHEN** the referee stores the seed and the 12 moves a game accepted, and later replays them with the same ruleset and lexicon
- **THEN** the replayed game equals the live game

#### Scenario: Every prefix replays
- **WHEN** any generated game is played move by move
- **THEN** after each move, replaying the moves so far from the seed gives a game equal to the live one

#### Scenario: A stored list with a bad move stops the replay
- **WHEN** the referee replays a list of moves whose fifth move is illegal
- **THEN** the replay fails with the position of that move and the reason, and no game is returned

### Requirement: An illegal move changes nothing
A move that is refused SHALL leave the game exactly as it was: board, racks, bag, scores, player to move and pass count. The refusal MUST carry its reason.

#### Scenario: A word missing from the lexicon
- **WHEN** player 0 places tiles that form QZX, which is not in the lexicon
- **THEN** the move is refused with a reason that names QZX, player 0 still holds those tiles, and player 0 is still to move

#### Scenario: Refused moves leave no trace
- **WHEN** any generated game is played once as it is, and once with refused moves inserted between its moves
- **THEN** the two games are equal

#### Scenario: A move after the end is refused
- **WHEN** a game has ended and player 0 passes
- **THEN** the move is refused because the game is over

### Requirement: Players move in turn
A placement, an exchange or a pass SHALL be accepted only from the player whose turn it is. Turns go in index order and return to player 0 after the last player; a player is an index and nothing more. A resignation is accepted from any player of the game, whoever's turn it is.

#### Scenario: A move out of turn is refused
- **WHEN** player 0 is to move and player 1 passes
- **THEN** the move is refused because it is player 0's turn, and player 0 is still to move

#### Scenario: Turns go round three players
- **WHEN** players 0, 1 and 2 of a three-player game each make one accepted move
- **THEN** player 0 is to move again

#### Scenario: A player index that is not in the game is refused
- **WHEN** a move names player 2 in a two-player game
- **THEN** the move is refused because the game has no player 2

#### Scenario: A resignation out of turn is accepted
- **WHEN** player 0 is to move and player 1 resigns
- **THEN** the game is over and the result names player 1 as resigned

#### Scenario: A resigned game replays
- **WHEN** a game that ended by a resignation out of turn is replayed from its seed and its moves
- **THEN** the replayed game equals the first one

### Requirement: The rules crate takes nothing from outside
The rules crate SHALL have no dependencies, dev-dependencies included, and SHALL do no input or output: no network, no files, no clock, no environment, no threads. Everything it uses MUST reach it as an argument.

#### Scenario: The dependency tree is one line
- **WHEN** CI runs `cargo tree -p vyrds-rules` on a pull request
- **THEN** the output lists `vyrds-rules` alone, and the check fails if anything else is listed

#### Scenario: The sources name no outside module
- **WHEN** the purity test scans the files under `crates/rules/src`
- **THEN** none of them names `std::net`, `std::fs`, `std::time`, `std::env`, `std::thread`, `std::process` or `std::io`

