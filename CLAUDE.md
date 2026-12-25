# Vyrds

An English tile word game. This repo holds the rules engine, the word list, the server, the client and the Flutter widget. Work goes through OpenSpec changes and small pull requests; the owner approves every merge.

## Layering (never break)

- This repo never depends on vyajena code and never on OpenMLS, directly or through another crate.
- `crates/rules` (package `vyrds-rules`) has no dependencies: no third-party crate and no other workspace crate. `cargo tree -p vyrds-rules` lists one line.
- `crates/rules` is pure: no network, no clock, no storage, no crypto, no file parsing, and no randomness other than the seed it is given.
- One allowed use of cipher arithmetic in `crates/rules`: the bag order comes from the seed through a ChaCha20 keystream (owner's decision, 2026-12-24). No keys of people, no signing, no encryption there.
- A player is an index, never an identity.
- A game is the fold of its seed and its moves. An illegal move changes nothing.
- The board layout, tile counts and tile points are data in `data/`. They reach the rules crate as plain values; parsing a file belongs in another crate.
- Arrows point one way: `rules` ← `lexicon` ← `proto` ← `referee` ← `server`, and `proto` ← `table` ← `client` ← `bridge`. A lower layer never imports a higher one. `ruleset-file` and `wordtool` read data files and sit beside `lexicon`; `rules` knows none of them.
- `crates/referee`, `crates/table` and the default build of `crates/proto` are what a host embeds. Their dependency trees never hold `tonic`, a TLS library, `rcgen`, `rusqlite` or `tokio`. The gRPC code of `crates/proto` is behind its feature `grpc`.
- The server keeps no account, no name in clear and no time. A seat is one public key made for one game.
- The client derives each game's seat key from a root secret and the game id. The root secret never leaves the device and never reaches the server.
- `flutter/vyrds_ui` is pure Dart with no dependency beyond the Flutter SDK. It talks only to its abstract `GameBackend`: it never imports the bridge, the example app or any host app. Its `ByteGameBackend` reads and writes `vyrds.v1` bytes by hand; the files in `flutter/vyrds_ui/test/fixtures/wire` keep it in step with the Rust code.
- `crates/bridge` is glue for the example app, with no game logic. It is the only crate where `unsafe` is allowed.

## Wording (trademark care)

Applies to code, comments, docs, specs, data files, commit messages, branch names and pull requests.

- Never write the trademarked name of the classic crossword board game (eight letters: it starts with `Scra` and ends with `bble`). Not as a comparison, not in a link, not in a file name.
- Never use that game's printed names for its bonus squares (the four phrases made of "double" or "triple", then "word" or "letter", then "score"), nor its five-letter nickname for playing a whole rack at once (it starts with `bin` and ends with `go`).
- Say instead: **word multiplier**, **letter multiplier**, **all-tiles bonus**, bonus cell, the classic layout, the classic tile set.
- To cite a web page whose address holds the name, link it by a permanent id that does not (for Wikipedia, `?oldid=<revision>`).

## Standards

The Rust standard is installed in `.claude/rules/stds-rust` (reference: the `stds-rust` skill). It applies in full, with two exceptions for `crates/rules` only, both forced by the no-dependency rule:

- Errors there are hand-written enums that implement `std::error::Error` and `Display`; no `thiserror`.
- It does not log; no `tracing`.

Tests live only in `<crate>/tests/`, never in source files. A test that covers a spec requirement names it: `// spec: <capability>/<title-slug>`.

Definition of done:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
buf lint
```

Where Flutter code changed, also run `flutter analyze` and `flutter test` in `flutter/vyrds_ui` and in `flutter/vyrds_ui/example`.

The bridge's generated bindings are committed on both sides. After a change to the bridge's API, rewrite them with `flutter_rust_bridge_codegen generate` in `flutter/vyrds_ui/example`.

The generated code in `crates/proto/src/generated` is committed. After a change under `proto/`, rewrite it with `VYRDS_UPDATE_GENERATED=1 cargo test -p vyrds-proto --test generated_code`.

The wire fixtures in `flutter/vyrds_ui/test/fixtures/wire` are committed. After a change to a message the widget reads or writes, rewrite them with `VYRDS_UPDATE_FIXTURES=1 cargo test -p vyrds-table --test wire_fixtures`, then update the Dart reader and its tests.

## Repository

`koppathachan/vyrds` on GitHub is private. Never change its visibility.
