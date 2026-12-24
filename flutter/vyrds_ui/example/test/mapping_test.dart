import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';
import 'package:vyrds_ui_example/src/bridge/mapping.dart';
import 'package:vyrds_ui_example/src/rust/api/error.dart';
import 'package:vyrds_ui_example/src/rust/api/values.dart' as wire;

import 'support/wire.dart';

void main() {
  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a bridge snapshot becomes a widget snapshot with the same tile, '
      'rack, seats and result', () {
    final mapped = snapshotFromBridge(
      wireSnapshot(
        phase: wire.Phase.ended,
        seat: 1,
        seats: const [
          wire.SeatSnapshot(name: 'Asha', score: 31, joined: true),
          wire.SeatSnapshot(score: -4, joined: true),
        ],
        board: const [
          wire.BoardTile(row: 7, col: 7, letter: 'C', isBlank: false),
          wire.BoardTile(row: 7, col: 8, letter: 'A', isBlank: true),
        ],
        rack: 'X?',
        bagCount: 12,
        toMove: 0,
        moveNumber: 9,
        lastMove: const wire.LastMove(
          seat: 0,
          kind: wire.MoveKind.place,
          placements: [
            wire.Placement(row: 7, col: 8, letter: 'A', isBlank: true),
          ],
          words: [wire.ScoredWord(word: 'CA', score: 6)],
          score: 6,
          exchanged: 0,
        ),
        result: wireResult(finalScores: [31, -4], winners: [0], wentOut: 0),
      ),
    );

    expect(mapped.phase, GamePhase.ended);
    expect(mapped.seat, 1);
    expect(mapped.seats, const [
      SeatView(name: 'Asha', score: 31),
      SeatView(score: -4),
    ]);
    expect(mapped.board, const [
      BoardTile(row: 7, col: 7, letter: 'C'),
      BoardTile(row: 7, col: 8, letter: 'A', isBlank: true),
    ]);
    expect(mapped.rack, const [RackTile(letter: 'X'), RackTile()]);
    expect(mapped.rack.last.isBlank, isTrue);
    expect(mapped.bagCount, 12);
    expect(mapped.toMove, 0);
    expect(mapped.moveNumber, 9);
    expect(
      mapped.lastMove,
      const LastMove(
        seat: 0,
        kind: MoveKind.place,
        placements: [TilePlacement(row: 7, col: 8, letter: 'A', isBlank: true)],
        score: 6,
      ),
    );
    expect(
      mapped.result,
      const GameOutcome(finalScores: [31, -4], winners: [0], wentOut: 0),
    );
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a waiting game maps with its free seat and no result', () {
    final mapped = snapshotFromBridge(
      wireSnapshot(
        phase: wire.Phase.waiting,
        seats: const [
          wire.SeatSnapshot(name: 'Asha', score: 0, joined: true),
          wire.SeatSnapshot(score: 0, joined: false),
        ],
        rack: '',
      ),
    );

    expect(mapped.phase, GamePhase.waiting);
    expect(mapped.seats.last, const SeatView(joined: false));
    expect(mapped.rack, isEmpty);
    expect(mapped.lastMove, isNull);
    expect(mapped.result, isNull);
    expect(mapped.isMyTurn, isFalse);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('the ruleset maps row by row with its bonus cells and its points', () {
    final ruleset = rulesetFromBridge(wireRuleset());

    expect(ruleset.rows, 15);
    expect(ruleset.cols, 15);
    expect(ruleset.bonusAt(0, 0), const CellBonusView(letter: 3));
    expect(ruleset.bonusAt(7, 7), const CellBonusView(word: 2));
    expect(ruleset.bonusAt(7, 8), const CellBonusView());
    expect(ruleset.letterPoints, {'A': 1, 'C': 3, 'T': 1, 'X': 8});
    expect(ruleset.rackSize, 7);
    expect(ruleset.allTilesBonus, 50);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('every reason of the bridge maps to the widget reason of its name', () {
    for (final reason in wire.RefusalReason.values) {
      final mapped = reasonFromBridge(reason);
      if (reason == wire.RefusalReason.unspecified) {
        expect(mapped, MoveRefusalReason.unknown);
      } else {
        expect(mapped.name, reason.name);
      }
    }
    expect(wire.RefusalReason.values, hasLength(22));
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a refusal maps with its word, its cell and its sentence', () {
    final mapped = refusalFromBridge(
      const wire.Refusal(
        reason: wire.RefusalReason.notAWord,
        word: 'CAX',
        row: 7,
        col: 9,
        detail: 'CAX is not a word',
      ),
    );

    expect(
      mapped,
      const MoveRefusal(
        reason: MoveRefusalReason.notAWord,
        word: 'CAX',
        row: 7,
        col: 9,
        detail: 'CAX is not a word',
      ),
    );
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a preview maps with its words, or with its refusal', () {
    expect(
      previewFromBridge(
        const wire.Preview(
          score: 18,
          words: [
            wire.ScoredWord(word: 'CAT', score: 10),
            wire.ScoredWord(word: 'AX', score: 8),
          ],
          wordsChecked: false,
        ),
      ),
      const MovePreview(
        score: 18,
        words: [
          PreviewWord(word: 'CAT', score: 10),
          PreviewWord(word: 'AX', score: 8),
        ],
        wordsChecked: false,
      ),
    );

    final refused = previewFromBridge(
      const wire.Preview(
        words: [],
        wordsChecked: true,
        refusal: wire.Refusal(
          reason: wire.RefusalReason.missesCentre,
          detail: 'the first move must cover the centre',
        ),
      ),
    );
    expect(refused.score, isNull);
    expect(refused.refusal?.reason, MoveRefusalReason.missesCentre);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a move result maps as accepted or with its refusal', () {
    final snapshot = wireSnapshot();
    expect(
      moveResultFromBridge(wire.MoveResult(snapshot: snapshot)).accepted,
      isTrue,
    );
    final refused = moveResultFromBridge(
      wire.MoveResult(
        snapshot: snapshot,
        refusal: const wire.Refusal(
          reason: wire.RefusalReason.notYourTurn,
          detail: 'it is not your turn',
        ),
      ),
    );
    expect(refused.refusal?.reason, MoveRefusalReason.notYourTurn);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('a failed call maps to a refusal: a failed link has its own reason', () {
    expect(
      refusalFromError(
        const BridgeError(
          kind: BridgeErrorKind.linkFailed,
          message: 'the server cannot be reached',
        ),
      ),
      const MoveRefusal(
        reason: MoveRefusalReason.linkFailed,
        detail: 'the server cannot be reached',
      ),
    );
    expect(
      refusalFromError(
        const BridgeError(
          kind: BridgeErrorKind.badInput,
          message: 'a letter is one character, and this text has 2',
        ),
      ).reason,
      MoveRefusalReason.malformed,
    );
    expect(
      refusalFromError(
        const BridgeError(
          kind: BridgeErrorKind.internal,
          message: 'the operating system gave no random bytes',
        ),
      ).reason,
      MoveRefusalReason.unknown,
    );
    final other = refusalFromError(StateError('the library is not loaded'));
    expect(other.reason, MoveRefusalReason.unknown);
    expect(other.detail, contains('the library is not loaded'));
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('what the widget sends maps to the bridge tile for tile', () {
    expect(
      placementToBridge(
        const TilePlacement(row: 7, col: 8, letter: 'Q', isBlank: true),
      ),
      const wire.Placement(row: 7, col: 8, letter: 'Q', isBlank: true),
    );
    expect(
      rackTileToBridge(const RackTile(letter: 'Q')),
      const wire.RackTile(letter: 'Q'),
    );
    expect(rackTileToBridge(const RackTile()).letter, isNull);
  });
}
