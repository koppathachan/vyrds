# scoring Specification

## Purpose
How a placement is scored: tile points, letter and word multipliers, the all-tiles bonus and blanks.

## Requirements
### Requirement: Tile points
The score of a word SHALL be the sum of the points of all its tiles, those already on the board included, with points taken from the ruleset; the score of a placement SHALL be the sum of the scores of every word it forms. A tile that belongs to two words formed by the same placement counts in both. Cells are named by column letter and row number, so the centre of the classic board is H8.

#### Scenario: A word through a tile on the board
- **WHEN** HORN lies on F8 to I8 in a classic game and player 1 places F on H6, A on H7 and M on H9
- **THEN** the placement scores 9: F 4, A 1, R 1, M 3

#### Scenario: A tile shared by two words counts in both
- **WHEN** HORN lies on F8 to I8 and FARM on H6 to H9, and player 0 places P, A, S, T, E on F10 to J10
- **THEN** the placement scores 25: PASTE 15 and FARMS 10, with S counted in each

#### Scenario: Points come from the ruleset
- **WHEN** the same FARM placement is made with a ruleset that is the classic one except that F is worth 10
- **THEN** the placement scores 15

### Requirement: Bonus cells count once
A bonus cell SHALL count only in the placement that puts a tile on it. Its letter multiplier multiplies the points of that tile. Its word multiplier multiplies the whole word, after the letter multipliers, in every word of the placement that contains that tile; two word multipliers covered in one word multiply together. A tile placed in an earlier move scores its plain points, whatever cell it lies on.

#### Scenario: The centre doubles the first word
- **WHEN** player 0 opens a classic game by placing H, O, R, N on F8 to I8, with R on the centre
- **THEN** the placement scores 14: 7 points of tiles, doubled

#### Scenario: A bonus cell does not count again
- **WHEN** player 1 then places F, A, M on H6, H7, H9 to form FARM through R on H8
- **THEN** the placement scores 9, and the centre's word multiplier is not applied

#### Scenario: Letter multipliers apply to the tiles on them
- **WHEN** player 0 then places P, A, S, T, E on F10 to J10, where F10 and J10 have a letter multiplier of 3
- **THEN** PASTE scores 15: P 9, A 1, S 1, T 1, E 3

#### Scenario: A letter multiplier counts in both words of its tile
- **WHEN** player 1 then places O on I9 and B on J9, where I9 has a letter multiplier of 2
- **THEN** the placement scores 16: MOB 8, NOT 4 and BE 4, with O worth 2 in MOB and in NOT

#### Scenario: A word multiplier applies only to words through its tile
- **WHEN** player 0 then places B, I, T on E11, F11, G11, where E11 has a word multiplier of 2
- **THEN** the placement scores 16: BIT 10, PI 4 and AT 2, and only BIT is doubled

#### Scenario: Two word multipliers in one word multiply together
- **WHEN** player 0 opens a game on a test ruleset with a board of 5 rows and 5 columns, word multipliers of 2 on B3 and D3 and the classic points, by placing N, O, T on B3, C3, D3
- **THEN** the placement scores 12: 3 points of tiles, multiplied by 4

### Requirement: All-tiles bonus
A placement that places as many tiles as the ruleset's rack size SHALL add the ruleset's all-tiles bonus to its score, after all multipliers and not multiplied by them. A placement of fewer tiles MUST NOT earn it, even when it empties the mover's rack.

#### Scenario: Seven tiles in one move
- **WHEN** player 0 opens a classic game by placing P, A, I, N, T, E, R on E8 to K8
- **THEN** the placement scores 68: 9 points of tiles, doubled by the centre, plus 50

#### Scenario: Six tiles earn no bonus
- **WHEN** player 0 opens a classic game by placing P, A, I, N, T, S on E8 to J8
- **THEN** the placement scores 16

#### Scenario: Emptying a short rack earns no bonus
- **WHEN** the bag is empty, player 1 holds 4 tiles and places all 4 in one move
- **THEN** the placement earns no all-tiles bonus

#### Scenario: The bonus and the rack size come from the ruleset
- **WHEN** a ruleset has a rack size of 5 and an all-tiles bonus of 30, and player 0 places 5 tiles in one move
- **THEN** 30 is added to the placement's score

### Requirement: Blanks score zero
A blank SHALL score zero points whatever letter it stands for and whatever cell it lies on. A word multiplier on the cell under a newly placed blank MUST still multiply the word.

#### Scenario: A blank adds nothing to its word
- **WHEN** player 0 opens a classic game by placing H, a blank named O, R, N on F8 to I8
- **THEN** the placement scores 12: 6 points of tiles, doubled

#### Scenario: A blank on a letter multiplier still scores zero
- **WHEN** HORN lies on F8 to I8 and FARM on H6 to H9, and player 0 places a blank named P, then A, S, T, E on F10 to J10
- **THEN** the placement scores 16: PASTE 6 and FARMS 10

#### Scenario: A blank on a word multiplier still multiplies the word
- **WHEN** player 0 opens a classic game by placing H, O, a blank named R, N on F8 to I8, with the blank on the centre
- **THEN** the placement scores 12: 6 points of tiles, doubled

### Requirement: A placement can be scored without being played
The rules crate SHALL score a proposed placement against a board without changing that board or any game, and without needing a bag or a rack. The answer MUST be the words formed and the score the same placement would get if it were played, or the reason it would be refused.

#### Scenario: A client previews a move from the board alone
- **WHEN** a caller that holds only the board with HORN and FARM on it asks for the score of P, A, S, T, E on F10 to J10
- **THEN** it is told the words PASTE and FARMS and the score 25, and the board is unchanged

#### Scenario: A preview of an illegal placement gives the reason
- **WHEN** the same caller asks for the score of N, O, T on A1, B1, C1
- **THEN** it is told the placement touches no tile on the board

#### Scenario: Preview and play agree
- **WHEN** any legal placement in any generated game is first scored and then played
- **THEN** the score added to the mover's total equals the previewed score

