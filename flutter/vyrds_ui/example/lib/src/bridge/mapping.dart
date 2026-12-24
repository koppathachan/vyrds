import 'package:vyrds_ui/vyrds_ui.dart';

import '../rust/api/error.dart';
import '../rust/api/values.dart' as wire;

/// The bridge's values as the models of `vyrds_ui`, and back. Nothing here
/// calls the bridge.

GameSnapshot snapshotFromBridge(wire.Snapshot from) => GameSnapshot(
  ruleset: rulesetFromBridge(from.ruleset),
  phase: switch (from.phase) {
    wire.Phase.waiting => GamePhase.waiting,
    wire.Phase.active => GamePhase.active,
    wire.Phase.ended => GamePhase.ended,
  },
  seat: from.seat,
  seats: [
    for (final seat in from.seats)
      SeatView(name: seat.name, score: seat.score, joined: seat.joined),
  ],
  board: [
    for (final tile in from.board)
      BoardTile(
        row: tile.row,
        col: tile.col,
        letter: tile.letter,
        isBlank: tile.isBlank,
      ),
  ],
  rack: [for (final tile in from.rack) RackTile(letter: tile.letter)],
  bagCount: from.bagCount,
  toMove: from.toMove,
  moveNumber: from.moveNumber,
  lastMove: _lastMove(from.lastMove),
  result: _outcome(from.result),
);

RulesetView rulesetFromBridge(wire.Ruleset from) {
  final cols = from.cols;
  return RulesetView(
    board: [
      if (cols > 0)
        for (var start = 0; start + cols <= from.cells.length; start += cols)
          [
            for (final cell in from.cells.sublist(start, start + cols))
              CellBonusView(letter: cell.letter, word: cell.word),
          ],
    ],
    letterPoints: {
      for (final entry in from.letters) entry.letter: entry.points,
    },
    rackSize: from.rackSize,
    allTilesBonus: from.allTilesBonus,
  );
}

LastMove? _lastMove(wire.LastMove? from) => from == null
    ? null
    : LastMove(
        seat: from.seat,
        kind: switch (from.kind) {
          wire.MoveKind.place => MoveKind.place,
          wire.MoveKind.exchange => MoveKind.exchange,
          wire.MoveKind.pass => MoveKind.pass,
          wire.MoveKind.resign => MoveKind.resign,
        },
        placements: [
          for (final tile in from.placements)
            TilePlacement(
              row: tile.row,
              col: tile.col,
              letter: tile.letter,
              isBlank: tile.isBlank,
            ),
        ],
        score: from.score,
        exchanged: from.exchanged,
      );

GameOutcome? _outcome(wire.GameResult? from) => from == null
    ? null
    : GameOutcome(
        finalScores: from.finalScores.toList(),
        winners: from.winners.toList(),
        wentOut: from.wentOut,
        resigned: from.resigned,
      );

MoveRefusalReason reasonFromBridge(wire.RefusalReason from) => switch (from) {
  wire.RefusalReason.unspecified => MoveRefusalReason.unknown,
  wire.RefusalReason.notStarted => MoveRefusalReason.notStarted,
  wire.RefusalReason.gameOver => MoveRefusalReason.gameOver,
  wire.RefusalReason.notYourTurn => MoveRefusalReason.notYourTurn,
  wire.RefusalReason.stale => MoveRefusalReason.stale,
  wire.RefusalReason.noTiles => MoveRefusalReason.noTiles,
  wire.RefusalReason.offBoard => MoveRefusalReason.offBoard,
  wire.RefusalReason.occupied => MoveRefusalReason.occupied,
  wire.RefusalReason.duplicateCell => MoveRefusalReason.duplicateCell,
  wire.RefusalReason.notOneLine => MoveRefusalReason.notOneLine,
  wire.RefusalReason.gap => MoveRefusalReason.gap,
  wire.RefusalReason.missesCentre => MoveRefusalReason.missesCentre,
  wire.RefusalReason.firstMoveTooShort => MoveRefusalReason.firstMoveTooShort,
  wire.RefusalReason.notConnected => MoveRefusalReason.notConnected,
  wire.RefusalReason.unknownLetter => MoveRefusalReason.unknownLetter,
  wire.RefusalReason.noWordFormed => MoveRefusalReason.noWordFormed,
  wire.RefusalReason.notAWord => MoveRefusalReason.notAWord,
  wire.RefusalReason.tooManyTiles => MoveRefusalReason.tooManyTiles,
  wire.RefusalReason.notInRack => MoveRefusalReason.notInRack,
  wire.RefusalReason.exchangeEmpty => MoveRefusalReason.exchangeEmpty,
  wire.RefusalReason.bagTooLow => MoveRefusalReason.bagTooLow,
  wire.RefusalReason.malformed => MoveRefusalReason.malformed,
};

MoveRefusal refusalFromBridge(wire.Refusal from) => MoveRefusal(
  reason: reasonFromBridge(from.reason),
  word: from.word,
  row: from.row,
  col: from.col,
  detail: from.detail,
);

/// A call that failed as the refusal the widget shows: a failed link is
/// its own reason, and what the bridge would not take is a malformed move.
MoveRefusal refusalFromError(Object error) {
  if (error is! BridgeError) {
    return MoveRefusal(
      reason: MoveRefusalReason.unknown,
      detail: error.toString(),
    );
  }
  return MoveRefusal(
    reason: switch (error.kind) {
      BridgeErrorKind.linkFailed => MoveRefusalReason.linkFailed,
      BridgeErrorKind.badInput => MoveRefusalReason.malformed,
      BridgeErrorKind.internal => MoveRefusalReason.unknown,
    },
    detail: error.message,
  );
}

/// What went wrong, as a line a screen can show.
String describeError(Object error) =>
    error is BridgeError ? error.message : error.toString();

MovePreview previewFromBridge(wire.Preview from) {
  final refusal = from.refusal;
  return MovePreview(
    score: from.score,
    words: [
      for (final word in from.words)
        PreviewWord(word: word.word, score: word.score),
    ],
    wordsChecked: from.wordsChecked,
    refusal: refusal == null ? null : refusalFromBridge(refusal),
  );
}

MoveResult moveResultFromBridge(wire.MoveResult from) {
  final refusal = from.refusal;
  return MoveResult(
    refusal: refusal == null ? null : refusalFromBridge(refusal),
  );
}

wire.Placement placementToBridge(TilePlacement from) => wire.Placement(
  row: from.row,
  col: from.col,
  letter: from.letter,
  isBlank: from.isBlank,
);

wire.RackTile rackTileToBridge(RackTile from) =>
    wire.RackTile(letter: from.letter);
