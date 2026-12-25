## Context

`vyrds.v1` and the server exist. A seat is a public key and every seat request is a signed payload. The plan fixes these points for this layer:

- A root secret lives only on the player's devices. Each game gets its own key, worked out from the root secret and the game id (O8). The server has no account.
- Names are encrypted between the players under a key from the invite.
- The widget talks to an abstract `GameBackend` and holds no Rust. Each host app supplies a backend through its own bridge. The chat app's bridge is not this repository's work.
- The example app is a real, tiny app with no chat-app code.
- Vyrds has its own colours, tile look and wording: not the classic four bonus colours, no centre star, no cream wooden-look tiles, neutral names for the bonus cells.

## Goals / Non-Goals

**Goals:**

- One Rust client that any app can put behind its own bridge.
- One widget package that any app can show, with nothing to change in it per host.
- A game played to its end in the example app against a local server.

**Non-Goals:**

- Where the root secret is kept. The client takes it as a value; the example app keeps it in memory.
- Linking two apps, "Add a device", the game list across devices.
- Push alerts. The client can register a knock handle; nothing here produces one.
- A computer opponent, hints, a move finder.
- Tablet and desktop layouts, landscape, accessibility beyond labels, translations.

## Decisions

### D1. The seat key is HKDF of the root secret and the game id

```
seat seed = HKDF-SHA256(key = root secret, salt = none, info = "vyrds seat key v1" || game id), 32 bytes
seat key  = the Ed25519 key with that seed
```

- The same root secret and game id always give the same key, so any device with the root secret can go on with a game.
- Two games give keys with no relation anyone can compute without the root secret.
- The formula is frozen by a test with fixed inputs: changing it would lock every player out of their running games.
- A root secret is 32 random bytes. The client makes one on request and never sends it; a test searches every request of a whole game for it.
- Consequence: one root secret holds at most one seat in a game. Two people on one device need two root secrets, which is what the example app's two profiles are.

### D2. An invite is the game id, the join secret and a name key

`Invite { game id (16), join secret (32), name key (32) }`, written as `vyrds1.` followed by the 80 bytes in URL-safe base64 without padding.

- The join secret comes from the server. The name key is made by the client that opened the game and never reaches the server.
- The server address is not in the invite: it is a setting of the app.
- Alternative: derive the name key from the join secret. Rejected: the server sees the join secret when a seat joins, so it could then read the names.

### D3. Names: XChaCha20-Poly1305, padded to one size

- The name is UTF-8, at most 48 bytes. It is written as one length byte, the name, and zero bytes up to 49 bytes, then encrypted with XChaCha20-Poly1305 under the name key with a random 24-byte nonce and the game id as associated data.
- The wire form is the nonce followed by the ciphertext: 24 + 49 + 16 = 89 bytes for every name, so the size says nothing.
- A name that does not decrypt (wrong key, changed bytes, another game) is shown as unknown, never as an error that stops the game.

### D4. The client is a pure core and a thin transport

By domain:

- `keys`: the root secret and the seat key (D1).
- `invite`: D2.
- `names`: D3.
- `table`: the game as the seat last saw it, and the preview (D5).
- `requests`: building and signing each body.
- `transport`: the tonic channel over TLS and the calls. The only module that does I/O.
- `session`: one seat in one game: ties the others together behind `join`, `sync`, `watch`, `place`, `exchange`, `pass`, `resign`, `set_knock_handle`.

A purity test scans every module but `transport` and `session`.

- TLS trusts exactly the certificate the app gives it (a PEM), as the chat app pins its server. No system roots.
- A call that fails for the link (no route, a broken stream) is an error of its own kind, separate from a refusal by the referee.

### D5. A move is previewed before it is sent

The session keeps the board, the ruleset and the rack from the last view. `preview(placements)` runs the rules crate's `evaluate` on them, with the pinned word list when the client holds it.

- With the list: the preview gives the words, the score, or the same refusal the server would give.
- Without the list: every word is taken as allowed; the preview gives the score and says that the words were not checked. A phone that skipped the download still plays, and the server judges.
- It also checks that the tiles are in the rack.
- `place` previews first. A placement the preview refuses is not sent: the refusal is returned at once in the shape of a server refusal. The server still judges everything that is sent.
- `fetch_word_list` asks the server for the list the view pins and loads it against that pin; bytes with another identity are refused.

### D6. `GameBackend` is the widget's only door

```dart
abstract interface class GameBackend {
  Stream<GameSnapshot> get snapshots;
  Future<MovePreview> preview(List<TilePlacement> placements);
  Future<MoveResult> place(List<TilePlacement> placements);
  Future<MoveResult> exchange(List<RackTile> tiles);
  Future<MoveResult> pass();
  Future<MoveResult> resign();
}
```

- One backend is one seat in one game. Opening, joining and inviting are the host app's screens, not the widget's.
- `snapshots` gives the current snapshot on listen and every later one. A snapshot is whole: the ruleset, the board, the seats with their names already decrypted (or unknown), the scores, the rack, the bag count, the seat to move, the last move, the result.
- The models are plain immutable Dart classes written by hand. No code generation, no package beyond the Flutter SDK.
- A test reads `pubspec.yaml` and every import under `lib/`: only `dart:`, `package:flutter/` and the package itself are allowed.

### D7. Drag and drop, with tiles that wait on the board

- A rack tile is dragged to an empty cell and waits there, marked as not yet played. It can be dragged to another empty cell or back to the rack. A tap on a waiting tile also returns it.
- A blank asks for its letter when it is dropped.
- While tiles wait, the screen shows the preview: the score, or the reason in words.
- `Play` sends the waiting tiles. An accepted move clears them; a refused move leaves them and shows the reason.
- `Recall` returns all waiting tiles. `Shuffle` reorders the rack on screen only.
- `Exchange` opens a picker over the rack; `Pass` and `Resign` ask before they send.
- Nothing can be dragged when it is not the seat's turn or the game is over.
- Built on Flutter's own `Draggable` and `DragTarget`.

### D8. Vyrds's look

One `VyrdsTheme` holds every colour; widgets read no colour from anywhere else.

| Thing | Look |
|---|---|
| Board | Deep ink green cells on a darker ground |
| Letter multiplier ×2, ×3 | Light and strong teal-green |
| Word multiplier ×2, ×3 | Amber and deep violet |
| Centre cell | A plain ring, no star |
| Tile | Graphite face, pale letter, the points at the top right; a blank shows its letter in outline and no points |
| Waiting tile | The same tile with a bright edge |

- Bonus cells are labelled `2×L`, `3×L`, `2×W`, `3×W`. The words on screen are "letter multiplier", "word multiplier" and "all-tiles bonus".
- A test checks the theme: no bonus colour has a hue in the red-to-pink range or the blue range, the tile face is not a light yellow-brown, and no string under `lib/` holds a phrase the wording rule forbids.

### D9. The bridge is glue for the example app

`crates/bridge` exposes `vyrds-client` to Dart with `flutter_rust_bridge` 2.12.0. Its functions only pass values through: open a game, read an invite, join, and one handle per seat with the calls of `GameBackend` and a stream of snapshots.

- It is the one crate with `unsafe` code allowed, because the generated glue needs it; it sets its own lint table for that.
- The Rust side of the generated code is committed in the crate, the Dart side in `example/lib/src/rust/`. `flutter_rust_bridge_codegen generate` rewrites both; the settings are in `example/flutter_rust_bridge.yaml`.
- The example builds the Rust library with the `rust_builder` plugin folder that `flutter_rust_bridge` sets up (Cargokit), pointed at `crates/bridge`.
- The chat app does not use this crate. It wraps `vyrds-client` in its own bridge.

### D10. The example app

Three screens: settings, a lobby, and the game screen from `vyrds_ui`.

- **Settings:** the server's address and its certificate (PEM). Both can be given at build time with `--dart-define` for a scripted run. No address is built in.
- **Two profiles:** "Player 1" and "Player 2", each with its own root secret made at start and kept in memory. So two people can sit at one phone, and one simulator can show a whole game.
- **Lobby:** open a game (shows the invite text to copy), join with an invite text, and switch profile.
- `BridgeBackend` implements `GameBackend` over one bridge seat handle and maps the bridge's values to the widget's models.

### D11. Tests and what is run

- `crates/client`: fast tests for every rule of the pure modules; one full-path test that starts a server in a temporary folder and has two clients finish a game.
- `flutter/vyrds_ui`: widget tests on a fake backend for every requirement of the widget.
- The example app: one integration test, run on an iOS simulator against a local server: two profiles open and join a game, a word is placed by drag and drop, and the game is played to its end. It is run by hand for this change and is not part of CI, which has no simulator and no server.
- CI gains a Flutter job: `flutter analyze` and `flutter test` for the package and the example app.

### D12. Decided while building

- **`seat_key` returns a result.** HKDF's expand step is fallible in its type; the error cannot happen for 32 bytes. Frozen value: root `00..1f` and game id `a0..af` give the public key `b317a2e9…54edc3c2`, checked against a second implementation.
- **The refusal table lives in `vyrds-proto`**, so the client's preview and the server's referee answer in one shape.
- **The preview sits on `Table`**, which holds the last view and a board validated once; `Session::preview` is what a bridge calls.
- **A late view is dropped.** A view with fewer moves, or the same moves and fewer seats taken, than the one held is not adopted.
- **Link timings:** connect 10 s, a call 20 s, keep-alive 30 s / 10 s. An address that is not `https://` is refused before anything is sent.
- **The client does not log.** The root secret is wiped from memory when dropped (`zeroize`).
- **The bridge denies `unsafe` too**, and lifts it for the generated module alone. Its lint table is a copy of the workspace's, because a crate that inherits the table cannot change one lint.
- **The builder package is named `vyrds_bridge`:** on iOS the bindings open a framework named after the pod.
- **Cargokit is patched in two places,** both noted in `rust_builder/README.md`: a hyphen in the crate's package name, and the `exec` call that Gradle 9 removed.
- **A watch that ends is started again** by `BridgeBackend` after two seconds; a failed call becomes a refusal with the reason `linkFailed`.
- **The example's screens talk to a small Dart interface over the bridge,** so `flutter test` runs with no native library.
- **In the integration test, a seat with no word exchanges four tiles** when the bag allows it, so two poor racks cannot end the game before a word is placed.
- **iOS 15 is the example's lowest target;** Android gets `minSdk` 24, `compileSdk` 36 and the `INTERNET` permission.
- **The widget package's test no longer forbids an `example` folder.** It checks that nothing under `lib/` names the example app or the bridge.

### D13. What was run for this change

- **iOS simulator (iOS 26.5):** the integration test passed against a local server on loopback: two profiles, one word placed by drag and drop, passes to the end, final scores and the winner shown. The app was also opened by hand and the board looked at.
- **Android:** `flutter build apk --debug` succeeded, with the Rust library for three architectures inside. The app was not started on an emulator or a device.
- **Not run:** a physical iPhone; `flutter build ios --simulator` without a device id, which stops at a check of the Flutter framework with this Xcode.

## Risks / Trade-offs

- **[The root secret in memory is lost when the example app closes]** → accepted for an example; a host app keeps it in its key store.
- **[Two bridge runtimes in one app are unproven]** → not needed: each host has one bridge.
- **[The generated bindings can go stale]** → one command regenerates them; the check is by hand, because CI would have to install the generator.
- **[A preview without the word list accepts any word]** → it says so, and the server refuses a bad word.
- **[Cargokit builds add minutes to a first app build]** → accepted; it is the generator's standard path.
- **[The Android build was not run on this machine if its licences are not accepted]** → the report of this change says plainly what was run.

## Open Questions

None that block. For the owner later: where a host app keeps the root secret, and how it reaches a user's other devices (plan, open question 2).

Decided here unless the owner says no: HKDF-SHA256 for the seat key (D1); the name key is its own secret in the invite (D2); names padded to 48 bytes (D3); a refused preview is not sent (D5); the colours of D8.
