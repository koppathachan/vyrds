# board-and-placement Specification

## Purpose
The board and tile set as data, where tiles may be placed, and which words a placement forms.

## Requirements
### Requirement: The board and tile set are given as data
The rules crate SHALL take its ruleset from the caller as plain values: the board as a grid of cells, each with a letter multiplier and a word multiplier; each letter with its tile count and points; the number of blanks; the rack size; and the all-tiles bonus. It SHALL hold no layout, tile count or tile points of its own. It MUST refuse a ruleset that cannot be played: rows of unequal length, an even number of rows or of columns, a multiplier below one, a letter listed twice, a letter with a count of zero, or a rack size of zero. Cells are named by column letter and row number, so the centre of the classic board is H8.

#### Scenario: The classic values are accepted
- **WHEN** the caller builds a ruleset from the values in `data/classic.json`
- **THEN** the ruleset has a board of 15 rows and 15 columns, 100 tiles worth 187 points in all, two of them blanks, a rack size of 7 and an all-tiles bonus of 50
- **AND** its centre cell H8 has a word multiplier of 2

#### Scenario: A different ruleset plays with no code change
- **WHEN** the caller builds a ruleset with a board of 5 rows and 5 columns, three letters and a rack size of 4, and starts a game for two players with it
- **THEN** the game starts, each player holds 4 tiles, and the first placement must cover cell C3

#### Scenario: A board with rows of unequal length is refused
- **WHEN** the caller builds a ruleset whose first row has 15 cells and whose second row has 14
- **THEN** the ruleset is refused with a reason that names the second row

#### Scenario: A board with no centre is refused
- **WHEN** the caller builds a ruleset whose board has 14 rows and 14 columns
- **THEN** the ruleset is refused because the board has no centre cell

#### Scenario: A letter listed twice is refused
- **WHEN** the caller builds a ruleset whose letters list E twice
- **THEN** the ruleset is refused with a reason that names E

### Requirement: The first move covers the centre
The first placement of a game, which is any placement made while the board is empty, SHALL cover the centre cell and SHALL place at least two tiles.

#### Scenario: A first word across the centre is accepted
- **WHEN** player 0 opens a classic game by placing H, O, R, N on F8, G8, H8, I8, and HORN is in the lexicon
- **THEN** the placement is accepted and the board holds HORN on row 8

#### Scenario: A first word away from the centre is refused
- **WHEN** player 0 opens a classic game by placing H, O, R, N on A1, B1, C1, D1
- **THEN** the placement is refused because it does not cover H8, and the board stays empty

#### Scenario: A single tile on the centre is refused
- **WHEN** player 0 opens a classic game by placing one tile, A, on H8
- **THEN** the placement is refused because a first placement needs at least two tiles

#### Scenario: The rule still holds after a pass
- **WHEN** player 0 passes on the first turn and player 1 then places N, O, T on A1, B1, C1
- **THEN** player 1's placement is refused because the board is still empty and H8 is not covered

### Requirement: A move is one line and connects to existing tiles
A placement SHALL put all its tiles in one row or in one column, each on an empty cell inside the board, with no empty cell between the first and the last cell of the line it forms together with tiles already on the board. When the board is not empty, the placement MUST have at least one tile side by side with a tile already on the board; touching at a corner does not count.

#### Scenario: A word built through a tile on the board is accepted
- **WHEN** HORN lies on F8 to I8 and player 1 places F on H6, A on H7 and M on H9, and FARM is in the lexicon
- **THEN** the placement is accepted, because R on H8 fills the line from H6 to H9

#### Scenario: A line with a gap is refused
- **WHEN** HORN lies on F8 to I8 and player 1 places F on H6 and M on H9, leaving H7 empty
- **THEN** the placement is refused because H7 is empty

#### Scenario: Tiles in two lines are refused
- **WHEN** HORN lies on F8 to I8 and player 1 places A on H7 and T on I9
- **THEN** the placement is refused because the tiles share neither a row nor a column

#### Scenario: A word that touches nothing is refused
- **WHEN** HORN lies on F8 to I8 and player 1 places N, O, T on A1, B1, C1
- **THEN** the placement is refused because no tile is next to a tile on the board

#### Scenario: Touching only at a corner is refused
- **WHEN** HORN lies on F8 to I8 and player 1 places A on E6 and T on E7
- **THEN** the placement is refused, because E7 meets F8 only at a corner

#### Scenario: An occupied cell is refused
- **WHEN** HORN lies on F8 to I8 and player 1 places A on G8
- **THEN** the placement is refused because G8 already holds a tile

#### Scenario: A cell outside the board is refused
- **WHEN** player 1 names a cell in column P or in row 16 of the classic board
- **THEN** the placement is refused because the cell is not on the board

### Requirement: Every word formed is checked
Every word a placement forms SHALL be looked up in the lexicon the caller supplies, and the placement MUST be refused if any one of them is missing. The words formed are the run of two or more tiles along the placement's line and, for each newly placed tile, the run of two or more tiles that crosses the line at that tile. A placement of one tile forms the runs through it in both directions. The rules crate ships no word list of its own.

#### Scenario: The main word and a cross word are both checked
- **WHEN** HORN lies on F8 to I8 and FARM on H6 to H9, and player 0 places P, A, S, T, E on F10, G10, H10, I10, J10
- **THEN** the lexicon is asked for PASTE and for FARMS, and the placement is accepted when both are in it

#### Scenario: One missing cross word refuses the whole move
- **WHEN** the board holds HORN, FARM, PASTE and MOB as in the publisher's example game, player 0 places B, I, T on E11, F11, G11, and the lexicon holds BIT and AT but not PI
- **THEN** the placement is refused with a reason that names PI, and no tile is placed

#### Scenario: One tile forms words in both directions
- **WHEN** HORN lies on F8 to I8, FARM on H6 to H9 and PASTE on F10 to J10, and player 1 places one tile, E, on I9
- **THEN** the lexicon is asked for ME and for NET

#### Scenario: The lexicon is the caller's
- **WHEN** the caller supplies a lexicon of three words, AT, BE and NOT
- **THEN** a placement forming NOT is accepted and a placement forming HORN is refused

### Requirement: A blank stands for one letter
A blank SHALL be played as one letter of the ruleset, named by the mover, and SHALL stand for that letter for the rest of the game. A blank that names a letter outside the ruleset MUST be refused.

#### Scenario: A blank is checked as the letter it stands for
- **WHEN** player 0 opens a classic game by placing H, a blank named O, R, N on F8 to I8
- **THEN** the lexicon is asked for HORN

#### Scenario: A blank keeps its letter in later words
- **WHEN** a blank named O lies on G8 and player 1 later forms a word down column G through G8
- **THEN** that word reads O at G8

#### Scenario: A blank cannot name a letter the ruleset lacks
- **WHEN** player 0 plays a blank named É with the classic ruleset
- **THEN** the placement is refused because É is not a letter of the ruleset

