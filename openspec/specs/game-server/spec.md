# game-server Specification

## Purpose
The server as table and referee: it opens games, seats players, checks every move with the rules, and shows each seat its own rack only.
## Requirements
### Requirement: Creating a game returns its id and a join secret
`CreateGame` SHALL open a game for two to four seats and return a game id of 16 random bytes and a join secret of 32 random bytes. The server draws the game's seed from the operating system, pins the newest word list it holds and its configured ruleset to the game, and stores the join secret only as its SHA-256. A player count outside two to four MUST be answered `INVALID_ARGUMENT`. When the number of stored games has reached the configured cap, `CreateGame` MUST be answered `RESOURCE_EXHAUSTED` and store nothing.

#### Scenario: A game is opened
- **WHEN** a client asks for a game of two seats
- **THEN** it gets a 16-byte id and a 32-byte secret, and the stored game is waiting with no seat taken

#### Scenario: Two games differ
- **WHEN** two games are opened
- **THEN** their ids, their secrets and their seeds all differ

#### Scenario: The secret is not stored
- **WHEN** the database is read after a game is opened
- **THEN** no row holds the join secret, and the game's row holds its SHA-256

#### Scenario: A bad player count is refused
- **WHEN** a client asks for a game of one seat or of five
- **THEN** the answer is `INVALID_ARGUMENT`

#### Scenario: The cap is kept
- **WHEN** the cap is 2, two games are stored and a third is asked for
- **THEN** the answer is `RESOURCE_EXHAUSTED` and two games are stored

### Requirement: A seat is joined with the join secret
`JoinGame` SHALL give the joiner the next free seat, in join order, when the body's join secret is the game's. A wrong secret MUST be answered `PERMISSION_DENIED`. Joining again with a key that already holds a seat returns that seat and changes nothing. A join with a new key when every seat is taken MUST be answered `FAILED_PRECONDITION`. A name longer than 256 bytes MUST be answered `INVALID_ARGUMENT`. The game is waiting until every seat is taken and active from then on, with seat 0 to move.

#### Scenario: Seats fill in join order
- **WHEN** two clients join a two-seat game one after the other
- **THEN** the first holds seat 0, the second holds seat 1, and the game is active with seat 0 to move

#### Scenario: A wrong secret is refused
- **WHEN** a client joins with a secret that differs in one byte
- **THEN** the answer is `PERMISSION_DENIED` and no seat is taken

#### Scenario: A repeated join is the same seat
- **WHEN** the client that holds seat 0 sends its join again
- **THEN** it is answered with seat 0's view and the game still has one seat taken

#### Scenario: A full game takes no one else
- **WHEN** a third key joins a two-seat game with the right secret
- **THEN** the answer is `FAILED_PRECONDITION`

#### Scenario: An unknown game is not found
- **WHEN** a client joins a game id the server does not hold
- **THEN** the answer is `NOT_FOUND`

#### Scenario: A long name is refused
- **WHEN** a client joins with 257 name bytes
- **THEN** the answer is `INVALID_ARGUMENT`

### Requirement: The server referees every move
`MakeMove` SHALL judge a placement, an exchange, a pass or a resignation with the rules crate, the game's pinned ruleset and the game's pinned word list. An accepted move is stored and the answer is the seat's new view. A refused move MUST store nothing; the answer is the unchanged view and a refusal that names the reason and, where there is one, the word or the cell at fault. A move for a game that is still waiting MUST be refused as not started.

#### Scenario: A placement is accepted and scored
- **WHEN** seat 0 of a new classic game holds the tiles for a listed word and places it across the centre
- **THEN** the answer shows the word on the board, seat 0's score, a full rack again and seat 1 to move

#### Scenario: A word the list lacks is refused
- **WHEN** seat 0 places tiles that form a word missing from the game's word list
- **THEN** the answer carries the reason `NOT_A_WORD` and the word, and the game has no move

#### Scenario: Every refusal of the rules has its reason
- **WHEN** a move is sent that breaks each rule of the rules crate in turn
- **THEN** each answer carries the matching reason, and the game is unchanged every time

#### Scenario: A move out of turn is refused
- **WHEN** seat 1 passes while seat 0 is to move
- **THEN** the answer carries the reason `NOT_YOUR_TURN`

#### Scenario: A waiting game takes no move
- **WHEN** seat 0 passes before seat 1 has joined
- **THEN** the answer carries the reason `NOT_STARTED`

#### Scenario: An exchange and a pass are played
- **WHEN** seat 0 exchanges two tiles and seat 1 passes
- **THEN** seat 0's rack has two new tiles, the bag count is unchanged, and seat 0 is to move

#### Scenario: A resignation ends the game
- **WHEN** seat 1 resigns while seat 0 is to move
- **THEN** the game is ended, the result names seat 1 as resigned and seat 0 as the winner

### Requirement: A move names the move number it follows
A `MakeMove` body SHALL carry the number of moves the game had when the move was made. A move whose number equals the game's count is judged. A move whose number is one less, from the seat that made the last stored move and equal to it, MUST be answered with the current view and no refusal, and MUST NOT be stored again. Any other number MUST be refused as stale with the current view.

#### Scenario: A retry is not played twice
- **WHEN** seat 0's accepted pass is sent a second time with the same move number
- **THEN** the answer has no refusal, and the game still has one move

#### Scenario: An old move is stale
- **WHEN** a game has four moves and a seat sends a move numbered 1
- **THEN** the answer carries the reason `STALE` and the view with four moves

#### Scenario: A move from the future is stale
- **WHEN** a game has no move and a seat sends a move numbered 3
- **THEN** the answer carries the reason `STALE`

### Requirement: A seat sees its own rack and never another's
A view SHALL be made for one seat. It shows the state, every seat's name bytes and score, the board, the number of tiles in the bag, the seat to move, the move number, the history, the result, the word list identity, the ruleset hash and that seat's rack. A view MUST NOT hold another seat's rack, the order of the bag, the seed, a public key, a knock handle or the join secret. An exchange MUST appear in the history as a count of tiles. A waiting game shows no rack.

#### Scenario: Two seats see different racks
- **WHEN** both seats of an active game sync
- **THEN** each view holds seven tiles, the two racks are the ones the game's seed deals to seats 0 and 1, and neither view holds the other's

#### Scenario: An exchange hides its tiles
- **WHEN** seat 0 exchanges three tiles and seat 1 syncs
- **THEN** seat 1's history shows an exchange of 3 by seat 0 and no tile of it

#### Scenario: Nothing secret is in an answer
- **WHEN** every answer of a whole game is searched for the seed, the join secret's hash, each public key and each knock handle
- **THEN** none is found

#### Scenario: The ruleset comes with join and sync
- **WHEN** a seat joins or syncs
- **THEN** the answer carries the game's ruleset, and its SHA-256 as stored equals the view's ruleset hash

### Requirement: A game replays from its stored seed and moves
The server SHALL store, for each game, its seed, its ruleset, its word list identity, its seats and every accepted move in order, and SHALL build every answer by folding the stored seed and moves through the rules crate. After a restart every game MUST be exactly as it was. A game whose ruleset or word list the server no longer holds MUST be answered `FAILED_PRECONDITION`.

#### Scenario: A restart changes nothing
- **WHEN** a server with a game of several moves is stopped and a new one is started on the same data folder
- **THEN** each seat's view equals its view before the stop, and the game goes on

#### Scenario: The stored record is the game
- **WHEN** the stored seed and moves of a game are replayed with the rules crate outside the server
- **THEN** the board, the scores and each rack equal what the seats were shown

#### Scenario: A game keeps its word list
- **WHEN** a game was opened with list version 1 and the server is restarted holding versions 1 and 2
- **THEN** the game is still judged by version 1, and a new game pins version 2

#### Scenario: A game without its list is not judged
- **WHEN** a server is started without the word list a stored game pinned, and a seat syncs that game
- **THEN** the answer is `FAILED_PRECONDITION`

### Requirement: A seat can follow a game
`WatchGame` SHALL send the seat its current view at once, and a new view after every change to the game: a seat joining and every accepted move. The stream MUST end after it has sent the view of an ended game. A refused move sends nothing.

#### Scenario: A watcher sees the other seat's move
- **WHEN** seat 1 watches an active game and seat 0 makes an accepted move
- **THEN** seat 1's stream sends a view with that move in its history and seat 1 to move

#### Scenario: The stream starts with the present
- **WHEN** a seat starts to watch a game with three moves
- **THEN** the first view sent has three moves

#### Scenario: The stream ends with the game
- **WHEN** a watched game ends
- **THEN** the stream sends the ended view and closes

### Requirement: A word list can be fetched by its identity
`GetWordList` SHALL return the compiled file of the word list whose identity is asked for, so that the bytes returned hash to that identity. An identity the server does not hold MUST be answered `NOT_FOUND`. The call needs no signature.

#### Scenario: The pinned list is fetched and checked
- **WHEN** a client asks for the word list identity from its view
- **THEN** the bytes returned load as a word list with exactly that identity

#### Scenario: An unknown list is not found
- **WHEN** a client asks for a version with a hash the server does not hold
- **THEN** the answer is `NOT_FOUND`

