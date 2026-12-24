import 'package:flutter/foundation.dart';

/// The multipliers of one board cell. A plain cell has 1 and 1.
@immutable
class CellBonusView {
  const CellBonusView({this.letter = 1, this.word = 1});

  final int letter;
  final int word;

  bool get isBonus => letter > 1 || word > 1;

  @override
  bool operator ==(Object other) =>
      other is CellBonusView && other.letter == letter && other.word == word;

  @override
  int get hashCode => Object.hash(letter, word);

  @override
  String toString() => 'CellBonusView(letter: $letter, word: $word)';
}

/// The numbers of a game: the board's cells, the points of each letter, the
/// size of a rack and the bonus for playing a whole rack.
@immutable
class RulesetView {
  const RulesetView({
    required this.board,
    required this.letterPoints,
    required this.rackSize,
    required this.allTilesBonus,
  });

  /// The cells, top row first.
  final List<List<CellBonusView>> board;
  final Map<String, int> letterPoints;
  final int rackSize;
  final int allTilesBonus;

  int get rows => board.length;

  int get cols => board.isEmpty ? 0 : board.first.length;

  ({int row, int col}) get centre => (row: rows ~/ 2, col: cols ~/ 2);

  bool isCentre(int row, int col) => row == rows ~/ 2 && col == cols ~/ 2;

  bool contains(int row, int col) =>
      row >= 0 && row < rows && col >= 0 && col < board[row].length;

  CellBonusView bonusAt(int row, int col) => board[row][col];

  /// The points of [letter], or null when the ruleset does not have it.
  int? pointsOf(String letter) => letterPoints[letter];

  /// The letters of the ruleset in alphabetical order.
  List<String> get letters => letterPoints.keys.toList()..sort();

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! RulesetView ||
        other.rackSize != rackSize ||
        other.allTilesBonus != allTilesBonus ||
        other.board.length != board.length ||
        !mapEquals(other.letterPoints, letterPoints)) {
      return false;
    }
    for (var row = 0; row < board.length; row++) {
      if (!listEquals(other.board[row], board[row])) return false;
    }
    return true;
  }

  @override
  int get hashCode => Object.hash(
    rackSize,
    allTilesBonus,
    Object.hashAll(board.map(Object.hashAll)),
    Object.hashAllUnordered(
      letterPoints.entries.map((entry) => Object.hash(entry.key, entry.value)),
    ),
  );

  @override
  String toString() =>
      'RulesetView($rows×$cols, rackSize: $rackSize, '
      'allTilesBonus: $allTilesBonus)';
}
