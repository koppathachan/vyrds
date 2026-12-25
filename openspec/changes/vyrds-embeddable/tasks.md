Do them in order. Tick a task only when its tests pass. Each test names its requirement: `// spec: <capability>/<title-slug>`.

## 1. The proto crate without gRPC

- [x] 1.1 Make the generator write `#[cfg(feature = "grpc")]` on the client and server modules; rewrite the committed file; add the feature `grpc` (off by default) with `tonic` and `tonic-prost` as its optional dependencies; turn it on in `vyrds-server`, `vyrds-client` and the tests that need a service
- [x] 1.2 Add `MovePreview` to `proto/vyrds/v1/game.proto`; `buf lint`; rewrite the generated code
- [x] 1.3 Add the module `view` with `without_rack`, `holds_rack` and its error; re-export `prost::Message` as `vyrds_proto::Message`
- [x] 1.4 Add `signing::signed_payload`
- [x] 1.5 Test `wire-contract/the-message-types-build-without-grpc`, `a-view-can-be-shown-without-its-rack`, `a-signed-payload-is-built-with-any-signer` and `the-preview-of-a-move-has-a-message`

## 2. The referee crate

- [x] 2.1 Add `crates/referee` (package `vyrds-referee`) and move `crates/server/src/referee` into it, public items unchanged
- [x] 2.2 `vyrds-server` depends on it and re-exports it as `vyrds_server::referee`
- [x] 2.3 Move the desk tests of the referee and the purity test to `crates/referee/tests`; no `// spec:` line loses its last test
- [x] 2.4 Test `game-referee/a-host-judges-a-whole-game-in-process` (each scenario), `the-referee-does-no-io` and `the-server-judges-with-the-referee-crate`
- [x] 2.5 Add the tree test for `game-referee/the-referee-is-a-library-with-no-transport-no-store-and-no-runtime`

## 3. The table crate

- [x] 3.1 Add `crates/table` (package `vyrds-table`) and move `crates/client/src/table` into it; `Table::read` takes the function that reads a name; `GameId` moves with it
- [x] 3.2 Add `Table::read_bytes`, `read_ruleset_bytes`, `Table::preview_message` and `Table::preview_bytes`
- [x] 3.3 `vyrds-client` depends on it, re-exports it as `vyrds_client::table`, passes the name key's reader, and builds its requests with `signed_payload`; the bridge still compiles unchanged
- [x] 3.4 Move the snapshot and preview tests to `crates/table/tests`; keep the name tests with the client; no `// spec:` line of `game-client` loses its last test
- [x] 3.5 Test `game-table/a-view-is-read-into-a-snapshot`, `a-placement-is-previewed-from-the-table`, `a-preview-is-given-as-bytes`, `the-table-does-no-io` and `the-table-has-no-transport-in-its-tree`; update the test of `game-client/the-clients-core-does-no-io`
- [x] 3.6 Add the fixture test for `game-table/the-wire-fixtures-are-what-the-rust-code-encodes` and commit the files under `flutter/vyrds_ui/test/fixtures/wire`

## 4. The widget on a byte channel

- [x] 4.1 Add the wire reader and writer and the six message layouts under `flutter/vyrds_ui/lib/src/bytes`
- [x] 4.2 Add `GameChannel` and `ByteGameBackend`; export both
- [x] 4.3 Add `GameSnapshot.watching`, the watcher's screen and its wording
- [x] 4.4 Test `game-widget/a-byte-channel-drives-the-widget` (each scenario), `the-widget-reads-the-bytes-the-rust-code-writes` and `a-watcher-sees-the-table-and-cannot-move`
- [x] 4.5 `flutter analyze` and `flutter test` pass in `flutter/vyrds_ui` and in `flutter/vyrds_ui/example`

## 5. Guards and docs

- [x] 5.1 Add the CI steps for the trees of `vyrds-referee`, `vyrds-table` and `vyrds-proto`, beside the guard on `vyrds-rules`
- [x] 5.2 Add `docs/embedding.md` and the README section and rows; update `CLAUDE.md` and `openspec/config.yaml` for the two crates and the layering

## 6. Done

- [x] 6.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `buf lint`, `openspec validate vyrds-embeddable --strict`
- [x] 6.2 `cargo tree -p vyrds-rules` is one line; `cargo tree -p vyrds-referee` and `cargo tree -p vyrds-table` name none of the banned libraries
- [x] 6.3 The example app builds and its game on the simulator passes against a local server; record what was run. Run on 2026-12-25: `tool/local_server.sh`, then `flutter test integration_test/full_game_test.dart -d <simulator id>` with its two values on an iOS 26.5 simulator; one test, passed, a game of 5 moves
