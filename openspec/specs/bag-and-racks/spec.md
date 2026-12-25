# bag-and-racks Specification

## Purpose
How the shared bag is ordered from a seed, how racks are filled, and how exchange and pass work.

## Requirements
### Requirement: The bag comes from a seed
At the start of a game the bag SHALL hold every tile of the ruleset, in an order that is a pure function of the seed and the ruleset. The rules crate MUST use no other source of randomness. The function is frozen: the same seed and ruleset give the same order in every version of the crate.

#### Scenario: The same seed gives the same bag
- **WHEN** the referee starts two classic games for two players with the same 32-byte seed
- **THEN** both games have the same bag order and the same opening racks

#### Scenario: Different seeds give different bags
- **WHEN** the referee starts two classic games with the all-zero seed and with the seed whose last byte is 1
- **THEN** the two bag orders differ

#### Scenario: The order for a known seed never changes
- **WHEN** a classic game is started with the all-zero seed
- **THEN** the bag order equals the order recorded in the rules crate's tests

#### Scenario: Every tile is in the bag once
- **WHEN** a classic game is started with any seed
- **THEN** the opening racks and the bag together hold exactly the 100 tiles of the classic ruleset

### Requirement: A game starts with full racks
A game SHALL start with two, three or four players, each drawing a full rack from the front of the bag in player order, and with player 0 to move. A start with fewer than two or more than four players, or with a ruleset that has too few tiles to fill every rack, MUST be refused.

#### Scenario: Two players draw in order
- **WHEN** the referee starts a classic game for two players
- **THEN** player 0 holds the first 7 tiles of the bag order, player 1 holds the next 7, the bag holds 86 tiles and player 0 is to move

#### Scenario: One player is refused
- **WHEN** the referee starts a game for one player
- **THEN** the start is refused because a game needs two to four players

#### Scenario: Five players are refused
- **WHEN** the referee starts a game for five players
- **THEN** the start is refused because a game needs two to four players

### Requirement: Draws are deterministic
After a placement the mover SHALL draw tiles from the front of the bag until their rack is full or the bag is empty. Which tiles are drawn MUST depend only on the bag order.

#### Scenario: The mover draws back to a full rack
- **WHEN** player 0 opens a classic game for two players by placing 4 tiles
- **THEN** player 0 draws the 4 tiles at the front of the bag, holds 7 tiles again, and the bag holds 82

#### Scenario: A short bag gives a short rack
- **WHEN** the bag holds 2 tiles and player 1 places 5 tiles from a rack of 7
- **THEN** player 1 draws those 2 tiles, holds 4 tiles, and the bag is empty

#### Scenario: An empty bag gives no draw
- **WHEN** the bag is empty and player 0 places 3 tiles from a rack of 7
- **THEN** player 0 holds 4 tiles and draws nothing

#### Scenario: No tile is lost or made
- **WHEN** any sequence of moves is applied to any generated game
- **THEN** after every move the tiles on the board, in the racks and in the bag together are exactly the tiles of the ruleset

### Requirement: Tiles played come from the mover's rack
A placement or an exchange SHALL use only tiles that are in the mover's rack, each rack tile at most once. A blank MUST be played as a blank, and a letter tile MUST be played as its own letter.

#### Scenario: A tile the mover does not hold is refused
- **WHEN** player 0 holds one E and places a word that needs two E tiles
- **THEN** the placement is refused because the rack lacks a second E

#### Scenario: A blank the mover does not hold is refused
- **WHEN** player 1 holds no blank and plays a blank named S
- **THEN** the placement is refused because the rack holds no blank

#### Scenario: Played tiles leave the rack
- **WHEN** player 0 holds H, O, R, N, A, E, T and places H, O, R, N
- **THEN** before drawing, player 0's rack holds A, E, T

### Requirement: Exchange and pass
A player SHALL be able to use a turn to exchange one or more tiles of their rack, when the bag holds at least a full rack's worth of tiles, or to pass. Both score zero and give the turn to the next player. In an exchange the mover draws the same number of tiles from the front of the bag first; the returned tiles then go into the bag, and the bag is put in a new order by the game's seeded generator. A pass changes no rack and no bag.

#### Scenario: Three tiles are exchanged
- **WHEN** the bag holds 86 tiles and player 0 exchanges 3 tiles
- **THEN** player 0 holds the 4 tiles they kept and the 3 tiles that were at the front of the bag, the bag holds 86 tiles with the 3 returned tiles among them, player 0's score is unchanged and player 1 is to move

#### Scenario: A low bag refuses an exchange
- **WHEN** the bag holds 6 tiles in a classic game and player 1 exchanges 1 tile
- **THEN** the exchange is refused because the bag holds fewer than 7 tiles

#### Scenario: An exchange of no tiles is refused
- **WHEN** player 0 exchanges an empty list of tiles
- **THEN** the exchange is refused, and player 0 can pass instead

#### Scenario: An exchange is deterministic
- **WHEN** two games with the same seed receive the same moves, an exchange among them
- **THEN** both games have the same bag order after the exchange

#### Scenario: A pass moves only the turn
- **WHEN** player 0 passes
- **THEN** the board, every rack, the bag and every score are unchanged, and player 1 is to move

