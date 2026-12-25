# vyrds_ui

The game widget of Vyrds, an English tile word game: the board, the rack, the table, and the moves of one seat in one game. Pure Dart and Flutter; it depends on the Flutter SDK and on nothing else.

The widget holds no game rules and no network code. It draws what a `GameBackend` gives it and sends that backend the moves the player makes. Opening a game, joining and inviting are the host app's own screens.

## The `GameBackend` contract

A host app implements one interface, usually over its bridge to the Vyrds client:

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

- One backend is one seat in one game.
- `snapshots` gives the current snapshot on listen and every later one. A snapshot is whole: the ruleset, the board, the seats, the rack, the bag count, the seat to move, the last move and the result. The screen redraws from each one.
- `preview` changes nothing. It answers with the score and the words, or with the refusal the move would get. `wordsChecked: false` means the words were not looked up; the screen then says they will be checked when the move is played.
- A move that is not accepted completes with a `MoveRefusal`, not with an error. A failed link is `MoveRefusalReason.linkFailed`. A future that does fail is shown as a refused move.
- The models (`GameSnapshot`, `RulesetView`, `SeatView`, `BoardTile`, `RackTile`, `TilePlacement`, `LastMove`, `GameOutcome`, `MovePreview`, `MoveResult`, `MoveRefusal` and their enums) are plain immutable classes with value equality. Rows and columns count from 0, top left first. A `RackTile` with a `letter` of null is a blank; a `SeatView` with a `name` of null is shown as "Player N".

## A backend on bytes

A host that already carries the game as bytes needs no mapping of its own. It implements `GameChannel` and gives the screen a `ByteGameBackend`:

```dart
abstract interface class GameChannel {
  Future<Uint8List> get ruleset;
  Stream<Uint8List> get views;
  Future<Uint8List?> send(Uint8List move, int moveNumber);
  Future<Uint8List?> preview(Uint8List move);
}

VyrdsGameScreen(backend: ByteGameBackend(channel, nameOf: nameOfSeat));
```

- Every run of bytes is a message of the wire contract `vyrds.v1`: `Ruleset` and `GameView` in, `Move` out, `MoveRefusal` and `MovePreview` back. The package reads and writes them itself (`lib/src/bytes`), with no dependency.
- `send` completes with null or no bytes when the move was accepted, and with the refusal's bytes when it was not. It gets the move number of the view the move was made on.
- `preview` is the one call that needs the host's Rust core (`Table::preview_bytes` of the crate `vyrds-table`). A host that answers null still plays; the screen then says the words will be checked when the move is played.
- `nameOf` reads a seat's name from the bytes its view carries. Without it every seat is "Player N".
- `ByteGameBackend(channel, watching: true)` is for someone who holds no seat: every snapshot has `watching` set, and the screen shows the table, no rack and no buttons.
- Bytes that cannot be read are dropped and reported to `onUnreadable`; the screen keeps what it shows.

The files in `test/fixtures/wire` are written by a Rust test from the Rust code's own encoding. The tests here read them, so the reader cannot drift from the contract unnoticed.

See `docs/embedding.md` at the repository root for the whole path.

## Using the screen

```dart
import 'package:vyrds_ui/vyrds_ui.dart';

Navigator.of(context).push(
  MaterialPageRoute<void>(
    builder: (context) => Scaffold(
      appBar: AppBar(title: const Text('Vyrds')),
      body: VyrdsGameScreen(backend: myBackend),
    ),
  ),
);
```

`VyrdsGameScreen({required GameBackend backend, VyrdsTheme theme = VyrdsTheme.standard})` is the one entry point. It needs a `Navigator` above it (any `MaterialApp` or `WidgetsApp` gives one) for its dialogs, and it is laid out for a phone held upright.

What the player can do:

- Drag a rack tile to an empty cell; it waits there with a bright edge. Drag a waiting tile to another empty cell or back to the rack, or tap it to take it back. A tile lands on the cell under the finger. A blank asks for its letter when it is dropped.
- While tiles wait, the line above the rack shows the score of the move, or the reason it would be refused.
- **Play** sends the waiting tiles, **Recall** takes them all back, **Shuffle** reorders the rack on screen only, **Exchange** opens a picker over the rack, **Pass** and **Resign** ask first.
- Play, Exchange and Pass work only on this seat's turn. Resign works for any seat while the game runs.

Every colour comes from `VyrdsTheme`; pass your own to change the look. Every text is in `lib/src/strings.dart` (`VyrdsStrings` and `describeRefusal`), in English.

## Widget keys

An integration test can drive the screen through these keys. Rows, columns, seats and places count from 0.

| Key | Widget |
|---|---|
| `Key('board')` | The board |
| `ValueKey('cell-<row>-<col>')` | One cell; drop a tile on its middle |
| `ValueKey('board-tile-<row>-<col>')` | A played tile |
| `ValueKey('waiting-tile-<row>-<col>')` | A tile that waits on a cell; drag it, or tap it to take it back |
| `Key('rack')` | The rack; drop a waiting tile anywhere on it to take it back |
| `ValueKey('rack-tile-<place>')` | The rack tile at a place of the rack on screen |
| `ValueKey('rack-gap-<place>')` | The empty place of a rack tile that waits on the board |
| `Key('tile-letter')`, `Key('tile-points')` | The two `Text`s inside a tile; a blank has no points |
| `ValueKey('seat-<index>')` | One seat of the table bar: name, score, to move |
| `Key('turn-line')` | A `Text`: whose turn it is |
| `Key('bag-count')` | A `Text`: the number of tiles in the bag |
| `Key('preview-line')` | A `Text`: the score of the waiting move, or the reason for a refusal |
| `Key('play-button')`, `Key('recall-button')`, `Key('shuffle-button')` | The first row of buttons |
| `Key('exchange-button')`, `Key('pass-button')`, `Key('resign-button')` | The second row of buttons |
| `Key('confirm-button')`, `Key('cancel-button')` | The two buttons of any dialog; the blank's dialog has only the second |
| `ValueKey('blank-letter-<LETTER>')` | A letter in the blank's dialog, such as `blank-letter-E` |
| `ValueKey('exchange-tile-<place>')` | A rack tile in the exchange picker; tap to pick or unpick |
| `Key('waiting-message')` | A `Text`, shown while the game waits for players |
| `Key('watching-message')` | A `Text`, shown in place of the rack and the buttons to someone who holds no seat |
| `Key('loading-message')` | A `Text`, shown until the first snapshot comes |
| `Key('result-panel')` | The result of an ended game |
| `Key('result-headline')` | A `Text`: the winner, or the shared win |
| `ValueKey('final-score-<seat>')` | One seat's name and final score |

A place in the rack is fixed while a tile is away: after `rack-tile-0` is dragged to the board, the next tile is still `rack-tile-1`, and place 0 shows `rack-gap-0` until the tile comes back. Shuffle and a new snapshot can change the places.

The buttons exist only while the game runs. A button that cannot be used is still there and is disabled.

## Tests

```sh
flutter analyze
flutter test
```

The tests run on a fake backend (`test/support/fake_backend.dart`), a fake channel (`test/support/fake_channel.dart`), a copy of the classic ruleset (`test/support/fixtures.dart`) and the wire fixtures (`test/fixtures/wire`); they read no file outside this folder. Each test names the requirement of the `game-widget` spec it covers in a `// spec: game-widget/<title-slug>` line above it.
