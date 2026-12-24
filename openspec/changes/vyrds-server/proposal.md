## Why

Vyrds has hidden tiles: the bag and every rack. A phone that held them could peek, so one neutral party must hold them, check each move and keep the score. This change builds that party: the Vyrds server, and the wire contract every app uses to reach it.

## What Changes

- Add the wire contract `vyrds.v1` in `proto/vyrds/v1`: a game service (create, join, move, sync, watch, knock handle, word list) and a knock service. `buf lint` is clean and the generated Rust code is committed in a new crate, `crates/proto` (package `vyrds-proto`).
- Add `crates/server` (package `vyrds-server`, program `vyrds-server`): gRPC with tonic over TLS, and SQLite.
- The server is the referee. It draws the seed, holds the bag and every rack, checks each move with the rules crate and the game's pinned word list, and stores the seed and the moves, so a game replays exactly.
- No accounts. A seat is one Ed25519 public key, made for one game. Every request for a seat is signed by that key. The server never gets a user id or a name it can read: a name is bytes the players encrypted between themselves.
- A seat sees the whole table and its own rack, never another rack and never the seed.
- Turn alerts by knock: a seat may register an opaque handle; when its turn begins the server calls the configured knock target with the handle and nothing else.
- Settings come from a file. An example file ships with placeholders only.
- Add resigning to the rules crate: `Move::Resign` ends the game from any seat at any time. The terminal game gets a `resign` command.
- Move the ruleset file reader out of `crates/cli` into its own crate, `crates/ruleset-file` (package `vyrds-ruleset-file`), because the server is its second user.

Not in this change: the client crate, the Flutter widget, deploy files, the receiving end of the knock (it lives in the chat server), push from a Vyrds notifier, deleting old games, a challenge rule, move clocks, watching a game without a seat.

## Capabilities

### New Capabilities

- `wire-contract`: the package `vyrds.v1`, its lint, its generated code, and the signed payload.
- `seat-keys`: no accounts; a seat is a key; every seat request is signed.
- `game-server`: creating and joining a game, refereed moves, what a seat sees, storage and replay, following a game, fetching a word list.
- `turn-knock`: the knock handle, when the server knocks, and the knock target.
- `server-config`: the settings file, TLS, and the data folder.

### Modified Capabilities

- `game-end`: a game also ends when a player resigns.
- `game-replay`: a resignation is accepted out of turn.
- `terminal-game`: a person may resign at the terminal.

## Impact

- **Code:** new crates `crates/proto`, `crates/server` and `crates/ruleset-file`; `crates/rules` gains `Move::Resign`, `Outcome::Resigned` and `GameResult::resigned`; `crates/cli` uses the moved reader and gains one command.
- **Wire:** new files in `proto/vyrds/v1`, a `buf.yaml` at the repository root.
- **Dependencies:** `tonic`, `tonic-prost`, `prost`, `tokio`, `tokio-stream`, `rusqlite` (bundled SQLite), `ed25519-dalek`, `toml`, `tracing`, `tracing-subscriber`, `rcgen`; for tests and code generation `tonic-prost-build`, `protoc-bin-vendored` and `tempfile`. `vyrds-rules` still has none.
- **CI:** a `buf lint` step.
- **Layering:** `rules` ← `lexicon` ← `proto` ← `server`. `CLAUDE.md` gains the two new crates in its arrow line.
- **Later layers:** the client crate signs with the same bytes the server checks; the chat server implements `KnockService`.
