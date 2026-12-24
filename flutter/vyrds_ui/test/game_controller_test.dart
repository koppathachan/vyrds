import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/game_controller.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import 'support/fake_backend.dart';
import 'support/fixtures.dart';

const MoveRefusal _notAWord = MoveRefusal(
  reason: MoveRefusalReason.notAWord,
  word: 'QZX',
);

void main() {
  late FakeBackend backend;
  late GameController controller;

  Future<void> start(GameSnapshot snapshot) async {
    backend = FakeBackend(snapshot);
    controller = GameController(
      backend,
      random: Random(7),
      previewDelay: Duration.zero,
    );
    addTearDown(controller.dispose);
    await pumpEventQueue();
  }

  int idOf(String? letter) => controller.rack
      .firstWhere(
        (held) => held.tile.letter == letter && !controller.isWaiting(held.id),
      )
      .id;

  String shown() => [
    for (final held in controller.rack)
      if (!controller.isWaiting(held.id)) held.tile.letter ?? '?',
  ].join();

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  test('the controller takes its first snapshot from the backend', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    expect(controller.snapshot, backend.current);
    expect(shown(), 'HELLO?Q');
    expect(controller.canMove, isTrue);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a rack tile put on an empty cell waits there', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    expect(controller.place(idOf('H'), 7, 7), isTrue);

    expect(controller.waitingAt(7, 7)?.letter, 'H');
    expect(controller.tilesInRack, 6);
    expect(shown(), 'ELLO?Q');
    expect(controller.placements, const [
      TilePlacement(row: 7, col: 7, letter: 'H'),
    ]);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a waiting tile moves to another empty cell', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final h = idOf('H');
    controller.place(h, 7, 7);

    expect(controller.place(h, 8, 7), isTrue);

    expect(controller.waitingAt(7, 7), isNull);
    expect(controller.waitingAt(8, 7)?.id, h);
    expect(controller.waiting, hasLength(1));
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a waiting tile goes back to its own place in the rack', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final e = idOf('E');
    controller.place(e, 7, 7);

    expect(controller.returnToRack(e), isTrue);

    expect(controller.hasWaiting, isFalse);
    expect(shown(), 'HELLO?Q');
    expect(controller.returnToRack(e), isFalse);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a cell with a played tile takes no tile', () async {
    await start(snapshotOf(board: wordOnBoard('CAT', 7, 6), rack: 'HELLO?Q'));

    expect(controller.canDropOn(idOf('H'), 7, 7), isFalse);
    expect(controller.place(idOf('H'), 7, 7), isFalse);
    expect(controller.hasWaiting, isFalse);
    expect(shown(), 'HELLO?Q');
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a cell with a waiting tile takes no other tile', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final h = idOf('H');
    final e = idOf('E');
    controller.place(h, 7, 7);

    expect(controller.place(e, 7, 7), isFalse);
    expect(controller.place(h, 7, 7), isFalse);

    expect(controller.waitingAt(7, 7)?.id, h);
    expect(controller.isWaiting(e), isFalse);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a cell off the board takes no tile', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    expect(controller.place(idOf('H'), 15, 0), isFalse);
    expect(controller.place(idOf('H'), 0, -1), isFalse);
    expect(controller.hasWaiting, isFalse);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('a blank needs a letter of the ruleset and keeps it', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final blank = idOf(null);

    expect(controller.needsLetter(blank), isTrue);
    expect(controller.needsLetter(idOf('H')), isFalse);
    expect(controller.place(blank, 7, 7), isFalse);
    expect(controller.place(blank, 7, 7, letter: 'é'), isFalse);
    expect(controller.place(blank, 7, 7, letter: 'E'), isTrue);
    expect(controller.needsLetter(blank), isFalse);
    expect(controller.place(blank, 7, 8), isTrue);

    expect(controller.placements, const [
      TilePlacement(row: 7, col: 8, letter: 'E', isBlank: true),
    ]);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('no tile can be placed when another seat is to move', () async {
    await start(snapshotOf(toMove: 1));

    expect(controller.canMove, isFalse);
    expect(controller.canDropOn(idOf('H'), 7, 7), isFalse);
    expect(controller.place(idOf('H'), 7, 7), isFalse);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('no tile can be placed in a waiting or an ended game', () async {
    await start(snapshotOf(phase: GamePhase.waiting));
    expect(controller.place(idOf('H'), 7, 7), isFalse);

    backend.send(snapshotOf(phase: GamePhase.ended));
    await pumpEventQueue();
    expect(controller.place(idOf('H'), 7, 7), isFalse);
    expect(controller.canResign, isFalse);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('the placements are given top row first, then left to right', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    controller.place(idOf('O'), 7, 9);
    controller.place(idOf('H'), 7, 7);
    controller.place(idOf('E'), 6, 8);

    expect(controller.placements, const [
      TilePlacement(row: 6, col: 8, letter: 'E'),
      TilePlacement(row: 7, col: 7, letter: 'H'),
      TilePlacement(row: 7, col: 9, letter: 'O'),
    ]);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('quick changes ask for one preview, of the tiles as they are', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async => const MovePreview(score: 5);

    controller.place(idOf('H'), 7, 7);
    controller.place(idOf('E'), 7, 8);
    expect(controller.previewPending, isTrue);
    expect(controller.canPlay, isFalse);
    await pumpEventQueue();

    expect(backend.previewCalls, hasLength(1));
    expect(backend.previewCalls.single, controller.placements);
    expect(controller.previewPending, isFalse);
    expect(controller.preview?.score, 5);
    expect(controller.canPlay, isTrue);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('an answer to an older preview is ignored', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final answers = <Completer<MovePreview>>[];
    backend.onPreview = (placements) {
      answers.add(Completer());
      return answers.last.future;
    };

    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();
    controller.place(idOf('E'), 7, 8);
    await pumpEventQueue();
    expect(answers, hasLength(2));

    answers[0].complete(const MovePreview(score: 4));
    await pumpEventQueue();
    expect(controller.preview, isNull);
    expect(controller.previewPending, isTrue);

    answers[1].complete(const MovePreview(score: 5));
    await pumpEventQueue();
    expect(controller.preview?.score, 5);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a refused preview keeps the move from being sent', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async =>
        const MovePreview(refusal: _notAWord);
    controller.place(idOf('Q'), 7, 7);
    await pumpEventQueue();

    expect(controller.canPlay, isFalse);
    await controller.play();
    expect(backend.placeCalls, isEmpty);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a preview that fails leaves the move playable', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async => throw Exception('no preview');
    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();

    expect(controller.preview, isNull);
    expect(controller.previewPending, isFalse);
    expect(controller.canPlay, isTrue);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('an accepted move clears the waiting tiles', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    controller.place(idOf('H'), 7, 7);
    controller.place(idOf('E'), 7, 8);
    await pumpEventQueue();
    final sent = controller.placements;

    await controller.play();

    expect(backend.placeCalls.single, sent);
    expect(controller.hasWaiting, isFalse);
    expect(controller.refusal, isNull);
    expect(shown(), 'LLO?Q');
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a refused move keeps the waiting tiles and gives the reason', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    backend.placeResult = const MoveResult(refusal: _notAWord);
    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();

    await controller.play();

    expect(controller.waitingAt(7, 7)?.letter, 'H');
    expect(controller.refusal, _notAWord);
    expect(controller.busy, isFalse);

    controller.place(idOf('E'), 7, 8);
    expect(controller.refusal, isNull);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a move that fails on the way is shown as refused', () async {
    backend = _FailingBackend(snapshotOf(rack: 'HELLO?Q'));
    controller = GameController(backend, previewDelay: Duration.zero);
    addTearDown(controller.dispose);
    await pumpEventQueue();
    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();

    await controller.play();

    expect(controller.refusal?.reason, MoveRefusalReason.unknown);
    expect(controller.hasWaiting, isTrue);
    expect(controller.busy, isFalse);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('recall takes every waiting tile back', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    controller.place(idOf('H'), 7, 7);
    controller.place(idOf('E'), 7, 8);
    controller.place(idOf('L'), 7, 9);
    expect(controller.canRecall, isTrue);

    controller.recall();

    expect(controller.hasWaiting, isFalse);
    expect(controller.canRecall, isFalse);
    expect(shown(), 'HELLO?Q');
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('shuffle changes the order on screen and tells no one', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final before = shown();

    controller.shuffle();

    expect(shown(), isNot(before));
    expect(shown().split('')..sort(), before.split('')..sort());
    expect(backend.movesSent, 0);
    expect(backend.previewCalls, isEmpty);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('shuffle always changes the order of the tiles shown', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    for (final letter in ['L', 'L', 'O', null, 'Q']) {
      controller.place(idOf(letter), 7, controller.waiting.length, letter: 'A');
    }
    expect(shown(), 'HE');

    for (var round = 0; round < 20; round++) {
      final before = shown();
      controller.shuffle();
      expect(shown(), isNot(before));
    }
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  test('an exchange sends the chosen rack tiles', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    await controller.exchange([idOf('Q'), idOf(null)]);

    expect(backend.exchangeCalls.single, const [
      RackTile(),
      RackTile(letter: 'Q'),
    ]);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  test('an exchange of no tiles sends nothing', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    await controller.exchange(const []);

    expect(backend.movesSent, 0);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  test('a refused exchange gives the reason', () async {
    await start(snapshotOf(rack: 'HELLO?Q', bagCount: 3));
    backend.exchangeResult = const MoveResult(
      refusal: MoveRefusal(reason: MoveRefusalReason.bagTooLow),
    );

    await controller.exchange([idOf('Q')]);

    expect(controller.refusal?.reason, MoveRefusalReason.bagTooLow);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  test('a pass is sent only by the seat to move', () async {
    await start(snapshotOf(toMove: 1));
    await controller.pass();
    expect(backend.passCalls, 0);

    backend.send(snapshotOf(toMove: 0, moveNumber: 1));
    await pumpEventQueue();
    controller.place(idOf('H'), 7, 7);
    await controller.pass();

    expect(backend.passCalls, 1);
    expect(controller.hasWaiting, isFalse);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  test('a seat that is not to move can resign a running game', () async {
    await start(snapshotOf(toMove: 1));

    expect(controller.canResign, isTrue);
    await controller.resign();

    expect(backend.resignCalls, 1);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('a new snapshot keeps the waiting tiles that still fit', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    final h = idOf('H');
    final e = idOf('E');
    final q = idOf('Q');
    controller.place(h, 7, 7);
    controller.place(e, 7, 8);
    controller.place(q, 0, 0);

    backend.send(
      snapshotOf(
        board: const [BoardTile(row: 7, col: 8, letter: 'A')],
        rack: 'HELLO?Z',
        moveNumber: 1,
      ),
    );
    await pumpEventQueue();

    expect(controller.waiting.map((tile) => tile.id), [h]);
    expect(controller.isWaiting(e), isFalse);
    expect(shown(), 'ELLO?Z');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('new tiles take the places of the tiles that left', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));

    backend.send(snapshotOf(rack: 'XLLO?QY', moveNumber: 1));
    await pumpEventQueue();

    expect(shown(), 'XYLLO?Q');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('waiting tiles go back when the turn passes to another seat', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    controller.place(idOf('H'), 7, 7);

    backend.send(snapshotOf(rack: 'HELLO?Q', toMove: 1, moveNumber: 1));
    await pumpEventQueue();

    expect(controller.hasWaiting, isFalse);
    expect(shown(), 'HELLO?Q');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('the played move arriving before its answer loses no tile', () async {
    final answer = Completer<MoveResult>();
    final slow = _SlowPlaceBackend(snapshotOf(rack: 'HELLO?Q'), answer.future);
    controller = GameController(slow, previewDelay: Duration.zero);
    addTearDown(controller.dispose);
    await pumpEventQueue();
    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();

    final played = controller.play();
    await pumpEventQueue();
    expect(controller.busy, isTrue);
    slow.send(
      snapshotOf(
        board: const [BoardTile(row: 7, col: 7, letter: 'H')],
        rack: 'ELLO?QH',
        toMove: 1,
        moveNumber: 1,
      ),
    );
    await pumpEventQueue();
    answer.complete(const MoveResult());
    await played;

    expect(controller.hasWaiting, isFalse);
    expect(shown(), 'HELLO?Q');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('a snapshot equal to the last one changes nothing', () async {
    await start(snapshotOf(rack: 'HELLO?Q'));
    backend.placeResult = const MoveResult(refusal: _notAWord);
    controller.place(idOf('H'), 7, 7);
    await pumpEventQueue();
    await controller.play();
    var notified = 0;
    controller.addListener(() => notified++);

    backend.send(snapshotOf(rack: 'HELLO?Q'));
    await pumpEventQueue();

    expect(notified, 0);
    expect(controller.refusal, _notAWord);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('the tiles of the last placing move are known', () async {
    await start(
      snapshotOf(
        board: wordOnBoard('CAT', 7, 6),
        lastMove: const LastMove(
          seat: 1,
          kind: MoveKind.place,
          placements: [
            TilePlacement(row: 7, col: 6, letter: 'C'),
            TilePlacement(row: 7, col: 7, letter: 'A'),
            TilePlacement(row: 7, col: 8, letter: 'T'),
          ],
          score: 10,
        ),
      ),
    );

    expect(controller.isLastMoveCell(7, 7), isTrue);
    expect(controller.isLastMoveCell(8, 7), isFalse);
    expect(controller.playedAt(7, 8)?.letter, 'T');
  });
}

class _FailingBackend extends FakeBackend {
  _FailingBackend(super.current);

  @override
  Future<MoveResult> place(List<TilePlacement> placements) async =>
      throw Exception('the link broke');
}

class _SlowPlaceBackend extends FakeBackend {
  _SlowPlaceBackend(super.current, this.answer);

  final Future<MoveResult> answer;

  @override
  Future<MoveResult> place(List<TilePlacement> placements) => answer;
}
