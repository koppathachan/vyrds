## ADDED Requirements

### Requirement: The table has no transport in its tree
The snapshot and the preview SHALL be the crate `vyrds-table`. Its dependency tree MUST NOT contain `tonic`, a TLS library, `rcgen`, `rusqlite` or `tokio`.

#### Scenario: The tree is clean
- **WHEN** the dependency tree of `vyrds-table` is listed with every kind of edge
- **THEN** it names no `tonic`, no TLS library, no `rcgen`, no `rusqlite` and no `tokio`

### Requirement: The table does no I/O
The table crate MUST do no I/O: no network, no file, no clock, and no random bytes.

#### Scenario: The sources are clean
- **WHEN** the sources of `vyrds-table` are scanned
- **THEN** none names the network, the file system, the clock, the environment, a random source, `tokio` or `tonic`

### Requirement: A view is read into a snapshot
The table SHALL turn a view, given as a message or as its bytes, with the game's id and ruleset, into a snapshot of plain values: the phase, the seats, the board, the rack, the bag count, the seat to move, the move number, the last move and the result. A view is untrusted input: one that cannot be that game MUST be refused with a reason, and none may cause a panic. A seat's name is read by a function the caller gives; a name the function does not know is unknown, never a refusal.

#### Scenario: A view is kept as plain values
- **WHEN** a view of a running game with three tiles on the board and a rack of seven is read
- **THEN** the snapshot holds those tiles, that rack, the scores, the bag count and the seat to move

#### Scenario: View bytes are read
- **WHEN** the encoded bytes of a view and of its ruleset are read
- **THEN** the snapshot equals the one read from the messages

#### Scenario: Bytes that are no view are refused
- **WHEN** bytes that do not decode as a view are read
- **THEN** the result is a refusal that says the view cannot be read

#### Scenario: A view of another game is refused
- **WHEN** a view whose game id differs from the one asked for is read
- **THEN** the result is a refusal

#### Scenario: The caller's function names the seats
- **WHEN** a view is read with a function that knows the name of seat 0 and not of seat 1
- **THEN** seat 0 has its name and seat 1 is unknown

#### Scenario: A view without a rack is read
- **WHEN** a view of a running game with an empty rack is read
- **THEN** the snapshot holds the whole table and an empty rack

### Requirement: A placement is previewed from the table
The table SHALL preview a placement with the rules crate on the board, the ruleset and the rack of the view: it gives the words and the score, or the refusal the referee would give, with the same reason, word, cell and sentence. With the game's pinned word list the words are checked; with another list or none, every word is taken as allowed and the preview MUST say that the words were not checked.

#### Scenario: A preview gives the words and the score
- **WHEN** a placement of a listed word is previewed with the pinned word list
- **THEN** the preview gives the word, its score, and says the words were checked

#### Scenario: Without the list the words are not checked
- **WHEN** a placement that forms no listed word is previewed with no word list
- **THEN** the preview gives a score and says the words were not checked

#### Scenario: Every refusal is the referee's
- **WHEN** a placement that breaks each rule of the board in turn is previewed
- **THEN** each refusal equals the wire contract's refusal for that rule

#### Scenario: A tile the rack lacks is refused
- **WHEN** a placement uses a letter that is not in the rack
- **THEN** the preview is a refusal for a tile not in the rack

### Requirement: A preview is given as bytes
The table SHALL preview a move given as the bytes of a `Move` message and return the bytes of a `MovePreview` message, so a host's bridge carries both without reading them. Move bytes that are no placement MUST give a `MovePreview` whose refusal has the reason `MALFORMED`.

#### Scenario: Move bytes in, preview bytes out
- **WHEN** the bytes of a placement of a listed word are previewed
- **THEN** the bytes decode to a `MovePreview` with the word, its score, no refusal, and the words checked

#### Scenario: A refusal travels in the preview
- **WHEN** the bytes of a placement that leaves a gap are previewed
- **THEN** the `MovePreview` holds the refusal with the reason `GAP` and no words

#### Scenario: Bytes that are no placement are malformed
- **WHEN** the bytes of a pass, or bytes that are no move at all, are previewed
- **THEN** the `MovePreview` holds a refusal with the reason `MALFORMED`

### Requirement: The wire fixtures are what the Rust code encodes
The files under `flutter/vyrds_ui/test/fixtures/wire` SHALL be the bytes the Rust code encodes for a fixed set of messages: a ruleset, views of a waiting, a running and an ended game, a view without a rack, refusals, previews and one move of each kind. A test MUST fail when a committed file differs from what the Rust code encodes.

#### Scenario: The committed fixtures are current
- **WHEN** each fixture message is encoded again by the Rust code
- **THEN** it equals its committed file byte for byte
