# Embedding Vyrds over a host's own channel

A host app can run a Vyrds game with no Vyrds server. Its own referee program judges the moves, and views and moves travel as bytes through a channel the host already has. The host reads none of the bytes: each is a message of the wire contract `vyrds.v1`.

```
host's device ──► Move bytes ──► host's channel ──► host's referee ──► vyrds-referee
host's device ◄── GameView bytes ◄── host's channel ◄── host's referee

on the device:  host's core (Rust) ── vyrds-table ── preview
                host's screen (Dart) ── vyrds_ui ByteGameBackend ── VyrdsGameScreen
```

## What to take

Take every piece from one tag of this repository.

| Piece | Where | Used by |
|---|---|---|
| `vyrds-referee` | `crates/referee` | the host's referee program |
| `vyrds-table` | `crates/table` | the host's device core |
| `vyrds-proto` | `crates/proto`, default features | both |
| `vyrds-lexicon`, `vyrds-rules` | `crates/lexicon`, `crates/rules` | both, through the crates above |
| `vyrds_ui` | `flutter/vyrds_ui` | the host's app |

None of the three crates at the top has `tonic`, a TLS library, `rcgen`, `rusqlite` or `tokio` in its tree. Tests and CI steps fail when one gains any of them. Do not turn on the feature `grpc` of `vyrds-proto`: it brings the gRPC client and server, which only `vyrds-server` and `vyrds-client` need.

## The referee program

The referee decides and does nothing else. The host stores, sends and draws the random bytes.

```rust
use vyrds_proto::signing::{Call, signed_payload};
use vyrds_proto::{Message, v1, view};
use vyrds_referee::{OpeningBytes, StoredGame, read_join, read_seat_request};
```

Before the first game, read the two data files. `vyrds_ruleset_file::load(path)` reads `data/classic.json` into a `Ruleset` (crate `vyrds-ruleset-file`, which adds `serde_json`). `vyrds_lexicon::WordList::from_bytes(&bytes)` reads `data/words/vyrds-words-1.vwl`; put it in a `vyrds_lexicon::Library` with `Library::add`. That `library` is passed to every call below, and `word_list.id()` is the `word_list_id` of a new game.

1. **Open.** Draw a game id (16 bytes), a join secret (32) and a seed (32). Call `vyrds_referee::open(players, 0, u64::MAX, &drawn, ruleset_hash, word_list_id)`. Store the returned record with the bytes of the game's `Ruleset` message (`vyrds_referee::ruleset_message`); `ruleset_hash` is `vyrds_referee::sha256` of those bytes. Together they are a `StoredGame`.
2. **Seat the players.** Make one Ed25519 key per seat and keep it. For each seat, build a `v1::JoinGameBody` and sign it: `signed_payload(Call::JoinGame, &body, |bytes| key.sign(bytes).to_bytes())`. Then `read_join(Some(&signed))` and `vyrds_referee::join(Some(stored), &library, &request)`.
3. **Judge a move.** The device sends the bytes of a `v1::Move`. Wrap it in a `v1::MakeMoveBody` with the game id, the seat and the move number, sign it for that seat with `Call::MakeMove`, then `read_seat_request` and `vyrds_referee::make_move(Some(stored), &library, &request)`.
4. **Use the decision.** `decision.change` is what to store: apply it with `Change::apply_to` and write it. `decision.answer.view` is the seat's new view, with its rack. `decision.answer.refusal`, when set, goes back to the sender alone; nothing changed.
5. **Show the others.** `vyrds_referee::view(Some(stored), &library, seat)` gives each seat its own view. `view::without_rack(a_view)` gives the table for everyone else.

Every answer is a `vyrds.v1` message; `Message::encode_to_vec` gives its bytes. A game is rebuilt from its record and ruleset bytes on every call, so a restart loses nothing.

The referee checks every signature. A host that already knows who sent a move still signs for that seat with the key it made for it.

## The device core

```rust
use vyrds_proto::view::holds_rack;
use vyrds_table::{Table, read_ruleset_bytes};
```

- `holds_rack(&view_bytes)` says whether encoded view bytes carry a rack. Drop a view that was meant for everyone when it is `Ok(true)` or an error.
- `read_ruleset_bytes(&ruleset_bytes)` and `Table::read_bytes(&view_bytes, &game_id, &ruleset, &names)` give a `Table`. `names` is a function from a seat's name bytes to a name; `&|_| None` knows none. `table.snapshot()` is the game as plain values.
- `table.preview_bytes(&move_bytes, words)` answers the widget's preview: the bytes of a `v1::MovePreview`. `words` is the word list the device holds, or `None`; without the game's list the words are not checked and the preview says so.

## The screen

The widget reads and writes the bytes itself, in pure Dart. The host implements one interface and its bridge passes bytes untouched.

```dart
import 'package:vyrds_ui/vyrds_ui.dart';

class MyChannel implements GameChannel {
  @override
  Future<Uint8List> get ruleset => core.vyrdsRuleset(gameId);

  @override
  Stream<Uint8List> get views => core.vyrdsViews(gameId);

  @override
  Future<Uint8List?> send(Uint8List move, int moveNumber) =>
      core.vyrdsSend(gameId, move, moveNumber);

  @override
  Future<Uint8List?> preview(Uint8List move) => core.vyrdsPreview(gameId, move);
}

VyrdsGameScreen(
  backend: ByteGameBackend(
    MyChannel(),
    nameOf: (seat, nameBytes) => memberNames[seat],
  ),
);
```

| Member | Bytes | Meaning |
|---|---|---|
| `ruleset` | `Ruleset` | the game's board and tiles |
| `views` | `GameView` | the newest view on listen, then every later one |
| `send` | `Move` out, `MoveRefusal` or nothing back | completes when the referee has answered |
| `preview` | `Move` out, `MovePreview` or nothing back | `Table::preview_bytes`; nothing means the host cannot preview |

- Decoding needs no Rust. Only `preview` does, because scoring a placement is the rules crate's work. A host that answers it with null still plays: the screen says the words will be checked when the move is played.
- `send` gets the move number of the view the move was made on. Put it in the request.
- For someone who holds no seat, give views without a rack and `ByteGameBackend(channel, watching: true)`. The screen shows the table and no rack, and sends nothing.
- A view that cannot be read is dropped and reported to `onUnreadable`. A view with fewer moves than the one on screen is dropped.

## What keeps the two sides in step

The Dart code holds its own reader of the wire format. A Rust test writes each message as the Rust code encodes it into `flutter/vyrds_ui/test/fixtures/wire`, and fails when a committed file differs; the Dart tests read those files and must encode each move to the same bytes. A change to a message that the widget reads fails one of the two until both agree.
