## ADDED Requirements

### Requirement: A byte channel drives the widget
The package SHALL give `ByteGameBackend`, a `GameBackend` built on a `GameChannel` the host implements: the bytes of the game's `Ruleset`, a stream of `GameView` bytes, a call that sends `Move` bytes with the move number they follow and answers with `MoveRefusal` bytes or nothing, and a call that previews `Move` bytes and answers with `MovePreview` bytes or nothing. The package reads and writes these bytes itself, in Dart, and MUST gain no dependency for it. A view that cannot be read, or that shows fewer moves than the one on screen, MUST be dropped, and the screen keeps what it shows.

#### Scenario: View bytes become the snapshot
- **WHEN** the channel gives the bytes of the classic ruleset and of a view of a running game
- **THEN** the backend gives a snapshot with that board, rack, scores, bag count, seat to move and last move

#### Scenario: A placement goes out as bytes
- **WHEN** the backend is asked to place two tiles on a snapshot with two moves
- **THEN** the channel is sent the bytes of that `Move` and the move number 2

#### Scenario: Every kind of move goes out
- **WHEN** the backend is asked to exchange two tiles, to pass and to resign
- **THEN** the channel is sent the bytes of an exchange of those tiles, of a pass and of a resignation

#### Scenario: A refusal comes back as bytes
- **WHEN** the channel answers a move with the bytes of a refusal for a word that is not in the list
- **THEN** the result is a refusal with that reason and that word

#### Scenario: Nothing back means accepted
- **WHEN** the channel answers a move with no bytes
- **THEN** the result is accepted

#### Scenario: The host previews
- **WHEN** the channel answers a preview with the bytes of a `MovePreview` of one word and 14 points
- **THEN** the preview has that word, the score 14 and no refusal

#### Scenario: A host that cannot preview
- **WHEN** the channel answers a preview with nothing
- **THEN** the preview has no score, no refusal, and says the words were not checked

#### Scenario: A view that cannot be read is dropped
- **WHEN** the channel gives a good view, then bytes that are no view
- **THEN** the backend gives one snapshot, and tells the host's callback about the second

#### Scenario: A late view is dropped
- **WHEN** the channel gives a view with three moves, then one with two
- **THEN** the backend gives one snapshot, with three moves

#### Scenario: The host names the seats
- **WHEN** the backend is made with a function that names seat 0 and not seat 1
- **THEN** the snapshot has that name for seat 0 and an unknown name for seat 1

#### Scenario: A channel that fails is a refusal
- **WHEN** the channel's send throws
- **THEN** the result is a refusal with the reason that the link failed

### Requirement: The widget reads the bytes the Rust code writes
The Dart reader and writer SHALL agree with the Rust code byte for byte on the fixture files under `test/fixtures/wire`, which a Rust test keeps current: each fixture message decodes to the expected value, and each move the widget can make encodes to the bytes of its fixture.

#### Scenario: Every fixture decodes
- **WHEN** the fixture files of the ruleset, the views, the refusals and the previews are read by the Dart reader
- **THEN** each gives the value the fixture was made from

#### Scenario: Every move encodes to its fixture
- **WHEN** the Dart writer encodes a placement, an exchange, a pass and a resignation
- **THEN** the bytes equal the fixture file of each

### Requirement: A watcher sees the table and cannot move
A snapshot SHALL be able to say that it is watched by someone who holds no seat. The screen then marks no seat as the viewer's, shows the board, the seats, the scores, the bag count and whose turn it is, shows no rack and no move buttons, and MUST send no move and ask for no preview. A byte backend made for a watcher marks every snapshot so.

#### Scenario: A watcher sees a running game
- **WHEN** the screen is given a watched snapshot of a running game with seat 0 to move
- **THEN** it shows the board, both seats, that it is seat 0's turn and a line that says the game is being watched, and no rack and no buttons

#### Scenario: A watcher is nobody's seat
- **WHEN** the screen is given a watched snapshot
- **THEN** no seat is marked as "You"

#### Scenario: A watcher cannot move
- **WHEN** the controller of a watched snapshot is asked to pass, to resign or to place a tile
- **THEN** the backend is sent nothing

#### Scenario: A watcher sees the result
- **WHEN** the screen is given a watched snapshot of an ended game
- **THEN** it shows the result
