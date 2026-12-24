## 1. The client's core

- [ ] 1.1 Add `crates/client` (package `vyrds-client`) with its workspace dependencies: `hkdf`, `chacha20poly1305`, `base64`, `getrandom`, `ed25519-dalek`, `sha2`, `tonic`, `tokio`, `thiserror`
- [ ] 1.2 Add the `keys` module: the root secret and the seat key by design decision D1, with the fixed-value test
- [ ] 1.3 Add the `invite` module: the invite, its text form and its reader with typed refusals
- [ ] 1.4 Add the `names` module: padding, XChaCha20-Poly1305 with the game id as associated data, and the unknown name
- [ ] 1.5 Add the `requests` module: every seat body built and signed
- [ ] 1.6 Add the `table` module: the last view as rules values, the preview with and without a word list, the rack check, and the refusal in the server's shape
- [ ] 1.7 Test `game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id`, `an-invite-carries-the-game-id-the-join-secret-and-a-name-key`, `names-are-encrypted-between-the-players`, `the-client-signs-every-seat-request` (the verify scenario) and `a-move-is-previewed-before-it-is-sent`
- [ ] 1.8 Add the purity test for `game-client/the-clients-core-does-no-io`

## 2. The client's transport and session

- [ ] 2.1 Add the `transport` module: a tonic channel over TLS that trusts one given certificate, and the calls of `GameService`, with link errors apart from refusals
- [ ] 2.2 Add the `session` module: open a game, join with an invite, sync, watch as a stream of views, place with the preview first, exchange, pass, resign, set a knock handle, fetch the word list against the pin
- [ ] 2.3 Test `game-client/a-fetched-word-list-is-checked-against-the-games-pin`
- [ ] 2.4 Test the one full-path flow, `game-client/two-clients-finish-a-game-against-a-server`, with a server in a temporary folder; in it, search every request for the root secret and the name key

## 3. The widget package

- [x] 3.1 Create `flutter/vyrds_ui` as a Flutter package with no dependency beyond the SDK
- [x] 3.2 Add the models and the `GameBackend` interface
- [x] 3.3 Add `VyrdsTheme` and the tile, the bonus cell and the centre ring
- [x] 3.4 Add the board, the rack and drag and drop with waiting tiles, and the blank's letter picker
- [x] 3.5 Add the game screen: the table bar, the preview line, `Play`, `Recall`, `Shuffle`, the exchange picker, `Pass` and `Resign` with confirmation, the waiting state and the result
- [x] 3.6 Add the fake backend under `test/` and widget tests for every requirement of `game-widget`, each named with its `// spec:` line
- [x] 3.7 Add the tests for the package's dependencies and imports, the theme's hues and the wording scan
- [x] 3.8 `flutter analyze` and `flutter test` pass in `flutter/vyrds_ui`

## 4. The bridge and the example app

- [ ] 4.1 Add `crates/bridge` (package `vyrds-bridge`) with `flutter_rust_bridge` 2.12.0, its own lint table, and the API: open a game, read an invite, join, and a seat handle with sync, the snapshot stream, preview, place, exchange, pass and resign
- [ ] 4.2 Create `flutter/vyrds_ui/example` for iOS and Android with `flutter_rust_bridge` 2.12.0 and the `rust_builder` folder pointed at `crates/bridge`; generate and commit the bindings
- [ ] 4.3 Add `BridgeBackend` and its mapping, the settings screen, the two profiles and the lobby
- [ ] 4.4 Test `example-app/the-example-app-implements-gamebackend-through-the-bridge` (the mapping) and `example-app/the-bridge-holds-glue-only` (the versions, the lint tables)
- [ ] 4.5 Add the integration test for `example-app/the-example-app-plays-a-real-game-against-a-local-server` and the script that starts a local server for it
- [ ] 4.6 Run the integration test on an iOS simulator against a local server; build the Android app if the machine allows it; record what was run
- [ ] 4.7 Add the Flutter job to CI: `flutter analyze` and `flutter test` for the package and the example app

## 5. Done

- [ ] 5.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass
- [ ] 5.2 `cargo tree -p vyrds-rules` lists `vyrds-rules` alone
- [ ] 5.3 `flutter analyze` and `flutter test` pass for the package and the example app
- [ ] 5.4 `openspec validate vyrds-client-ui --strict` passes
- [ ] 5.5 Update `README.md`, `CLAUDE.md` and `openspec/config.yaml`
