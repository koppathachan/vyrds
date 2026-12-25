# game-end Specification

## Purpose
When a game ends, how final scores are settled and who wins.
## Requirements
### Requirement: Empty bag and an empty rack
The game SHALL end when a placement leaves the mover's rack empty while the bag is empty. The mover is then said to have gone out.

#### Scenario: A player goes out
- **WHEN** the bag is empty and player 1 places their last 3 tiles
- **THEN** the game has ended and player 1 has gone out

#### Scenario: Tiles left in the rack keep the game going
- **WHEN** the bag is empty and player 0 places 2 of their 5 tiles
- **THEN** the game has not ended and player 1 is to move

### Requirement: All players pass
The game SHALL end when every player has passed on two turns in a row, which is when the last accepted moves, twice as many as there are players, were all passes. A placement or an exchange MUST reset the count.

#### Scenario: Two players pass twice each
- **WHEN** player 0, player 1, player 0 and player 1 pass in turn
- **THEN** the game has ended and nobody has gone out

#### Scenario: A placement resets the count
- **WHEN** player 0, player 1 and player 0 pass in turn, and player 1 then makes a placement
- **THEN** the game has not ended, and four more passes in a row are needed to end it

#### Scenario: An exchange resets the count
- **WHEN** player 0, player 1 and player 0 pass in turn, and player 1 then exchanges 2 tiles
- **THEN** the game has not ended

#### Scenario: Three players need six passes
- **WHEN** players 0, 1 and 2 of a three-player game pass in turn five times in all
- **THEN** the game has not ended, and it ends with the sixth pass

### Requirement: Unplayed tiles are subtracted
When the game ends, each player's score SHALL be reduced by the points of the tiles left in their rack. If a player went out, that player's score MUST also be raised by the points of all tiles left in the other players' racks. A score can fall below zero.

#### Scenario: Going out takes the other player's tiles
- **WHEN** player 1 goes out with 210 points while player 0 has 200 points and holds Q and E
- **THEN** the final scores are 189 for player 0 and 221 for player 1

#### Scenario: Going out against two players
- **WHEN** player 2 goes out with 150 points in a three-player game, player 0 holds K and player 1 holds A and a blank
- **THEN** player 0 loses 5, player 1 loses 1 and player 2 gains 6

#### Scenario: Nobody gains when all pass
- **WHEN** a two-player game ends by passes, player 0 has 120 points and holds Z and A, and player 1 has 100 points and holds a blank and T
- **THEN** the final scores are 109 for player 0 and 99 for player 1

#### Scenario: A score falls below zero
- **WHEN** a game ends by passes and player 0 has 5 points and holds Q
- **THEN** player 0's final score is -5

### Requirement: The result names the winner
An ended game SHALL report every player's final score and the winner: the player with the highest final score. When final scores are equal, the player among them with the higher score before the unplayed tiles were counted MUST win; players still equal share the win.

#### Scenario: The highest final score wins
- **WHEN** a game ends with final scores of 189 for player 0 and 221 for player 1
- **THEN** the result names player 1 as the only winner

#### Scenario: A tie is broken by the score before the tiles were counted
- **WHEN** a game ends by passes with 305 points for player 0, who holds tiles worth 5, and 312 points for player 1, who holds tiles worth 12
- **THEN** both final scores are 300 and the result names player 1 as the only winner

#### Scenario: A full tie is shared
- **WHEN** a game ends by passes with 300 points for each of two players, each holding tiles worth 4
- **THEN** both final scores are 296 and the result names both players as winners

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

