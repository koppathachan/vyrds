import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/widgets/vyrds_button.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

const LastMove _catByBen = LastMove(
  seat: 1,
  kind: MoveKind.place,
  placements: [
    TilePlacement(row: 7, col: 6, letter: 'C'),
    TilePlacement(row: 7, col: 7, letter: 'A'),
    TilePlacement(row: 7, col: 8, letter: 'T'),
  ],
  score: 10,
);

Finder _in(Finder parent, Finder child) =>
    find.descendant(of: parent, matching: child);

void main() {
  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('the move of another seat appears and the rack can be dragged', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q', toMove: 1));
    await pumpGame(tester, backend);
    expect(boardTile(7, 7), findsNothing);
    await dragTile(tester, rackTile(0), cell(8, 7));
    expect(waitingTiles, findsNothing);

    backend.send(
      snapshotOf(
        board: wordOnBoard('CAT', 7, 6),
        seats: const [
          SeatView(name: 'Asha', score: 14),
          SeatView(name: 'Ben', score: 19),
        ],
        rack: 'HELLO?Q',
        bagCount: 83,
        toMove: 0,
        moveNumber: 1,
        lastMove: _catByBen,
      ),
    );
    await tester.pump();

    expect(faceIn(tester, boardTile(7, 6)).letter, 'C');
    expect(faceIn(tester, boardTile(7, 7)).letter, 'A');
    expect(faceIn(tester, boardTile(7, 8)).letter, 'T');
    expect(textOf(tester, 'turn-line'), VyrdsStrings.yourTurn);
    expect(textOf(tester, 'bag-count'), contains('83'));
    expect(
      _in(find.byKey(const ValueKey('seat-1')), find.text('19')),
      findsOneWidget,
    );

    await dragTile(tester, rackTile(0), cell(8, 7));
    expect(faceIn(tester, waitingTile(8, 7)).letter, 'H');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('the tiles of the last move are set apart from older ones', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: [
            ...wordOnBoard('CAT', 7, 6),
            ...wordOnBoard('OP', 8, 8, down: true),
          ],
          lastMove: _catByBen,
        ),
      ),
    );

    expect(faceIn(tester, boardTile(7, 6)).lastMove, isTrue);
    expect(faceIn(tester, boardTile(7, 8)).lastMove, isTrue);
    expect(faceIn(tester, boardTile(8, 8)).lastMove, isFalse);
    expect(faceIn(tester, boardTile(7, 6)).waiting, isFalse);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('a new snapshot keeps the waiting tiles that still fit', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(0), cell(7, 7));
    await dragTile(tester, rackTile(1), cell(7, 8));
    await dragTile(tester, rackTile(6), cell(0, 0));

    backend.send(
      snapshotOf(
        board: const [BoardTile(row: 7, col: 8, letter: 'A')],
        rack: 'HELLO?Z',
        moveNumber: 1,
      ),
    );
    await tester.pump();
    await tester.pump(afterPreview);

    expect(waitingTiles, findsOneWidget);
    expect(faceIn(tester, waitingTile(7, 7)).letter, 'H');
    expect(faceIn(tester, boardTile(7, 8)).letter, 'A');
    expect(waitingTile(0, 0), findsNothing);
    expect(rackLetters(tester), ['E', 'L', 'L', 'O', '?', 'Z']);
    expect(backend.previewCalls.last, const [
      TilePlacement(row: 7, col: 7, letter: 'H'),
    ]);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('an ended game shows the final scores and the winner', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);

    backend.send(
      snapshotOf(
        phase: GamePhase.ended,
        board: wordOnBoard('CAT', 7, 6),
        rack: 'HELLO?Q',
        result: const GameOutcome(
          finalScores: [120, 98],
          winners: [0],
          wentOut: 0,
        ),
      ),
    );
    await tester.pump();

    final panel = find.byKey(const Key('result-panel'));
    expect(textOf(tester, 'result-headline'), 'Asha wins');
    expect(
      _in(find.byKey(const ValueKey('final-score-0')), find.text('Asha')),
      findsOneWidget,
    );
    expect(
      _in(find.byKey(const ValueKey('final-score-0')), find.text('120')),
      findsOneWidget,
    );
    expect(
      _in(find.byKey(const ValueKey('final-score-1')), find.text('Ben')),
      findsOneWidget,
    );
    expect(
      _in(find.byKey(const ValueKey('final-score-1')), find.text('98')),
      findsOneWidget,
    );
    expect(_in(panel, find.text(VyrdsStrings.wentOut('Asha'))), findsOneWidget);
    expect(
      _in(find.byKey(const ValueKey('seat-0')), find.text('120')),
      findsOneWidget,
    );
    expect(textOf(tester, 'turn-line'), VyrdsStrings.gameOver);
    expect(find.byType(VyrdsButton), findsNothing);
    for (final key in [
      'play',
      'recall',
      'shuffle',
      'exchange',
      'pass',
      'resign',
    ]) {
      expect(find.byKey(Key('$key-button')), findsNothing);
    }
    expect(find.byKey(const Key('rack')), findsNothing);
    expect(faceIn(tester, boardTile(7, 7)).letter, 'A');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('a shared win names every winner', (tester) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          phase: GamePhase.ended,
          result: const GameOutcome(finalScores: [77, 77], winners: [0, 1]),
        ),
      ),
    );

    expect(textOf(tester, 'result-headline'), 'Asha and Ben share the win');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('a game ended by a resignation says who resigned', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          phase: GamePhase.ended,
          seats: const [
            SeatView(name: 'Asha', score: 30),
            SeatView(score: 41),
          ],
          result: const GameOutcome(
            finalScores: [30, 41],
            winners: [0],
            resigned: 1,
          ),
        ),
      ),
    );

    expect(textOf(tester, 'result-headline'), 'Asha wins');
    expect(find.text('Player 2 resigned'), findsOneWidget);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('waiting tiles are dropped when the game ends', (tester) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(0), cell(7, 7));

    backend.send(
      snapshotOf(
        phase: GamePhase.ended,
        rack: 'HELLO?Q',
        result: const GameOutcome(
          finalScores: [14, 9],
          winners: [0],
          resigned: 1,
        ),
      ),
    );
    await tester.pump();

    expect(waitingTiles, findsNothing);
    expect(find.byKey(const Key('result-panel')), findsOneWidget);
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('a game that waits for players says so and shows no rack', (
    tester,
  ) async {
    final backend = FakeBackend(
      snapshotOf(
        phase: GamePhase.waiting,
        seats: const [
          SeatView(name: 'Asha'),
          SeatView(joined: false),
        ],
        rack: '',
        bagCount: 100,
      ),
    );
    await pumpGame(tester, backend);

    expect(textOf(tester, 'waiting-message'), VyrdsStrings.waitingForPlayers);
    expect(find.text(VyrdsStrings.openSeat), findsOneWidget);
    expect(find.byKey(const Key('rack')), findsNothing);
    expect(rackTiles, findsNothing);
    expect(find.byType(VyrdsButton), findsNothing);
    expect(find.byKey(const Key('board')), findsOneWidget);

    backend.send(snapshotOf(rack: 'HELLO?Q'));
    await tester.pump();
    expect(find.byKey(const Key('waiting-message')), findsNothing);
    expect(rackTiles, findsNWidgets(7));
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  testWidgets('the screen follows another backend when it is given one', (
    tester,
  ) async {
    final first = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    final second = FakeBackend(
      snapshotOf(
        seats: const [
          SeatView(name: 'Chen'),
          SeatView(name: 'Dara'),
        ],
        rack: 'ABC',
      ),
    );
    await pumpGame(tester, first);
    await dragTile(tester, rackTile(0), cell(7, 7));

    await tester.pumpWidget(
      MaterialApp(home: VyrdsGameScreen(backend: second)),
    );
    await tester.pump();

    expect(find.text('Chen'), findsOneWidget);
    expect(find.text('Asha'), findsNothing);
    expect(rackLetters(tester), ['A', 'B', 'C']);
    expect(waitingTiles, findsNothing);
  });
}
