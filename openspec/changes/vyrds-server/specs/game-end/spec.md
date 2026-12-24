## ADDED Requirements

### Requirement: A player may resign
A resignation SHALL end the game at once for every player. The final scores are counted as for an ending by passes: each player loses the points of the tiles left in their rack, and no player gains another's. The player who resigned MUST NOT be among the winners: the winner is the best of the other players, by the same rule for equal scores. The result names the player who resigned.

#### Scenario: A resignation in a two-player game
- **WHEN** player 0 has 40 points and tiles worth 6, player 1 has 12 points and tiles worth 9, and player 0 resigns
- **THEN** the game is over, the final scores are 34 and 3, the result names player 0 as resigned and player 1 as the only winner

#### Scenario: The others are ranked among themselves
- **WHEN** player 2 of a three-player game resigns while players 0 and 1 have final scores of 50 and 61
- **THEN** the result names player 1 as the only winner

#### Scenario: No move follows a resignation
- **WHEN** a player has resigned and any player then passes
- **THEN** the move is refused because the game is over
