import 'package:flutter/foundation.dart';

/// A played tile on the board. A blank carries the letter it stands for.
@immutable
class BoardTile {
  const BoardTile({
    required this.row,
    required this.col,
    required this.letter,
    this.isBlank = false,
  });

  final int row;
  final int col;
  final String letter;
  final bool isBlank;

  @override
  bool operator ==(Object other) =>
      other is BoardTile &&
      other.row == row &&
      other.col == col &&
      other.letter == letter &&
      other.isBlank == isBlank;

  @override
  int get hashCode => Object.hash(row, col, letter, isBlank);

  @override
  String toString() =>
      'BoardTile($row, $col, $letter${isBlank ? ', blank' : ''})';
}

/// A tile of the seat's rack. A [letter] of null is a blank.
@immutable
class RackTile {
  const RackTile({this.letter});

  final String? letter;

  bool get isBlank => letter == null;

  @override
  bool operator ==(Object other) => other is RackTile && other.letter == letter;

  @override
  int get hashCode => letter.hashCode;

  @override
  String toString() => 'RackTile(${letter ?? 'blank'})';
}

/// One tile of a move: the cell it goes to and the letter it shows there.
@immutable
class TilePlacement {
  const TilePlacement({
    required this.row,
    required this.col,
    required this.letter,
    this.isBlank = false,
  });

  final int row;
  final int col;
  final String letter;
  final bool isBlank;

  @override
  bool operator ==(Object other) =>
      other is TilePlacement &&
      other.row == row &&
      other.col == col &&
      other.letter == letter &&
      other.isBlank == isBlank;

  @override
  int get hashCode => Object.hash(row, col, letter, isBlank);

  @override
  String toString() =>
      'TilePlacement($row, $col, $letter${isBlank ? ', blank' : ''})';
}
