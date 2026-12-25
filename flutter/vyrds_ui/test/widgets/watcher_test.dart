import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/game_controller.dart';
import 'package:vyrds_ui/src/widgets/table_bar.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

void main() {
  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  testWidgets('a watcher sees a running game with no rack and no buttons', (
    tester,
  ) async {
    final backend = FakeBackend(
      snapshotOf(
        watching: true,
        rack: '',
        board: wordOnBoard('HELLO', 7, 5),
        bagCount: 81,
      ),
    );

    await pumpGame(tester, backend);

    expect(find.byKey(const Key('board')), findsOneWidget);
    expect(boardTile(7, 5), findsOneWidget);
    expect(textOf(tester, 'turn-line'), 'Asha’s turn');
    expect(textOf(tester, 'bag-count'), 'Bag 81');
    expect(textOf(tester, 'watching-message'), VyrdsStrings.watching);
    expect(find.byKey(const Key('rack')), findsNothing);
    for (final button in ['play', 'recall', 'exchange', 'pass', 'resign']) {
      expect(find.byKey(Key('$button-button')), findsNothing, reason: button);
    }
  });

  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  testWidgets('a watcher is nobody’s seat', (tester) async {
    final backend = FakeBackend(snapshotOf(watching: true, rack: ''));

    await pumpGame(tester, backend);

    final chips = tester.widgetList<SeatChip>(find.byType(SeatChip));
    expect([for (final chip in chips) chip.isYou], [false, false]);
    expect(find.text(VyrdsStrings.you), findsNothing);
    expect(find.text(VyrdsStrings.yourTurn), findsNothing);
  });

  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  test('a watcher cannot move', () async {
    final backend = FakeBackend(snapshotOf(watching: true));
    final controller = GameController(backend);
    addTearDown(controller.dispose);
    await pumpEventQueue();

    final placed = controller.place(controller.rack.first.id, 7, 7);
    await controller.pass();
    await controller.resign();
    await controller.exchange([controller.rack.first.id]);
    await controller.play();

    expect(controller.isWatching, isTrue);
    expect(placed, isFalse);
    expect([
      controller.canMove,
      controller.canPass,
      controller.canResign,
    ], everyElement(false));
    expect(backend.movesSent, 0);
    expect(backend.previewCalls, isEmpty);
  });

  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  testWidgets('a watcher sees the result', (tester) async {
    final backend = FakeBackend(
      snapshotOf(
        watching: true,
        rack: '',
        phase: GamePhase.ended,
        result: const GameOutcome(finalScores: [31, 12], winners: [0]),
      ),
    );

    await pumpGame(tester, backend);

    expect(find.byKey(const Key('result-panel')), findsOneWidget);
    expect(textOf(tester, 'result-headline'), 'Asha wins');
    expect(find.byKey(const Key('watching-message')), findsNothing);
  });

  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  test('a watched snapshot differs from a seat’s and is never its turn', () {
    final seat = snapshotOf();
    final watched = snapshotOf(watching: true);

    expect(seat.isMyTurn, isTrue);
    expect(watched.isMyTurn, isFalse);
    expect(seat.isOwnSeat(0), isTrue);
    expect(watched.isOwnSeat(0), isFalse);
    expect(watched, isNot(seat));
    expect(watched.hashCode, isNot(seat.hashCode));
    expect(watched.toString(), contains('watching: true'));
  });
}
