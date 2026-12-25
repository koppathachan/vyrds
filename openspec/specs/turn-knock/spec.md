# turn-knock Specification

## Purpose
How the server tells a seat that its turn has begun, through an opaque handle and nothing else.
## Requirements
### Requirement: A seat may register a knock handle
`SetKnockHandle` SHALL store opaque bytes as the seat's knock handle, replace an earlier handle, and clear it when the bytes are empty. A handle longer than 128 bytes MUST be answered `INVALID_ARGUMENT`. A handle MUST NOT appear in any view or in any answer to another seat.

#### Scenario: A handle is stored and replaced
- **WHEN** a seat sets a handle and then sets another
- **THEN** only the second is knocked when its turn begins

#### Scenario: A handle is cleared
- **WHEN** a seat sets a handle, then sets empty bytes, and its turn begins
- **THEN** nothing is knocked

#### Scenario: A long handle is refused
- **WHEN** a seat sets a handle of 129 bytes
- **THEN** the answer is `INVALID_ARGUMENT`

### Requirement: The server knocks when a seat's turn begins
The server SHALL call the knock target once, with the seat's handle and nothing else, when a turn begins for a seat that has a handle: after an accepted move by another seat that leaves the game active, and for seat 0 when the last seat joins. It MUST NOT knock when a move is refused, when the game ends, or for a seat without a handle. A knock that fails MUST NOT change the answer to the mover or the stored game.

#### Scenario: A move knocks the next seat
- **WHEN** seat 1 has registered a handle and seat 0 makes an accepted move
- **THEN** the knock target is called once with exactly seat 1's handle

#### Scenario: The start of the game knocks seat 0
- **WHEN** seat 0 has registered a handle and seat 1 joins, which fills the game
- **THEN** the knock target is called once with seat 0's handle

#### Scenario: A refused move knocks no one
- **WHEN** seat 0 sends a move that is refused
- **THEN** the knock target is not called

#### Scenario: The end of the game knocks no one
- **WHEN** a seat resigns
- **THEN** the knock target is not called

#### Scenario: A failing knock does not undo a move
- **WHEN** the knock target fails and seat 0 makes an accepted move
- **THEN** seat 0's answer has no refusal and the move is stored

### Requirement: The knock target is a configured call
The real knock target SHALL call `vyrds.v1.KnockService/Knock` at the address in the settings, with a request that holds the handle and no other field. Without a knock section in the settings the server MUST send nothing.

#### Scenario: The real target reaches a listener
- **WHEN** a `KnockService` listens at an address, the server is configured with it, and a turn begins for a seat with a handle
- **THEN** the listener receives one request whose handle equals the seat's

#### Scenario: No target, no call
- **WHEN** the settings have no knock section and a turn begins for a seat with a handle
- **THEN** the move is accepted and nothing is sent

