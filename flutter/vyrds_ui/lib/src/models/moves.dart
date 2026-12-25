import 'package:flutter/foundation.dart';

import 'tiles.dart';

enum MoveKind { place, exchange, pass, resign }

/// The move that led to the snapshot it comes with.
@immutable
class LastMove {
  const LastMove({
    required this.seat,
    required this.kind,
    this.placements = const [],
    this.score = 0,
    this.exchanged = 0,
  });

  final int seat;
  final MoveKind kind;
  final List<TilePlacement> placements;
  final int score;

  /// The number of tiles exchanged, for an exchange.
  final int exchanged;

  @override
  bool operator ==(Object other) =>
      other is LastMove &&
      other.seat == seat &&
      other.kind == kind &&
      other.score == score &&
      other.exchanged == exchanged &&
      listEquals(other.placements, placements);

  @override
  int get hashCode =>
      Object.hash(seat, kind, score, exchanged, Object.hashAll(placements));

  @override
  String toString() =>
      'LastMove(seat: $seat, kind: ${kind.name}, placements: $placements, '
      'score: $score, exchanged: $exchanged)';
}

/// How an ended game came out.
@immutable
class GameOutcome {
  const GameOutcome({
    required this.finalScores,
    required this.winners,
    this.wentOut,
    this.resigned,
  });

  /// One score per seat, in seat order.
  final List<int> finalScores;

  /// The seats that won; more than one is a shared win.
  final List<int> winners;

  /// The seat that played its last tile, if the game ended that way.
  final int? wentOut;

  /// The seat that resigned, if the game ended that way.
  final int? resigned;

  @override
  bool operator ==(Object other) =>
      other is GameOutcome &&
      other.wentOut == wentOut &&
      other.resigned == resigned &&
      listEquals(other.finalScores, finalScores) &&
      listEquals(other.winners, winners);

  @override
  int get hashCode => Object.hash(
    wentOut,
    resigned,
    Object.hashAll(finalScores),
    Object.hashAll(winners),
  );

  @override
  String toString() =>
      'GameOutcome(finalScores: $finalScores, winners: $winners, '
      'wentOut: $wentOut, resigned: $resigned)';
}
