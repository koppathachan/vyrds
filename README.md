# Vyrds

Vyrds is an English tile word game: a 15×15 board, a rack of seven, one shared bag, words that cross, bonus cells and two blanks.

This repository holds the game itself, with no tie to any app that shows it.

## Layout

| Path | What it is | State |
|---|---|---|
| `crates/rules` | The rulebook as a pure library (`vyrds-rules`): board, tiles, bag, placement, scoring, turns, game end | Built |
| `crates/cli` | The terminal game (`vyrds-cli`, program `vyrds`): a hot-seat game for two to four people | Built |
| `crates/lexicon` | The word list (`vyrds-lexicon`): one compact file, its identity, lookups, pinning, the word report record | Built |
| `crates/wordtool` | The word list build tool (`vyrds-wordtool`) | Built |
| `crates/ruleset-file` | The ruleset file reader (`vyrds-ruleset-file`): `data/classic.json` to plain values | Built |
| `crates/proto` | The generated code for `vyrds.v1` (`vyrds-proto`), the bytes a seat signs, conversions to rules values, a view without its rack. The gRPC client and server are behind the feature `grpc` | Built |
| `crates/referee` | The referee as a library (`vyrds-referee`): every decision about a game, with no transport, no store and no runtime | Built |
| `crates/table` | The game as one seat sees it (`vyrds-table`): a snapshot and the preview of a move from view bytes, with no transport | Built |
| `crates/server` | The game server (`vyrds-server`): the referee behind gRPC over TLS, SQLite, no accounts | Built |
| `crates/client` | What an app uses to play on a server (`vyrds-client`): a seat key per game, invites, names between players, one seat's session over TLS | Built |
| `crates/bridge` | Rust-to-Dart glue for the example app (`vyrds-bridge`, `flutter_rust_bridge` 2.12.0); the one crate where `unsafe` is allowed | Built |
| `proto/vyrds/v1` | The wire contract: the game service and the knock service | Built |
| `flutter/vyrds_ui` | The game widget: a pure Dart package with the board, the rack and the game screen, behind an abstract `GameBackend`, with a backend that reads the game as bytes | Built |
| `flutter/vyrds_ui/example` | A small iOS and Android app that plays a real game against a local server through the bridge | Built |
| `data` | Board layout, tile set and word list as data files | Built |
| `deploy` | Files for running the server as its own systemd service: unit, system user, settings template, note. Placeholders only | Built |
| `docs` | How a host embeds the game over its own channel | |
| `openspec` | Specs and changes | |

## Rules of the house

- A game is the fold of its seed and its moves, so any game replays exactly.
- The rules crate has no dependencies and does no I/O.
- The board layout, tile counts and tile points are data, not code.

## Play

A hot-seat game for two to four people at one terminal, started from the repository root:

```sh
cargo run -p vyrds-cli
cargo run -p vyrds-cli -- --players 3
```

Each person presses Enter to take their turn, then types one command:

| Command | What it does |
|---|---|
| `place F8 across HORN` | Puts tiles on the board. The word is typed whole, with the letters already on the board; `down` goes down a column. A letter typed in lower case is played from a blank |
| `exchange AE?` | Swaps tiles with the bag; `?` is a blank |
| `pass` | Gives up the turn |
| `resign` | Gives up the game: it ends for everyone, and the person who resigned cannot win it |
| `help` | Shows the commands |

Options: `--players <2|3|4>`, `--ruleset <path>`, `--words <path>`, `--seed <64 hex digits>`, `--help`. The seed and the word list's identity are printed when the game ends, so the game can be played again.

The default word list is the real one, `data/words/vyrds-words-1.vwl`: 194,148 English words of 2 to 15 letters, built from the Wordnik wordlist (MIT) and Vyrds's own additions. `--words` also takes a plain text file with one word per line. See [data/words/README.md](data/words/README.md).

## Server

The server is the table and the referee: it holds the seed, the bag and every rack, checks each move, and stores the seed and the moves. It has no accounts; a seat is one public key made for one game.

A local server, from the repository root:

```sh
cargo run -p vyrds-server -- dev-cert --out crates/server/local/tls
cargo run -p vyrds-server -- serve --config crates/server/vyrds-server.example.toml
```

It prints the address it listens on. A scripted two-seat game against it:

```sh
cargo run -p vyrds-server --example script_client -- --address https://127.0.0.1:<port> --certificate crates/server/local/tls/cert.pem
```

The settings are described in `crates/server/vyrds-server.example.toml`. There is no plaintext mode.

To run it as a service of its own, see [deploy/README.md](deploy/README.md). Nothing in this repository deploys it.

## Client, widget and example app

`crates/client` is what an app plays with on a server. It derives one seat key per game from a root secret that never leaves the device, reads an invite (`vyrds1.…`: the game id, the join secret and a key for names), seals names so the server sees only opaque bytes, previews a move with `crates/table` before sending it, and holds one seat's session over TLS.

`flutter/vyrds_ui` is the game screen as a pure Dart package. It knows only its `GameBackend` interface; a host app implements that over its own bridge, or gives it a `ByteGameBackend` and carries the bytes.

`flutter/vyrds_ui/example` is a small app for iOS and Android that does so through `crates/bridge`. Two players share one device and play against a server on the same machine:

```sh
flutter/vyrds_ui/example/tool/local_server.sh
cd flutter/vyrds_ui/example
flutter run -d <device id> <the two --dart-define values the script printed>
```

See [flutter/vyrds_ui/example/README.md](flutter/vyrds_ui/example/README.md) for the integration test and for regenerating the bindings.

## Embedding

A host app can run the game with no Vyrds server: its own referee program judges with `vyrds-referee`, its device core reads views and previews moves with `vyrds-table`, and its screen is `VyrdsGameScreen` on a `ByteGameBackend`, which takes view bytes in and gives move bytes out. The host carries the bytes and reads none of them. None of those crates pulls in gRPC, TLS, SQLite or an async runtime.

See [docs/embedding.md](docs/embedding.md).

## Wire contract

`proto/vyrds/v1` is linted with `buf lint`. The generated Rust code is committed in `crates/proto`; after a change to a proto file, rewrite it with:

```sh
VYRDS_UPDATE_GENERATED=1 cargo test -p vyrds-proto --test generated_code
```

## Build

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
buf lint
```

Where Flutter code changed, also `flutter analyze` and `flutter test` in `flutter/vyrds_ui` and in `flutter/vyrds_ui/example`.

## Licence

Apache-2.0. See [LICENSE](LICENSE).
