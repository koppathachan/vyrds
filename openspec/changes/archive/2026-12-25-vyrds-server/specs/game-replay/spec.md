## MODIFIED Requirements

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
