import 'package:flutter/foundation.dart';

import 'moves.dart';
import 'ruleset.dart';
import 'seat.dart';
import 'tiles.dart';

enum GamePhase { waiting, active, ended }

/// The whole game as one seat sees it at one moment.
@immutable
class GameSnapshot {
  const GameSnapshot({
    required this.ruleset,
    required this.phase,
    required this.seat,
    required this.seats,
    this.board = const [],
    this.rack = const [],
    this.bagCount = 0,
    this.toMove = 0,
    this.moveNumber = 0,
    this.lastMove,
    this.result,
  });

  final RulesetView ruleset;
  final GamePhase phase;

  /// The index of the seat this snapshot was made for.
  final int seat;
  final List<SeatView> seats;
  final List<BoardTile> board;
  final List<RackTile> rack;
  final int bagCount;

  /// The index of the seat to move.
  final int toMove;
  final int moveNumber;
  final LastMove? lastMove;
  final GameOutcome? result;

  bool get isMyTurn => phase == GamePhase.active && toMove == seat;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is GameSnapshot &&
          other.phase == phase &&
          other.seat == seat &&
          other.bagCount == bagCount &&
          other.toMove == toMove &&
          other.moveNumber == moveNumber &&
          other.lastMove == lastMove &&
          other.result == result &&
          listEquals(other.seats, seats) &&
          listEquals(other.board, board) &&
          listEquals(other.rack, rack) &&
          other.ruleset == ruleset;

  @override
  int get hashCode => Object.hash(
    ruleset,
    phase,
    seat,
    Object.hashAll(seats),
    Object.hashAll(board),
    Object.hashAll(rack),
    bagCount,
    toMove,
    moveNumber,
    lastMove,
    result,
  );

  @override
  String toString() =>
      'GameSnapshot(phase: ${phase.name}, seat: $seat, toMove: $toMove, '
      'moveNumber: $moveNumber, board: ${board.length} tiles, rack: $rack, '
      'bagCount: $bagCount)';
}
