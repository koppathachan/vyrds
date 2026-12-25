# game-widget Specification

## Purpose
The game screen as a pure Dart package: board, rack and moves, behind an abstract GameBackend.
## Requirements
### Requirement: The widget talks only to a GameBackend
The package `vyrds_ui` SHALL reach a game only through the abstract `GameBackend` interface: a stream of snapshots, a preview, and the four moves. The package MUST depend on the Flutter SDK alone: no bridge, no app, no other package.

#### Scenario: The package depends on Flutter alone
- **WHEN** `pubspec.yaml` and every import under `lib/` are read
- **THEN** the only dependencies are the Flutter SDK, and the only imports are `dart:` libraries, `package:flutter/` and the package's own files

#### Scenario: A fake backend drives the screen
- **WHEN** the game screen is given a backend written in a test
- **THEN** it shows that backend's snapshot

### Requirement: The board and the rack are drawn from a snapshot
The game screen SHALL draw the board with the size and the bonus cells of the snapshot's ruleset, every tile on it with its letter and its points, the seat's rack, each seat's name and score, the number of tiles in the bag and whose turn it is. A blank on the board shows its letter and no points. A seat whose name is unknown is shown by its number.

#### Scenario: A classic board is drawn
- **WHEN** the screen is given a snapshot with the classic ruleset and no tiles
- **THEN** it shows 225 cells, 61 of them marked as bonus cells

#### Scenario: Tiles show their letter and points
- **WHEN** the snapshot has Q on a cell and a blank standing for E on another
- **THEN** the first tile shows Q and 10, and the second shows E and no points

#### Scenario: The table is shown
- **WHEN** the snapshot has two seats named Asha and Ben with 14 and 9 points, 86 tiles in the bag and Ben to move
- **THEN** the screen shows both names with their scores, the bag count 86 and that it is Ben's turn

#### Scenario: An unknown name falls back to a number
- **WHEN** a seat's name is unknown
- **THEN** the screen shows it as Player 2

### Requirement: Tiles are placed by drag and drop
The seat to move SHALL place a tile by dragging it from the rack to an empty cell, where it waits, marked as not yet played. A waiting tile can be dragged to another empty cell or back to the rack. A tile MUST NOT be dropped on a cell that holds a tile. A blank asks for its letter when dropped. No tile can be dragged when it is not the seat's turn or the game is over.

#### Scenario: A tile is dragged to the board
- **WHEN** the seat to move drags the H of its rack to the centre cell
- **THEN** the centre cell shows a waiting H and the rack has one tile fewer

#### Scenario: A waiting tile goes back
- **WHEN** a waiting tile is dragged back to the rack
- **THEN** the cell is empty and the rack holds the tile again

#### Scenario: An occupied cell takes no tile
- **WHEN** a rack tile is dropped on a cell that already holds a tile
- **THEN** the tile is back in the rack

#### Scenario: A blank asks for its letter
- **WHEN** a blank is dropped on an empty cell and the letter E is chosen
- **THEN** the cell shows a waiting E with no points

#### Scenario: Not your turn
- **WHEN** another seat is to move
- **THEN** the rack's tiles cannot be dragged

### Requirement: A waiting move is previewed and played
While tiles wait on the board, the screen SHALL ask the backend for a preview and show the score, or the reason the move would be refused. `Play` sends the waiting tiles through the backend. An accepted move clears the waiting tiles; a refused move MUST leave them in place and show the reason. `Recall` returns every waiting tile to the rack.

#### Scenario: The preview shows the score
- **WHEN** tiles wait on the board and the backend's preview gives 14 points
- **THEN** the screen shows 14 and `Play` can be pressed

#### Scenario: A refused preview shows the reason
- **WHEN** the backend's preview refuses the waiting tiles because a word is not in the list
- **THEN** the screen shows the word and that it is not allowed

#### Scenario: A played move clears the board of waiting tiles
- **WHEN** `Play` is pressed and the backend accepts
- **THEN** no tile waits, and the backend received exactly the waiting placements

#### Scenario: A refused move keeps the tiles
- **WHEN** `Play` is pressed and the backend refuses
- **THEN** the tiles still wait and the reason is shown

#### Scenario: Recall empties the board of waiting tiles
- **WHEN** three tiles wait and `Recall` is pressed
- **THEN** all three are back in the rack

### Requirement: A seat can exchange, pass and resign
The game screen SHALL offer the seat to move an exchange of chosen rack tiles and a pass, and offer any seat of a running game a resignation. A pass and a resignation MUST ask for confirmation before they are sent.

#### Scenario: Tiles are exchanged
- **WHEN** the seat to move opens the exchange, picks two tiles and confirms
- **THEN** the backend receives an exchange of exactly those two tiles

#### Scenario: A pass is confirmed first
- **WHEN** `Pass` is pressed and then cancelled
- **THEN** the backend receives nothing

#### Scenario: A resignation is sent after confirmation
- **WHEN** `Resign` is pressed and confirmed
- **THEN** the backend receives a resignation

### Requirement: The game screen follows the backend
The game screen SHALL redraw from every snapshot the backend sends. Another seat's move appears without any action. When the game has ended the screen shows the final scores and the winner, and takes no more moves. A waiting game shows that it waits for players.

#### Scenario: Another seat's move appears
- **WHEN** the backend sends a snapshot with a new word on the board and this seat to move
- **THEN** the screen shows the word and lets the rack be dragged

#### Scenario: An ended game shows its result
- **WHEN** the backend sends an ended snapshot with final scores 120 and 98 and seat 0 as the winner
- **THEN** the screen shows both final scores, names seat 0 as the winner and shows no move buttons

#### Scenario: A waiting game says so
- **WHEN** the snapshot is of a game still waiting for players
- **THEN** the screen says it is waiting and shows no rack

### Requirement: Vyrds has its own look and wording
The widget SHALL take every colour from one Vyrds theme. No bonus cell colour may be a red, a pink or a blue; the tile face MUST NOT be a cream or wood colour; the centre cell MUST NOT show a star; the points of a tile are not at its lower right. Bonus cells are labelled as letter multipliers and word multipliers (`2×L`, `3×L`, `2×W`, `3×W`). No text of the package may use a phrase the wording rule in `CLAUDE.md` forbids.

#### Scenario: The bonus colours are Vyrds's own
- **WHEN** the hues of the four bonus colours of the theme are read
- **THEN** none lies in the red-to-pink range or in the blue range

#### Scenario: The tile is not cream
- **WHEN** the tile face colour of the theme is read
- **THEN** it is not a light yellow-brown

#### Scenario: The bonus cells have neutral labels
- **WHEN** a classic board is drawn
- **THEN** its bonus cells read `2×L`, `3×L`, `2×W` and `3×W`, and the centre cell holds no star

#### Scenario: The wording rule holds
- **WHEN** every file under `lib/` is searched for the phrases the wording rule forbids
- **THEN** none is found

