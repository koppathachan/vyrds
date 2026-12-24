## Why

The server referees, and so far only a script can sit at its table. An app needs two things to show a game: a library that talks to the server with a seat's key, and a widget that draws the board. Both must be usable by any app, so that the chat app and a later standalone app show the same game.

## What Changes

- Add `crates/client` (package `vyrds-client`): what an app uses to talk to the server.
  - It works out each game's seat key from a root secret and the game id, so the root secret never leaves the device and the server sees unrelated keys.
  - It makes and reads invites, and encrypts player names under a key from the invite, so the server stores names it cannot read.
  - It previews a move with the rules crate before sending it.
- Add `flutter/vyrds_ui`: a pure Dart package with the board, the rack and the game screen. It talks only to an abstract `GameBackend` and depends on no bridge and no app. Tiles are placed by drag and drop. The look and the wording are Vyrds's own.
- Add `crates/bridge` (package `vyrds-bridge`) and `flutter/vyrds_ui/example`: a tiny iOS and Android app that implements `GameBackend` through `flutter_rust_bridge` 2.12.0 and plays a real game against a local server. The generated bindings are committed.

Not in this change: the standalone Vyrds app, linking two apps, storing the root secret in a platform key store, push alerts, a computer opponent, deploy files, and anything in the chat app.

## Capabilities

### New Capabilities

- `game-client`: seat keys from a root secret, invites, encrypted names, signed requests, the move preview, and the word list check.
- `game-widget`: the `GameBackend` interface, the board, the rack, drag and drop, the game screen, and Vyrds's look and wording.
- `example-app`: the bridge and the example app that plays against a local server.

### Modified Capabilities

None.

## Impact

- **Code:** new crates `crates/client` and `crates/bridge`; a new Flutter package `flutter/vyrds_ui` with its `example` app.
- **Dependencies:** `hkdf`, `chacha20poly1305`, `base64` and `getrandom` for the client; `flutter_rust_bridge` 2.12.0 for the bridge and the example app. `flutter/vyrds_ui` depends on the Flutter SDK alone. `vyrds-rules` still has none.
- **Lints:** `crates/bridge` is the one crate that allows `unsafe` code, for the generated glue; it holds no logic.
- **CI:** a Flutter job that runs `flutter analyze` and `flutter test` for the package and the example app.
- **Layering:** `rules` ← `lexicon` ← `proto` ← `client` ← `bridge`. The widget knows none of them.
- **Later layers:** the chat app supplies its own `GameBackend` through its own bridge to `vyrds-client`; a standalone app is the example grown up.
