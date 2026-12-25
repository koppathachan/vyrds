# wire-contract Specification

## Purpose
The package vyrds.v1: its messages and services, the bytes a seat signs, and the committed generated code.
## Requirements
### Requirement: The wire contract is the package vyrds.v1
The wire contract SHALL live in `proto/vyrds/v1` as proto3 files of the package `vyrds.v1`, and SHALL import no other package. It defines `GameService` with the calls `CreateGame`, `JoinGame`, `MakeMove`, `SyncGame`, `WatchGame`, `SetKnockHandle` and `GetWordList`, and `KnockService` with the call `Knock`. `buf lint` with the `STANDARD` rules MUST pass.

#### Scenario: The contract lints clean
- **WHEN** `buf lint` runs at the repository root
- **THEN** it reports nothing

#### Scenario: The contract stands alone
- **WHEN** the proto files are scanned for imports
- **THEN** every import names a file under `vyrds/v1`

### Requirement: The generated code is committed and current
The Rust code generated from the wire contract SHALL be committed in `crates/proto`, and building the workspace MUST NOT need `protoc`. A test MUST fail when the committed code differs from what the proto files generate.

#### Scenario: The committed code matches the proto files
- **WHEN** the code is generated again from `proto/vyrds/v1` into a temporary folder
- **THEN** it equals the committed file byte for byte

### Requirement: A seat request is a signed payload
A call made for a seat SHALL carry the bytes of its body message and an Ed25519 signature over the tag `vyrds.v1`, a zero byte, the name of the call, a zero byte and those bytes. The bytes that are verified MUST be the bytes that are then read as the body. A signature made for one call MUST NOT verify for another call.

#### Scenario: The signed bytes are fixed
- **WHEN** the bytes to sign are built for the call `MakeMove` and a payload of the three bytes 01 02 03
- **THEN** they are the bytes of `vyrds.v1`, then 00, then the bytes of `MakeMove`, then 00, then 01 02 03

#### Scenario: A signature does not move between calls
- **WHEN** a payload is signed for `SyncGame` and the same payload and signature are checked for `WatchGame`
- **THEN** the signature does not verify

### Requirement: Wire messages convert to rules values and back
The proto crate SHALL convert a ruleset, a tile, a placement, a move and a word list identity between their wire messages and the values of the rules and lexicon crates. Converting a value to its message and back MUST give the same value. A message that cannot be a value, such as a letter of two characters or a hash that is not 32 bytes, MUST be refused with a reason.

#### Scenario: The classic ruleset survives the wire
- **WHEN** the classic ruleset is turned into a `Ruleset` message and that message into a ruleset
- **THEN** the two rulesets are equal

#### Scenario: Every kind of move survives the wire
- **WHEN** a placement with a blank, an exchange with a blank, a pass and a resignation are each turned into a `Move` message and back
- **THEN** each comes back equal

#### Scenario: A malformed message is refused
- **WHEN** a `Placement` message whose letter has two characters, a `Move` message with no kind, and a `WordListId` message with a 5-byte hash are converted
- **THEN** each is refused with its own reason

