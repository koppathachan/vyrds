import 'package:flutter/foundation.dart';

/// One seat at the table. A [name] of null means the name is unknown.
@immutable
class SeatView {
  const SeatView({this.name, this.score = 0, this.joined = true});

  final String? name;
  final int score;
  final bool joined;

  @override
  bool operator ==(Object other) =>
      other is SeatView &&
      other.name == name &&
      other.score == score &&
      other.joined == joined;

  @override
  int get hashCode => Object.hash(name, score, joined);

  @override
  String toString() => 'SeatView(name: $name, score: $score, joined: $joined)';
}
