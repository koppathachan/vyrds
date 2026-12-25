import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/widgets/board_cell.dart';
import 'package:vyrds_ui/src/widgets/table_bar.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

Finder _in(Finder parent, Finder child) =>
    find.descendant(of: parent, matching: child);

void main() {
  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  testWidgets('the screen shows the snapshot of a backend written in a test', (
    tester,
  ) async {
    final backend = FakeBackend(
      snapshotOf(board: wordOnBoard('CAT', 7, 6), rack: 'HELLO?Q'),
    );

    await pumpGame(tester, backend);

    expect(find.text('Asha'), findsOneWidget);
    expect(find.text('Ben'), findsOneWidget);
    expect(faceIn(tester, boardTile(7, 6)).letter, 'C');
    expect(faceIn(tester, boardTile(7, 7)).letter, 'A');
    expect(faceIn(tester, boardTile(7, 8)).letter, 'T');
    expect(rackLetters(tester), ['H', 'E', 'L', 'L', 'O', '?', 'Q']);
    expect(backend.movesSent, 0);
  });

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  testWidgets('the screen says it is loading until a snapshot comes', (
    tester,
  ) async {
    final backend = FakeBackend();

    await pumpGame(tester, backend);
    expect(find.byKey(const Key('loading-message')), findsOneWidget);
    expect(find.byKey(const Key('board')), findsNothing);

    backend.send(snapshotOf());
    await tester.pump();
    expect(find.byKey(const Key('loading-message')), findsNothing);
    expect(find.byKey(const Key('board')), findsOneWidget);
  });

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  testWidgets('the screen works in an app that is not a Material app', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    tester.view.physicalSize = phone;
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      WidgetsApp(
        color: const Color(0xFF000000),
        pageRouteBuilder: <T>(settings, builder) => PageRouteBuilder<T>(
          settings: settings,
          pageBuilder: (context, _, _) => builder(context),
        ),
        home: VyrdsGameScreen(backend: backend),
      ),
    );
    await tester.pump();
    await dragTile(tester, rackTile(0), cell(7, 7));
    await tester.tap(find.byKey(const Key('pass-button')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('confirm-button')));
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(backend.passCalls, 1);
    expect(waitingTiles, findsNothing);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('a classic board has 225 cells, 61 of them bonus cells', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf()));

    expect(find.byType(BoardCell), findsNWidgets(225));
    expect(find.byType(BonusMark), findsNWidgets(61));
    expect(find.text('2×L'), findsNWidgets(24));
    expect(find.text('3×L'), findsNWidgets(12));
    expect(find.text('2×W'), findsNWidgets(17));
    expect(find.text('3×W'), findsNWidgets(8));
    expect(find.byType(DragTarget<int>), findsNWidgets(226));
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the board takes its size and its bonus cells from the ruleset', (
    tester,
  ) async {
    final small = rulesetOf(['W...l', '.....', '..L..', '.....', 'w....']);

    await pumpGame(tester, FakeBackend(snapshotOf(ruleset: small)));

    expect(find.byType(BoardCell), findsNWidgets(25));
    expect(find.byType(BonusMark), findsNWidgets(4));
    expect(_in(cell(0, 0), find.text('3×W')), findsOneWidget);
    expect(_in(cell(0, 4), find.text('2×L')), findsOneWidget);
    expect(_in(cell(2, 2), find.text('3×L')), findsOneWidget);
    expect(_in(cell(4, 0), find.text('2×W')), findsOneWidget);
    expect(_in(cell(2, 2), find.byType(CentreRing)), findsOneWidget);
    expect(cell(5, 0), findsNothing);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the cells are square and the board fits a phone held upright', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf()));

    final first = tester.getRect(cell(0, 0));
    final last = tester.getRect(cell(14, 14));
    final board = tester.getRect(find.byKey(const Key('board')));
    expect(first.width, closeTo(first.height, 0.001));
    expect(first.width, greaterThanOrEqualTo(24));
    expect(last.width, closeTo(first.width, 0.001));
    expect(last.height, closeTo(first.height, 0.001));
    expect(board.left, greaterThanOrEqualTo(0));
    expect(board.right, lessThanOrEqualTo(phone.width));
    expect(board.width, closeTo(board.height, 0.001));
    expect(
      tester.getRect(find.byKey(const Key('resign-button'))).bottom,
      lessThanOrEqualTo(phone.height),
    );
    expect(tester.takeException(), isNull);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the screen fits a small phone', (tester) async {
    final backend = FakeBackend(snapshotOf());
    tester.view.physicalSize = const Size(320, 568);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);

    await tester.pumpWidget(
      MaterialApp(home: VyrdsGameScreen(backend: backend)),
    );
    await tester.pump();

    expect(tester.takeException(), isNull);
    final first = tester.getRect(cell(0, 0));
    expect(first.width, closeTo(first.height, 0.001));
    expect(
      tester.getRect(find.byKey(const Key('resign-button'))).bottom,
      lessThanOrEqualTo(568),
    );
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('a tile shows its letter and points, a blank its letter only', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: const [
            BoardTile(row: 7, col: 7, letter: 'Q'),
            BoardTile(row: 7, col: 8, letter: 'E', isBlank: true),
          ],
          rack: 'AAAAAAA',
        ),
      ),
    );

    expect(_in(cell(7, 7), find.text('Q')), findsOneWidget);
    expect(_in(cell(7, 7), find.text('10')), findsOneWidget);
    expect(_in(cell(7, 8), find.text('E')), findsOneWidget);
    expect(_in(cell(7, 8), find.byKey(const Key('tile-points'))), findsNothing);
    expect(_in(cell(7, 8), find.byType(Text)), findsOneWidget);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the rack shows the tiles of the seat with their points', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(rack: 'HELLO?Q')));

    expect(rackTiles, findsNWidgets(7));
    expect(_in(rackTile(0), find.text('H')), findsOneWidget);
    expect(_in(rackTile(0), find.text('4')), findsOneWidget);
    expect(_in(rackTile(6), find.text('Q')), findsOneWidget);
    expect(_in(rackTile(6), find.text('10')), findsOneWidget);
    expect(_in(rackTile(5), find.byType(Text)), findsNothing);
    expect(faceIn(tester, rackTile(5)).isBlank, isTrue);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the table shows names, scores, the bag and whose turn it is', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          seats: const [
            SeatView(name: 'Asha', score: 14),
            SeatView(name: 'Ben', score: 9),
          ],
          bagCount: 86,
          toMove: 1,
        ),
      ),
    );

    final asha = find.byKey(const ValueKey('seat-0'));
    final ben = find.byKey(const ValueKey('seat-1'));
    expect(_in(asha, find.text('Asha')), findsOneWidget);
    expect(_in(asha, find.text('14')), findsOneWidget);
    expect(_in(ben, find.text('Ben')), findsOneWidget);
    expect(_in(ben, find.text('9')), findsOneWidget);
    expect(textOf(tester, 'bag-count'), contains('86'));
    expect(textOf(tester, 'turn-line'), VyrdsStrings.turnOf('Ben'));
    expect(textOf(tester, 'turn-line'), contains('Ben'));
    expect(tester.widget<SeatChip>(ben).toMove, isTrue);
    expect(tester.widget<SeatChip>(asha).toMove, isFalse);
    expect(tester.widget<SeatChip>(asha).isYou, isTrue);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('the seat to move is told that it is its turn', (tester) async {
    await pumpGame(tester, FakeBackend(snapshotOf(toMove: 0)));

    expect(textOf(tester, 'turn-line'), VyrdsStrings.yourTurn);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('a seat with an unknown name is shown as Player 2', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          seats: const [
            SeatView(name: 'Asha', score: 14),
            SeatView(score: 9),
          ],
          toMove: 1,
        ),
      ),
    );

    expect(
      _in(find.byKey(const ValueKey('seat-1')), find.text('Player 2')),
      findsOneWidget,
    );
    expect(textOf(tester, 'turn-line'), VyrdsStrings.turnOf('Player 2'));
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  testWidgets('cells, tiles, seats and the bag have labels for a screen '
      'reader', (tester) async {
    final semantics = tester.ensureSemantics();
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: const [
            BoardTile(row: 7, col: 7, letter: 'Q'),
            BoardTile(row: 7, col: 8, letter: 'E', isBlank: true),
          ],
          rack: 'H?',
        ),
      ),
    );

    expect(find.bySemanticsLabel('Q, 10 points'), findsOneWidget);
    expect(find.bySemanticsLabel('E, blank'), findsOneWidget);
    expect(find.bySemanticsLabel('H, 4 points'), findsOneWidget);
    expect(find.bySemanticsLabel(VyrdsStrings.blankTile), findsOneWidget);
    expect(
      find.bySemanticsLabel(
        RegExp('Row 8, column 8, centre, word multiplier 2'),
      ),
      findsOneWidget,
    );
    expect(
      find.bySemanticsLabel('Row 1, column 1, word multiplier 3'),
      findsOneWidget,
    );
    expect(find.bySemanticsLabel('86 tiles in the bag'), findsOneWidget);
    expect(
      find.bySemanticsLabel('Asha, You, 14 points, to move'),
      findsOneWidget,
    );
    semantics.dispose();
  });
}
