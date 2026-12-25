# seat-keys Specification

## Purpose
How a seat is one Ed25519 key made for one game, and how every request for a seat is signed and checked.
## Requirements
### Requirement: The server has no accounts
The server SHALL keep no account, no user id, no device id and no name in clear. Its database holds games, seats, moves and rulesets, and nothing that connects one game to another. A seat is one public key, given when the seat is joined. The database MUST NOT store a time.

#### Scenario: The database has no place for a person
- **WHEN** the schema of a fresh database is read
- **THEN** its tables are exactly `meta`, `rulesets`, `games`, `seats` and `moves`, and no column holds a user, a device, an address or a time

#### Scenario: Two games of one person share nothing
- **WHEN** one client joins two games with two different keys
- **THEN** no row of the first game equals or names any value of the second

#### Scenario: A name is stored as it came
- **WHEN** a seat joins with the name bytes 9f 02 c4
- **THEN** every other seat's view shows exactly those bytes for it

### Requirement: Every seat request is signed by the seat's key
The server SHALL accept a `MakeMove`, `SyncGame`, `WatchGame` or `SetKnockHandle` request only when its signature verifies under the public key stored for the seat the body names. A request that fails this MUST be answered `UNAUTHENTICATED` and MUST change nothing. A key that is not 32 bytes or a signature that is not 64 bytes MUST be answered `INVALID_ARGUMENT`.

#### Scenario: A request signed by the seat is served
- **WHEN** seat 1 sends a `SyncGame` request signed with the key it joined with
- **THEN** the server answers with seat 1's view

#### Scenario: A request signed by another key is refused
- **WHEN** a `SyncGame` request names seat 1 and is signed with seat 0's key
- **THEN** the answer is `UNAUTHENTICATED`

#### Scenario: A changed payload is refused
- **WHEN** one byte of a signed `MakeMove` payload is changed after signing
- **THEN** the answer is `UNAUTHENTICATED` and the game has no new move

#### Scenario: A payload signed for another call is refused
- **WHEN** a payload signed for `SyncGame` is sent to `SetKnockHandle`
- **THEN** the answer is `UNAUTHENTICATED` and the seat's handle is unchanged

#### Scenario: A signature of the wrong length is refused
- **WHEN** a request carries a 10-byte signature
- **THEN** the answer is `INVALID_ARGUMENT`

#### Scenario: A seat that does not exist is refused
- **WHEN** a signed request names seat 3 of a two-seat game
- **THEN** the answer is `NOT_FOUND`

### Requirement: Joining proves the key
A `JoinGame` request SHALL be signed by the private half of the public key in its own body. The server MUST refuse a join whose signature does not verify under that key, and MUST NOT store the key.

#### Scenario: A join signed by its own key is accepted
- **WHEN** a client joins with a fresh key, the right join secret and a signature made with that key
- **THEN** it gets a seat, and later requests signed with that key are served

#### Scenario: A join for a key the joiner does not hold is refused
- **WHEN** a join body names one public key and is signed with another
- **THEN** the answer is `UNAUTHENTICATED` and no seat is taken

