## 1. Resigning in the rules crate

- [x] 1.1 Add `Move::Resign`, `Outcome::Resigned` and `GameResult::resigned`; accept a resignation from any player of a running game, out of turn included, and end the game with the scores of an ending by passes and the resigned player left out of the winners
- [x] 1.2 Test `game-end/a-player-may-resign` and the new scenarios of `game-replay/players-move-in-turn`; add resignations to the generated games of the property tests
- [x] 1.3 Add the `resign` command to the terminal game and test `terminal-game/a-person-may-resign-at-the-terminal`

## 2. The ruleset file reader as its own crate

- [x] 2.1 Move `crates/cli/src/ruleset_file` to `crates/ruleset-file` (package `vyrds-ruleset-file`) with the same API, and its tests with it; `crates/cli` depends on the new crate

## 3. The wire contract

- [x] 3.1 Add `buf.yaml` and the files `game.proto`, `game_service.proto` and `knock_service.proto` under `proto/vyrds/v1`; `buf lint` passes
- [x] 3.2 Add `crates/proto` (package `vyrds-proto`) with the committed generated code pulled in by `include!`, and the test that regenerates it with a vendored `protoc` and compares, or rewrites it when `VYRDS_UPDATE_GENERATED=1`
- [x] 3.3 Add the `signing` module: the bytes a seat signs for a call, and the call names
- [x] 3.4 Add the `convert` module: ruleset, tile, placement, move, scored word, result and word list identity between wire messages and rules and lexicon values, with typed refusals
- [x] 3.5 Test `wire-contract/the-wire-contract-is-the-package-vyrds-v1` (the import scan), `the-generated-code-is-committed-and-current`, `a-seat-request-is-a-signed-payload` and `wire-messages-convert-to-rules-values-and-back`
- [x] 3.6 Add the `buf lint` step to CI

## 4. The referee

- [ ] 4.1 Add `crates/server` (package `vyrds-server`) with its workspace dependencies
- [ ] 4.2 Add the `referee` module with no I/O: the stored game record, signature checks, opening a game from given random bytes, joining, judging a move with the move-number rule, the knock decision, and the view for a seat
- [ ] 4.3 Add the refusal mapping: every refusal of the rules crate to its `MoveRefusalReason`, word, cell and sentence
- [ ] 4.4 Test `seat-keys/every-seat-request-is-signed-by-the-seats-key` and `seat-keys/joining-proves-the-key` on the referee
- [ ] 4.5 Test `game-server/a-seat-is-joined-with-the-join-secret`, `the-server-referees-every-move`, `a-move-names-the-move-number-it-follows` and `a-seat-sees-its-own-rack-and-never-anothers` on the referee
- [ ] 4.6 Add the purity test: scan `crates/server/src/referee` for the store, the network, the clock and tokio

## 5. The store

- [ ] 5.1 Add the `store` module: the schema with its version, opening and creating the database, rulesets by hash, games, seats, moves and knock handles, and one transaction per change
- [ ] 5.2 Test `seat-keys/the-server-has-no-accounts` (the schema scan, two games share nothing) and `server-config/the-server-keeps-its-data-in-its-own-folder`
- [ ] 5.3 Test `game-server/creating-a-game-returns-its-id-and-a-join-secret` on the store and the referee: the secret is stored as its hash, the cap is kept

## 6. Settings, TLS and the knock target

- [ ] 6.1 Add the `config` module: the TOML settings with relative paths, unknown keys refused, and typed errors that name the file and the key
- [ ] 6.2 Add `crates/server/vyrds-server.example.toml` with placeholders only, and test `server-config/the-server-reads-its-settings-from-a-file`
- [ ] 6.3 Add the `dev_cert` module and command: a self-signed certificate and key for local names
- [ ] 6.4 Add the `knock` module: the `KnockTarget` trait and `GrpcKnock`; add the recording double to `tests/support`

## 7. The service

- [ ] 7.1 Add the `service` module: the tonic `GameService` over the referee and the store, status codes by design decision D8, random bytes from the operating system, and knocks sent as their own task after the change is stored
- [ ] 7.2 Add the hub and `WatchGame`: the current view first, a view after every change, the end of the stream after an ended game
- [ ] 7.3 Add `GetWordList` over the library of loaded lists
- [ ] 7.4 Add `main`: `serve --config` with TLS, tracing set up once, a clean stop on a signal; and `dev-cert`
- [ ] 7.5 Test, with no listener, the status codes of D8, `game-server/a-seat-can-follow-a-game`, `game-server/a-word-list-can-be-fetched-by-its-identity`, `game-server/a-game-replays-from-its-stored-seed-and-moves` (a second service on the same store, the outside replay, the pinned list, the missing list) and every scenario of `turn-knock` but the real target
- [ ] 7.6 Test the three full-path flows, each once, with a real server in a temporary folder: two seats finish a game over TLS while one watches (also `server-config/the-server-speaks-only-tls`); a stop and a start in the middle of a game; the real knock target reaching a listening `KnockService`

## 8. Done

- [ ] 8.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass
- [ ] 8.2 `cargo tree -p vyrds-rules` lists `vyrds-rules` alone; `cargo tree` for the workspace lists no `openmls` and no `vyajena` crate
- [ ] 8.3 `buf lint` passes
- [ ] 8.4 Play a short game by hand against a local server with a script client
- [ ] 8.5 `openspec validate vyrds-server --strict` passes
- [ ] 8.6 Update `README.md`, `CLAUDE.md` (the arrow line) and `openspec/config.yaml`
