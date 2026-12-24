import 'package:flutter/foundation.dart';

enum MoveRefusalReason {
  notStarted,
  gameOver,
  notYourTurn,
  stale,
  noTiles,
  offBoard,
  occupied,
  duplicateCell,
  notOneLine,
  gap,
  missesCentre,
  firstMoveTooShort,
  notConnected,
  unknownLetter,
  noWordFormed,
  notAWord,
  tooManyTiles,
  notInRack,
  exchangeEmpty,
  bagTooLow,
  malformed,
  linkFailed,
  unknown,
}

/// Why a move was refused, or would be.
@immutable
class MoveRefusal {
  const MoveRefusal({
    required this.reason,
    this.word,
    this.row,
    this.col,
    this.detail = '',
  });

  final MoveRefusalReason reason;

  /// The word the refusal is about, when there is one.
  final String? word;

  /// The cell the refusal is about, when there is one.
  final int? row;
  final int? col;

  /// Free text from the backend; shown only for [MoveRefusalReason.unknown].
  final String detail;

  @override
  bool operator ==(Object other) =>
      other is MoveRefusal &&
      other.reason == reason &&
      other.word == word &&
      other.row == row &&
      other.col == col &&
      other.detail == detail;

  @override
  int get hashCode => Object.hash(reason, word, row, col, detail);

  @override
  String toString() =>
      'MoveRefusal(${reason.name}, word: $word, row: $row, col: $col, '
      'detail: $detail)';
}
