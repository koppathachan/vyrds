import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import 'support/fixtures.dart';

void main() {
  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  test(
    'the classic ruleset is 15 by 15 with its centre at row 7, column 7',
    () {
      expect(classicRuleset.rows, 15);
      expect(classicRuleset.cols, 15);
      expect(classicRuleset.centre, (row: 7, col: 7));
      expect(classicRuleset.isCentre(7, 7), isTrue);
      expect(classicRuleset.isCentre(7, 8), isFalse);
      expect(classicRuleset.pointsOf('Q'), 10);
      expect(classicRuleset.pointsOf('?'), isNull);
      expect(classicRuleset.letters, hasLength(26));
      expect(classicRuleset.letters.first, 'A');
    },
  );

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  test('the classic ruleset has 61 bonus cells', () {
    final cells = classicRuleset.board.expand((row) => row).toList();

    expect(cells.where((cell) => cell.isBonus), hasLength(61));
    expect(cells.where((cell) => cell.letter == 2), hasLength(24));
    expect(cells.where((cell) => cell.letter == 3), hasLength(12));
    expect(cells.where((cell) => cell.word == 2), hasLength(17));
    expect(cells.where((cell) => cell.word == 3), hasLength(8));
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  test('a ruleset of another size has its own centre', () {
    final small = rulesetOf(['.....', '.....', '.....']);

    expect(small.rows, 3);
    expect(small.cols, 5);
    expect(small.centre, (row: 1, col: 2));
    expect(small.contains(2, 4), isTrue);
    expect(small.contains(3, 0), isFalse);
    expect(small.contains(0, -1), isFalse);
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  test('a rack tile with no letter is a blank', () {
    expect(const RackTile().isBlank, isTrue);
    expect(const RackTile(letter: 'E').isBlank, isFalse);
  });

  // spec: game-widget/tiles-are-placed-by-drag-and-drop
  test('it is this seat\'s turn only in a running game', () {
    expect(snapshotOf(seat: 0, toMove: 0).isMyTurn, isTrue);
    expect(snapshotOf(seat: 0, toMove: 1).isMyTurn, isFalse);
    expect(snapshotOf(phase: GamePhase.waiting).isMyTurn, isFalse);
    expect(snapshotOf(phase: GamePhase.ended).isMyTurn, isFalse);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a move with no refusal is accepted', () {
    expect(const MoveResult().accepted, isTrue);
    expect(
      const MoveResult(
        refusal: MoveRefusal(reason: MoveRefusalReason.gap),
      ).accepted,
      isFalse,
    );
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('two snapshots with the same content are equal', () {
    GameSnapshot build() => GameSnapshot(
      ruleset: rulesetOf(classicRows),
      phase: GamePhase.ended,
      seat: 1,
      seats: const [
        SeatView(name: 'Asha', score: 3),
        SeatView(),
      ],
      board: wordOnBoard('CAT', 7, 6),
      rack: rackOf('AB?'),
      bagCount: 12,
      toMove: 1,
      moveNumber: 4,
      lastMove: const LastMove(
        seat: 0,
        kind: MoveKind.place,
        placements: [TilePlacement(row: 7, col: 6, letter: 'C')],
        score: 10,
      ),
      result: const GameOutcome(finalScores: [3, 0], winners: [0], resigned: 1),
    );

    expect(build(), build());
    expect(build().hashCode, build().hashCode);
    expect(build(), isNot(snapshotOf()));
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('a change in any part makes a model differ', () {
    expect(const CellBonusView(letter: 2), isNot(const CellBonusView(word: 2)));
    expect(const SeatView(name: 'Asha'), isNot(const SeatView()));
    expect(
      const BoardTile(row: 1, col: 2, letter: 'E', isBlank: true),
      isNot(const BoardTile(row: 1, col: 2, letter: 'E')),
    );
    expect(const RackTile(letter: 'A'), isNot(const RackTile()));
    expect(
      const TilePlacement(row: 1, col: 2, letter: 'E'),
      isNot(const TilePlacement(row: 2, col: 1, letter: 'E')),
    );
    expect(
      const LastMove(seat: 0, kind: MoveKind.exchange, exchanged: 2),
      isNot(const LastMove(seat: 0, kind: MoveKind.exchange, exchanged: 3)),
    );
    expect(
      const GameOutcome(finalScores: [1, 2], winners: [1]),
      isNot(const GameOutcome(finalScores: [1, 2], winners: [1], wentOut: 1)),
    );
    expect(
      const MoveRefusal(reason: MoveRefusalReason.notAWord, word: 'AB'),
      isNot(const MoveRefusal(reason: MoveRefusalReason.notAWord, word: 'BA')),
    );
    expect(
      const MovePreview(score: 3, words: [PreviewWord(word: 'AB', score: 3)]),
      isNot(const MovePreview(score: 3)),
    );
    expect(
      rulesetOf(classicRows),
      isNot(rulesetOf([...classicRows.sublist(1), classicRows.first])),
    );
  });
}
