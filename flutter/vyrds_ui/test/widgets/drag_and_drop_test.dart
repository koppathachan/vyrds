import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

void main() {
  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a tile dragged to the centre cell waits there', (tester) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));

    await dragTile(tester, rackTile(0), cell(7, 7));

    final face = faceIn(tester, waitingTile(7, 7));
    expect(face.letter, 'H');
    expect(face.points, 4);
    expect(face.waiting, isTrue);
    expect(rackTiles, findsNWidgets(6));
    expect(rackTile(0), findsNothing);
    expect(rackLetters(tester), ['E', 'L', 'L', 'O', '?', 'Q']);
    expect(waitingTiles, findsOneWidget);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a waiting tile dragged back to the rack is in the rack again', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(0), cell(7, 7));

    await dragTile(tester, waitingTile(7, 7), find.byKey(const Key('rack')));

    expect(waitingTiles, findsNothing);
    expect(rackTiles, findsNWidgets(7));
    expect(rackLetters(tester), ['H', 'E', 'L', 'L', 'O', '?', 'Q']);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a waiting tile can be dragged to another empty cell', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(0), cell(7, 7));

    await dragTile(tester, waitingTile(7, 7), cell(9, 4));

    expect(waitingTile(7, 7), findsNothing);
    expect(faceIn(tester, waitingTile(9, 4)).letter, 'H');
    expect(rackTiles, findsNWidgets(6));
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a tap on a waiting tile returns it to the rack', (tester) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(1), cell(7, 7));
    expect(faceIn(tester, waitingTile(7, 7)).letter, 'E');

    await tester.tap(waitingTile(7, 7));
    await tester.pump();

    expect(waitingTiles, findsNothing);
    expect(rackLetters(tester), ['H', 'E', 'L', 'L', 'O', '?', 'Q']);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a rack tile dropped on a played tile is back in the rack', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(snapshotOf(board: wordOnBoard('CAT', 7, 6), rack: 'HELLO?Q')),
    );

    await dragTile(tester, rackTile(0), cell(7, 7));

    expect(waitingTiles, findsNothing);
    expect(rackTiles, findsNWidgets(7));
    expect(faceIn(tester, boardTile(7, 7)).letter, 'A');
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a rack tile dropped on a waiting tile is back in the rack', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(0), cell(7, 7));

    await dragTile(tester, rackTile(1), cell(7, 7));

    expect(waitingTiles, findsOneWidget);
    expect(faceIn(tester, waitingTile(7, 7)).letter, 'H');
    expect(rackLetters(tester), ['E', 'L', 'L', 'O', '?', 'Q']);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a waiting tile dropped on a taken cell stays where it was', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(snapshotOf(board: wordOnBoard('CAT', 7, 6), rack: 'HELLO?Q')),
    );
    await dragTile(tester, rackTile(0), cell(8, 7));
    await dragTile(tester, rackTile(1), cell(8, 8));

    await dragTile(tester, waitingTile(8, 7), cell(7, 7));
    await dragTile(tester, waitingTile(8, 7), cell(8, 8));

    expect(faceIn(tester, waitingTile(8, 7)).letter, 'H');
    expect(faceIn(tester, waitingTile(8, 8)).letter, 'E');
    expect(waitingTiles, findsNWidgets(2));
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a tile let go outside the board and the rack goes back', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));

    await dragTile(tester, rackTile(0), find.byKey(const Key('turn-line')));

    expect(waitingTiles, findsNothing);
    expect(rackTiles, findsNWidgets(7));
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a blank asks for its letter and waits with no points', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(5), cell(7, 7));
    expect(find.text(VyrdsStrings.blankTitle), findsOneWidget);
    for (final letter in classicLetterPoints.keys) {
      expect(find.byKey(ValueKey('blank-letter-$letter')), findsOneWidget);
    }
    expect(waitingTiles, findsNothing);

    await tester.tap(find.byKey(const ValueKey('blank-letter-E')));
    await tester.pumpAndSettle();
    await tester.pump(afterPreview);

    final face = faceIn(tester, waitingTile(7, 7));
    expect(face.letter, 'E');
    expect(face.isBlank, isTrue);
    expect(face.waiting, isTrue);
    expect(
      find.descendant(
        of: waitingTile(7, 7),
        matching: find.byKey(const Key('tile-points')),
      ),
      findsNothing,
    );
    expect(rackTiles, findsNWidgets(6));
    expect(backend.previewCalls.last, const [
      TilePlacement(row: 7, col: 7, letter: 'E', isBlank: true),
    ]);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a blank whose letter is not chosen stays in the rack', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(5), cell(7, 7));

    await tester.tap(find.byKey(const Key('cancel-button')));
    await tester.pumpAndSettle();

    expect(waitingTiles, findsNothing);
    expect(rackTiles, findsNWidgets(7));
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a waiting blank keeps its letter when it is moved', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));
    await dragTile(tester, rackTile(5), cell(7, 7));
    await tester.tap(find.byKey(const ValueKey('blank-letter-S')));
    await tester.pumpAndSettle();

    await dragTile(tester, waitingTile(7, 7), cell(7, 9));

    expect(find.text(VyrdsStrings.blankTitle), findsNothing);
    expect(faceIn(tester, waitingTile(7, 9)).letter, 'S');
    expect(faceIn(tester, waitingTile(7, 9)).isBlank, isTrue);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('the rack cannot be dragged when another seat is to move', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q', toMove: 1));
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(0), cell(7, 7));

    expect(waitingTiles, findsNothing);
    expect(rackTiles, findsNWidgets(7));
    expect(backend.previewCalls, isEmpty);
    for (final draggable in tester.widgetList<Draggable<int>>(
      find.byType(Draggable<int>),
    )) {
      expect(draggable.maxSimultaneousDrags, 0);
    }
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a game that is over has no tile to drag', (tester) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          phase: GamePhase.ended,
          board: wordOnBoard('CAT', 7, 6),
          result: const GameOutcome(finalScores: [14, 9], winners: [0]),
        ),
      ),
    );

    expect(find.byType(Draggable<int>), findsNothing);
    expect(find.byKey(const Key('rack')), findsNothing);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  testWidgets('a tile is picked up at once, with no long press', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));

    await tester.drag(
      rackTile(0),
      tester.getCenter(cell(7, 7)) - tester.getCenter(rackTile(0)),
    );
    await tester.pump();

    expect(faceIn(tester, waitingTile(7, 7)).letter, 'H');
    expect(find.byType(LongPressDraggable<int>), findsNothing);
  });
}
