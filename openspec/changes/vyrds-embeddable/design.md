## Context

- The referee is `vyrds_server::referee`: every decision of the server, with no I/O. It is public only so that the server's tests can drive it, and `vyrds-server` depends on `tonic` with TLS, `rcgen`, `rusqlite` and `tokio`.
- The snapshot and the preview are `vyrds_client::table`. `vyrds-client` depends on `tonic` with a channel and TLS.
- `vyrds-proto` depends on `tonic` for the generated client and server, so every crate that names a message gets `tonic`.
- `flutter/vyrds_ui` is fed typed values through `GameBackend`. A host's bridge must map each model field by field.
- A host now wants to run the game over its own channel: its referee program holds the bag and the racks, and views and moves travel as bytes the host does not read.

```
host's device ──► move bytes ──► host's channel ──► host's referee ──► vyrds-referee
host's device ◄── view bytes ◄── host's channel ◄── host's referee
     │
     ├─ vyrds-table: snapshot and preview from view bytes (Rust core of the host)
     └─ vyrds_ui ByteGameBackend: the same bytes, straight into the widget
```

## Goals / Non-Goals

**Goals:**

- A host can judge a game with the referee and no gRPC, TLS, SQLite or async runtime in its build.
- A host's device core can read a view and preview a move with none of those either.
- A host's bridge passes Vyrds bytes untouched; a change to Vyrds's models needs no edit in the host.
- The standalone path (server, client transport, bridge, example app) behaves exactly as before.

**Non-Goals:**

- Any host code, any sealing or carrying of the bytes, any new transport.
- A change to a call or to an existing message of `vyrds.v1`.
- A referee entry point that skips the seat signature.
- A tag or a release.

## Decisions

### D1. The referee is its own crate, `vyrds-referee`

`crates/referee` holds `decide`, `record`, `request`, `table` and `error`, with the public items the module has today, at the crate root. `vyrds-server` depends on it and keeps the path `vyrds_server::referee` as a re-export.

- Its dependencies are `prost`, `sha2`, `ed25519-dalek`, `thiserror`, `vyrds-lexicon`, `vyrds-proto` and `vyrds-rules`, and nothing else.
- The purity test that scans the referee's sources moves with it.
- The tests that drive the referee at a desk with no store move to `crates/referee/tests`, with their `// spec:` lines. Tests that go through the service, the store or the listener stay in `crates/server/tests`.
- The knock (`Knock`, `set_knock_handle`) stays in the referee: it is a decision. A host that sets no handle is never told to knock.
- `open` still takes a count of stored games and a cap. A host with no cap passes `u64::MAX`.
- Alternative: a feature of `vyrds-server` that turns the service off. Rejected: every optional dependency of the server would need a gate, the guard would have to name the feature set, and one crate in the host's build that turns the feature on brings everything back.

### D2. The table is its own crate, `vyrds-table`

`crates/table` holds what is `vyrds_client::table` today. `vyrds-client` depends on it and keeps the path `vyrds_client::table` and its root re-exports.

A crate was chosen over a feature of `vyrds-client`:

| | Own crate | Feature, off by default |
|---|---|---|
| What keeps `tonic` out | the manifest has no such line | every consumer must leave the feature off |
| The guard | `cargo tree -p vyrds-table` | one `cargo tree` per feature set |
| Feature unification | cannot bring the transport in | one dependant that turns it on brings it in for all |
| Tests | one build | two builds of the client in CI |
| Cost | one more crate | `cfg` lines through the client |

- `Table::read` no longer takes a name key. It takes a function from a seat's name bytes to a name: `&dyn Fn(&[u8]) -> Option<String>`. The client passes one that decrypts with the invite's name key; a host passes its own, or one that knows no name. This keeps `chacha20poly1305` and the invite out of the table crate.
- `GameId` (16 bytes) is defined in the table crate; `vyrds_client::keys::GameId` re-exports it.
- New, for a host that holds bytes: `Table::read_bytes`, `read_ruleset_bytes`, `Table::preview_message` and `Table::preview_bytes`. A view or a ruleset that does not decode is a `ViewError`.
- The tests of the snapshot and the preview move to `crates/table/tests`. The tests of names that do not decrypt stay with the client.

### D3. `vyrds-proto` builds without gRPC unless asked

The generated client and server modules get `#[cfg(feature = "grpc")]`, written by the generator (`client_mod_attribute`, `server_mod_attribute`), so the committed file stays one file and the test that compares it still holds. `tonic` and `tonic-prost` become optional dependencies of the feature `grpc`, which is off by default. `vyrds-server`, `vyrds-client` and the tests that need a service turn it on.

- Alternative: two generated files. Rejected: the generator writes one file per package, and splitting it by hand is one more thing to keep right.
- Alternative: a second crate for the services. Rejected: the service modules name the messages as `super::`, so they must sit in the same module.

### D4. The rack functions live in `vyrds-proto`

Both the referee host and the device core depend on `vyrds-proto`, and neither needs the other's crate.

- `vyrds_proto::view::without_rack(view: v1::GameView) -> v1::GameView`: the same view with `rack` empty. Every other field is untouched, `seat` included: the view does not say who watches, the host does.
- `vyrds_proto::view::holds_rack(view: &[u8]) -> Result<bool, UnreadableView>`: true when the encoded view carries at least one rack tile. Bytes that are no `GameView` are an error, so a caller that drops "true" must also drop the error.
- `vyrds_proto::Message` re-exports `prost::Message`, so a host encodes and decodes without naming `prost` itself.

### D5. A signed payload can be built with any signer

`vyrds_proto::signing::signed_payload(call, body, sign)` encodes the body, hands the bytes to sign to `sign`, and returns the `SignedPayload`. The proto crate still holds no key and checks no signature. The client's `requests` module uses it, and so can a host that holds the seat keys of a game itself, with whatever Ed25519 library it has.

The referee keeps checking every signature. A host that already knows who sent a move still signs for that seat with the key it made for it: the referee has one way in, and it is the tested one.

### D6. The preview has a message, `MovePreview`

```proto
message MovePreview {
  repeated ScoredWord words = 1;
  uint32 score = 2;
  bool words_checked = 3;
  MoveRefusal refusal = 4;
}
```

No call carries it. It is what the table hands to a screen across a host's bridge, as bytes. A refusal set means the move would be refused; then the other fields are empty.

### D7. The widget reads the bytes itself: `ByteGameBackend` on a `GameChannel`

```
GameChannel (the host implements it)        ByteGameBackend (in vyrds_ui)
  ruleset  : Ruleset bytes            ──►   RulesetView
  views    : stream of GameView bytes ──►   stream of GameSnapshot
  send     : Move bytes, move number  ◄──   place, exchange, pass, resign
             MoveRefusal bytes or none ──►  MoveResult
  preview  : Move bytes               ◄──   preview
             MovePreview bytes or none ──►  MovePreview
```

- The package holds a small reader and writer of the protobuf wire format and the layout of the six messages it needs (`GameView`, `Ruleset`, `MoveRefusal`, `MovePreview` in; `Move` out), in pure Dart. It gains no dependency.
- **Decoding needs no Rust.** The one thing that does is the preview: scoring a placement is the rules crate's work and checking a word needs the word list. So the smallest thing a host supplies beyond the channel is `preview`, and it may answer "none": the screen then lets the move be played and says the words were not checked.
- The host's side of `preview` is one call: `Table::preview_bytes`.
- `send` carries the move number of the snapshot the move was made on, so the host's request names the move it follows.
- Names: the backend takes an optional function from seat number and name bytes to a name. With none, every name is unknown and the screen shows "Player 2".
- A view that cannot be read is dropped and reported to an optional callback; the screen keeps the last good one. A view that shows less of the game than the one on screen (fewer moves) is dropped too.
- **Drift between Rust and Dart** is caught by fixture files: a Rust test in `crates/table/tests` writes each message as the Rust code encodes it into `flutter/vyrds_ui/test/fixtures/wire`, and fails when a committed file differs. The Dart tests decode those files and must encode each move to the same bytes.
- Alternative: Rust turns the view into JSON for Dart. Rejected: the host's bridge then needs a call per direction for every value, and Vyrds would keep a second format beside `vyrds.v1`.
- Alternative: the Dart `protobuf` package and generated code. Rejected: the package depends on the Flutter SDK alone.

### D8. A watcher is said by the host, not by the view

A view without a rack is what a host shows to someone who holds no seat. `ByteGameBackend(watching: true)` marks every snapshot as watched: `GameSnapshot.watching`. The screen then marks no seat as "You", shows a line in place of the rack and the buttons, and sends nothing. The default is false, and nothing changes for a seat.

### D9. Guards

| Guard | Where | Fails when |
|---|---|---|
| Sources name no I/O | `crates/referee/tests/purity.rs`, `crates/table/tests/purity.rs` | a source names tokio, tonic, the network, files, the clock |
| The tree is clean | `crates/referee/tests/dependencies.rs`, `crates/table/tests/dependencies.rs`, `crates/proto/tests/dependencies.rs` | `cargo tree` for the crate lists `tonic`, a TLS library, `rcgen`, `rusqlite` or `tokio` |
| The same, in CI | `.github/workflows/ci.yml`, beside the guard on `vyrds-rules` | as above |
| Dart stays pure | `flutter/vyrds_ui/test/dependencies_test.dart` (exists) | the package gains a dependency or a forbidden import |

The tree test runs `cargo tree --locked --offline -p <crate>` with all edges, so a dev-dependency counts too.

## Risks / Trade-offs

- **A hand-written wire reader in Dart** can drift from the proto files → the fixture files, written by Rust and read by Dart, fail on either side.
- **`Table::read` changes its last argument** → only the client and its tests call it; the bridge does not.
- **The feature `grpc` must be turned on by whoever needs the services** → the workspace's two users do; a missing feature is a compile error, not a silent change.
- **A host must sign for its seats** (D5) → one helper; the alternative is a second, untested way into the referee.
- **The public view keeps the `seat` of the view it was made from** → documented; the watcher flag comes from the host.

## Migration Plan

1. Merge. Nothing is deployed by this change.
2. The owner tags the merge commit; a host takes the crates and `flutter/vyrds_ui` from that one tag.
3. Rollback: revert the merge. No stored data and no wire message of a running game changes.

## Open Questions

None for this change. Whether a later change should let a host judge without seat keys is the owner's call.
