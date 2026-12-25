## ADDED Requirements

### Requirement: The referee is a library with no transport, no store and no runtime
The referee SHALL be the crate `vyrds-referee`, usable by any program that judges a game. Its dependency tree MUST NOT contain `tonic`, a TLS library, `rcgen`, `rusqlite` or `tokio`. Its own dependencies are `prost`, `sha2`, `ed25519-dalek`, `thiserror`, `vyrds-lexicon`, `vyrds-proto` and `vyrds-rules`.

#### Scenario: The tree is clean
- **WHEN** the dependency tree of `vyrds-referee` is listed with every kind of edge
- **THEN** it names no `tonic`, no TLS library, no `rcgen`, no `rusqlite` and no `tokio`

#### Scenario: The manifest lists the allowed crates only
- **WHEN** the dependencies in the manifest of `vyrds-referee` are read
- **THEN** each is one of `prost`, `sha2`, `ed25519-dalek`, `thiserror`, `vyrds-lexicon`, `vyrds-proto` and `vyrds-rules`

### Requirement: The referee does no I/O
The referee MUST read no clock, no file, no socket and no database, and MUST draw no random bytes. It is given a stored game and a request, and gives back what to store, what to answer and whom to knock.

#### Scenario: The sources are clean
- **WHEN** the sources of `vyrds-referee` are scanned
- **THEN** none names the network, the file system, the clock, the environment, a random source, a logger, `tokio`, `tonic` or `rusqlite`

### Requirement: A host judges a whole game in-process
A program that holds the stored game itself SHALL be able to open a game, seat its players, judge every move and show each seat its view by calling the referee, with no server, no listener and no database. The host signs each seat's requests with the key it made for that seat. A game rebuilt from the stored seed and moves MUST be judged the same as the game that was never dropped.

#### Scenario: A game is played to its end with no server
- **WHEN** a host opens a game of two seats, joins both with keys it made, and plays the moves of a whole game through the referee
- **THEN** every accepted move is one change to store, the last view shows the game ended with its result, and nothing was listened on or written

#### Scenario: A refused move gives nothing to store
- **WHEN** a seat places tiles that form a word the game's word list lacks
- **THEN** the decision holds no change, and its answer is the unchanged view with the reason `NOT_A_WORD`

#### Scenario: A seat sees its own rack only
- **WHEN** the host asks for the view of each seat of a running game
- **THEN** each view holds the rack of its own seat, and the same board, scores and turn

#### Scenario: A stored game goes on after a restart
- **WHEN** the host keeps only the record and the ruleset bytes, drops everything else, and judges the next move from them
- **THEN** the answer equals the answer of a host that dropped nothing

#### Scenario: A request signed with another seat's key is not served
- **WHEN** a move for seat 0 is signed with the key of seat 1
- **THEN** the referee refuses the request and nothing changes

### Requirement: The server judges with the referee crate
`vyrds-server` SHALL depend on `vyrds-referee` for every decision and SHALL hold no copy of it. The path `vyrds_server::referee` stays as a re-export of the crate.

#### Scenario: The server's referee is the crate
- **WHEN** a stored game made with `vyrds_referee` is given to a function named through `vyrds_server::referee`
- **THEN** it compiles and judges, because the two paths name the same items

#### Scenario: The server holds no referee sources
- **WHEN** the sources of `vyrds-server` are listed
- **THEN** there is no `referee` folder among them
