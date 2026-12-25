# vyrds_ui_example

A small iOS and Android app that plays a real game of Vyrds: the game screen
of `vyrds_ui` over one seat of the Rust client crate, reached through
`flutter_rust_bridge` 2.12.0.

It is an example and a test bed, not a product. It keeps nothing: the root
secrets of its two players live in memory and are gone when the app closes.

## What is where

| Path | What it holds |
| --- | --- |
| `lib/src/bridge/` | `BridgeBackend`, the `GameBackend` of the game screen; the mapping from the bridge's values to the widget's models; the door to the Rust side |
| `lib/src/screens/` | Settings, the lobby, and the page around the game screen |
| `lib/src/rust/` | The generated Dart bindings. Never edited by hand |
| `rust_builder/` | Cargokit, which builds `crates/bridge` when the app is built |
| `tool/local_server.sh` | Starts a game server on this machine |
| `integration_test/` | A whole game, played on a simulator against that server |

The Rust side of the bindings is `crates/bridge/src/frb_generated.rs`.

## The screens

- **Settings.** The server's address (`https://host:port`) and its
  certificate as PEM text. The app has no server built in: with no settings
  it asks for them before anything else.
- **Lobby.** Two players share the device, "Player 1" and "Player 2", each
  with a root secret of their own. Open a game for two and copy its invite,
  join a game with an invite, and switch between the players. Each keeps
  their own seat.
- **Game.** `VyrdsGameScreen` for the seat of the player chosen in the
  lobby. `Lobby` leads back, to hand the device to the other player.

## Start a server

```sh
flutter/vyrds_ui/example/tool/local_server.sh
```

It builds the repository's `vyrds-server`, makes a certificate for this run
in a temporary folder, listens on a free loopback port, and prints the
address, the server's process id and one line with two `--dart-define`
values:

- `VYRDS_ADDRESS`: the address.
- `VYRDS_CERT_B64`: the certificate file in base64.

Leave it running, and stop it with Ctrl-C. An Android emulator reaches the
same server under `https://10.0.2.2:<port>`; the certificate covers that
address.

## Run the app

Rust with the targets of the platform is needed; Cargokit installs a missing
target through `rustup`. The first build compiles the Rust library and takes
some minutes.

```sh
cd flutter/vyrds_ui/example
flutter run -d <device id> <the two --dart-define values>
```

Without the two values the app opens on the settings screen, where the
address and the certificate text can be typed or pasted.

Build for a simulator by naming the device, as above. With Xcode 27,
`flutter build ios --simulator`, which builds for every simulator
architecture at once, stops at a check of the Flutter framework.

## Tests

```sh
flutter analyze
flutter test
```

These need no native library and no server: the screens are tested over a
fake of the bridge, and the mapping over plain values.

The integration test plays a whole game on one device: Player 1 opens a
game and joins it, Player 2 joins with the invite, a word is put on the
board by dragging tiles, and both pass until the game ends.

```sh
flutter test integration_test/full_game_test.dart \
  -d <simulator id> <the two --dart-define values>
```

It is run by hand: it needs a simulator and a running server.

## Regenerate the bindings

After a change under `crates/bridge/src/api`:

```sh
cargo install flutter_rust_bridge_codegen --version 2.12.0 --locked
cd flutter/vyrds_ui/example
flutter_rust_bridge_codegen generate
```

This rewrites `lib/src/rust/` and `crates/bridge/src/frb_generated.rs`.
Commit both. The settings are in `flutter_rust_bridge.yaml`. The generator,
the Rust crate `flutter_rust_bridge` and the Dart package of that name must
stay at one version; tests on both sides check it.
