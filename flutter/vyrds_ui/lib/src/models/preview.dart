import 'package:flutter/foundation.dart';

import 'refusal.dart';

/// One word a move would form, with its score.
@immutable
class PreviewWord {
  const PreviewWord({required this.word, required this.score});

  final String word;
  final int score;

  @override
  bool operator ==(Object other) =>
      other is PreviewWord && other.word == word && other.score == score;

  @override
  int get hashCode => Object.hash(word, score);

  @override
  String toString() => 'PreviewWord($word, $score)';
}

/// What a move would give if it were played now. A [refusal] of null means
/// the move would be accepted.
@immutable
class MovePreview {
  const MovePreview({
    this.score,
    this.words = const [],
    this.wordsChecked = true,
    this.refusal,
  });

  final int? score;
  final List<PreviewWord> words;

  /// False when the words were not looked up in a word list.
  final bool wordsChecked;
  final MoveRefusal? refusal;

  @override
  bool operator ==(Object other) =>
      other is MovePreview &&
      other.score == score &&
      other.wordsChecked == wordsChecked &&
      other.refusal == refusal &&
      listEquals(other.words, words);

  @override
  int get hashCode =>
      Object.hash(score, wordsChecked, refusal, Object.hashAll(words));

  @override
  String toString() =>
      'MovePreview(score: $score, words: $words, '
      'wordsChecked: $wordsChecked, refusal: $refusal)';
}

/// The answer to a move. A [refusal] of null means the move was accepted.
@immutable
class MoveResult {
  const MoveResult({this.refusal});

  final MoveRefusal? refusal;

  bool get accepted => refusal == null;

  @override
  bool operator ==(Object other) =>
      other is MoveResult && other.refusal == refusal;

  @override
  int get hashCode => refusal.hashCode;

  @override
  String toString() => 'MoveResult(${refusal ?? 'accepted'})';
}
