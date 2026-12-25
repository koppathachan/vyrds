## Why

A host app wants to carry a Vyrds game over its own channel: its own referee program judges the moves, and views and moves travel as opaque bytes through a channel the host already has. Today the referee logic sits inside `vyrds-server`, and the snapshot and preview logic inside `vyrds-client`; both crates pull in gRPC, TLS and an async runtime, and the server also pulls in SQLite. The widget can only be fed typed values, so a host's bridge must name every field of Vyrds's models. A change in Vyrds then forces a change in the host.

## What Changes

- Add `crates/referee` (package `vyrds-referee`): the referee that is `vyrds_server::referee` today, as a library of its own with no transport, no store and no runtime. `vyrds-server` depends on it and behaves as before.
- Add `crates/table` (package `vyrds-table`): the `table` module of `vyrds-client` as a crate of its own: a snapshot and a move preview from view bytes, with no transport. `vyrds-client` depends on it and re-exports it.
- `vyrds-proto`: the gRPC client and server code moves behind the feature `grpc`, off by default, so the message types build without `tonic`. Add `view::without_rack` and `view::holds_rack`, `signing::signed_payload`, the message `MovePreview`, and a re-export of the `Message` trait.
- `flutter/vyrds_ui`: add `ByteGameBackend`, a `GameBackend` built on a `GameChannel` of bytes: view bytes in, move bytes out. The package reads and writes the `vyrds.v1` bytes itself, in pure Dart. The screen learns to show a game to a watcher who holds no seat.
- Guards: tests and CI steps that fail when `vyrds-referee`, `vyrds-table` or the default build of `vyrds-proto` gains `tonic`, a TLS library, `rusqlite` or `tokio`.
- A document on how a host embeds Vyrds over its own channel.

Not in this change: any code of a host app, a new transport, a change to the game service or to how the standalone server and client behave, a tag.

## Capabilities

### New Capabilities

- `game-referee`: the referee as a library: its decisions with no I/O, a whole game judged in-process, and a dependency tree free of transport, store and runtime.
- `game-table`: a view read into a snapshot, the preview of a move, both from bytes, with no transport in the tree.

### Modified Capabilities

- `wire-contract`: the message types build without gRPC; a view can be shown without its rack; a signed payload can be built with any signer; the preview of a move has a message.
- `game-client`: the table is no longer a module of the client's core; the client uses the table crate.
- `game-widget`: a byte channel drives the widget; a watcher sees the table and cannot move.

## Impact

- **Code:** new crates `crates/referee` and `crates/table`; `crates/server/src/referee` and `crates/client/src/table` move into them; `crates/proto` gains a feature, a module and a message; new Dart files under `flutter/vyrds_ui/lib/src/bytes`.
- **APIs:** `vyrds_server::referee` and `vyrds_client::table` stay as re-exports. `Table::read` takes a function that reads a seat's name in place of a name key. The generated gRPC modules need `vyrds-proto`'s feature `grpc`.
- **Dependencies:** none added. `vyrds-rules` still has none. `flutter/vyrds_ui` still depends on the Flutter SDK alone.
- **Wire contract:** one added message, `MovePreview`. No call and no existing message changes.
- **Layering:** `rules` ← `lexicon` ← `proto` ← `referee` ← `server`, and `proto` ← `table` ← `client` ← `bridge`.
- **CI:** three steps beside the guard on `vyrds-rules`.
- **Standalone path:** the server, the client's transport, the bridge and the example app behave as before.
