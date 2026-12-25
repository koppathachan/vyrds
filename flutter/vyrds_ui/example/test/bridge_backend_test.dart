import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';
import 'package:vyrds_ui_example/src/bridge/bridge_backend.dart';
import 'package:vyrds_ui_example/src/bridge/mapping.dart';
import 'package:vyrds_ui_example/src/rust/api/values.dart' as wire;

import 'support/fake_bridge.dart';
import 'support/wire.dart';

/// How long a test backend waits before it follows a seat again.
const Duration _soon = Duration(milliseconds: 10);

/// Longer than [_soon] by a wide margin.
const Duration _later = Duration(milliseconds: 150);

void main() {
  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a listener gets the present game first, then every change', () async {
    final seat = FakeSeat(wireSnapshot());
    final backend = BridgeBackend(seat);
    addTearDown(backend.dispose);
    final seen = <GameSnapshot>[];
    final subscription = backend.snapshots.listen(seen.add);
    addTearDown(subscription.cancel);
    await pumpEventQueue();

    expect(seen, [snapshotFromBridge(wireSnapshot())]);

    final later = wireSnapshot(toMove: 1, moveNumber: 1);
    seat.send(later);
    await pumpEventQueue();

    expect(seen, hasLength(2));
    expect(seen.last, snapshotFromBridge(later));
    expect(backend.current, seen.last);

    final late = <GameSnapshot>[];
    final second = backend.snapshots.listen(late.add);
    addTearDown(second.cancel);
    await pumpEventQueue();
    expect(late, [snapshotFromBridge(later)]);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('each move goes to the seat and its answer comes back', () async {
    final seat = FakeSeat(wireSnapshot());
    final backend = BridgeBackend(seat);
    addTearDown(backend.dispose);
    const tile = TilePlacement(row: 7, col: 7, letter: 'C');

    final preview = await backend.preview(const [tile]);
    expect(preview.score, 5);
    expect(preview.words, const [PreviewWord(word: 'CAT', score: 5)]);

    expect((await backend.place(const [tile])).accepted, isTrue);
    expect(seat.placed.single, const [
      wire.Placement(row: 7, col: 7, letter: 'C', isBlank: false),
    ]);
    expect((await backend.exchange(const [RackTile()])).accepted, isTrue);
    expect(seat.exchanged.single, const [wire.RackTile()]);
    expect((await backend.pass()).accepted, isTrue);
    expect((await backend.resign()).accepted, isTrue);
    expect(seat.calls, ['preview', 'place', 'exchange', 'pass', 'resign']);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test(
    'the game after a move is shown without waiting for the watch',
    () async {
      final seat = FakeSeat(wireSnapshot());
      final backend = BridgeBackend(seat);
      addTearDown(backend.dispose);
      await pumpEventQueue();

      seat.current = wireSnapshot(toMove: 1, moveNumber: 1);
      await backend.pass();

      expect(backend.current.moveNumber, 1);
      expect(backend.current.toMove, 1);
    },
  );

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a refused move completes with the refusal', () async {
    final seat = FakeSeat(wireSnapshot())
      ..refusal = const wire.Refusal(
        reason: wire.RefusalReason.notAWord,
        word: 'CAX',
        detail: 'CAX is not a word',
      );
    final backend = BridgeBackend(seat);
    addTearDown(backend.dispose);

    final result = await backend.place(const [
      TilePlacement(row: 7, col: 7, letter: 'C'),
    ]);

    expect(result.accepted, isFalse);
    expect(result.refusal?.reason, MoveRefusalReason.notAWord);
    expect(result.refusal?.word, 'CAX');
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test(
    'a failed call is a refusal for a failed link, never an error',
    () async {
      final seat = FakeSeat(wireSnapshot())..failure = linkDown;
      final backend = BridgeBackend(seat);
      addTearDown(backend.dispose);

      final answers = [
        await backend.place(const []),
        await backend.exchange(const []),
        await backend.pass(),
        await backend.resign(),
      ];
      for (final answer in answers) {
        expect(answer.refusal?.reason, MoveRefusalReason.linkFailed);
      }
      final preview = await backend.preview(const []);
      expect(preview.refusal?.reason, MoveRefusalReason.linkFailed);
      expect(preview.score, isNull);
    },
  );

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('when the watch ends in a running game it is started again', () async {
    final seat = FakeSeat(wireSnapshot());
    final backend = BridgeBackend(seat, retryDelay: _soon);
    addTearDown(backend.dispose);
    await pumpEventQueue();
    expect(seat.watches, 1);

    await seat.endWatch();
    await Future<void>.delayed(_later);
    expect(seat.watches, 2);

    seat.send(wireSnapshot(toMove: 1, moveNumber: 1));
    await pumpEventQueue();
    expect(backend.current.moveNumber, 1);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('when the watch ends with the game it is not started again', () async {
    final seat = FakeSeat(wireSnapshot());
    final backend = BridgeBackend(seat, retryDelay: _soon);
    addTearDown(backend.dispose);
    await pumpEventQueue();

    seat.send(
      wireSnapshot(
        phase: wire.Phase.ended,
        moveNumber: 4,
        result: wireResult(finalScores: [0, 0], winners: [0, 1]),
      ),
    );
    await pumpEventQueue();
    await seat.endWatch();
    await Future<void>.delayed(_later);

    expect(seat.watches, 1);
    expect(backend.current.phase, GamePhase.ended);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a disposed backend follows the seat no more', () async {
    final seat = FakeSeat(wireSnapshot());
    final backend = BridgeBackend(seat, retryDelay: _soon);
    await pumpEventQueue();

    backend.dispose();
    await seat.endWatch();
    await Future<void>.delayed(_later);

    expect(seat.watches, 1);
  });
}
