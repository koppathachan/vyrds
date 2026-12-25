import 'dart:convert';
import 'dart:typed_data';

import 'package:vyrds_ui/src/bytes/wire.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import 'fixtures.dart';

/// Messages of the wire contract built by hand for tests, field by field,
/// so that a test can make a view the Rust fixtures do not hold.

const Map<String, (int, int)> _multipliers = {
  '.': (1, 1),
  'l': (2, 1),
  'L': (3, 1),
  'w': (1, 2),
  'W': (1, 3),
};

Uint8List _message(void Function(WireWriter writer) write) {
  final writer = WireWriter();
  write(writer);
  return writer.done();
}

/// A `Ruleset` message with the board of [rows] and the classic letters.
Uint8List rulesetBytes([List<String> rows = classicRows]) => _message((writer) {
  for (final row in rows) {
    writer.message(
      1,
      _message((cells) {
        for (final symbol in row.split('')) {
          final (letter, word) = _multipliers[symbol]!;
          cells.message(
            1,
            _message(
              (cell) => cell
                ..uint32(1, letter)
                ..uint32(2, word),
            ),
          );
        }
      }),
    );
  }
  for (final entry in classicLetterPoints.entries) {
    writer.message(
      2,
      _message(
        (letter) => letter
          ..text(1, entry.key)
          ..uint32(2, 1)
          ..uint32(3, entry.value),
      ),
    );
  }
  writer
    ..uint32(3, 2)
    ..uint32(4, 7)
    ..uint32(5, 50);
});

/// A `Seat` message. The name is the plain bytes of [name].
Uint8List seatBytes(String name, {int score = 0, bool joined = true}) =>
    _message(
      (writer) => writer
        ..boolean(1, value: joined)
        ..message(2, utf8.encode(name))
        ..uint32(3, score),
    );

Uint8List placementBytes(TilePlacement placement) => _message(
  (writer) => writer
    ..uint32(1, placement.row)
    ..uint32(2, placement.col)
    ..text(3, placement.letter)
    ..boolean(4, value: placement.isBlank),
);

/// A `MoveRecord` message of a placement by [seat].
Uint8List placeRecordBytes(
  int seat,
  List<TilePlacement> placements, {
  int score = 0,
}) => _message(
  (writer) => writer
    ..uint32(1, seat)
    ..message(
      2,
      _message((place) {
        for (final placement in placements) {
          place.message(1, placementBytes(placement));
        }
        place.uint32(3, score);
      }),
    ),
);

/// A `GameView` message of a two-seat game. `?` in [rack] is a blank.
Uint8List viewBytes({
  int state = 2,
  int seat = 0,
  List<Uint8List>? seats,
  List<TilePlacement> board = const [],
  String rack = 'HELLO?Q',
  int bagCount = 86,
  int toMove = 0,
  int moveNumber = 0,
  List<Uint8List> history = const [],
}) => _message((writer) {
  writer
    ..message(1, Uint8List.fromList(List.filled(16, 0xA1)))
    ..uint32(2, state)
    ..uint32(3, seat);
  for (final one in seats ?? [seatBytes('Asha'), seatBytes('Ben')]) {
    writer.message(4, one);
  }
  for (final placement in board) {
    writer.message(5, placementBytes(placement));
  }
  for (final letter in rack.split('')) {
    writer.message(
      6,
      _message(
        (tile) => tile
          ..text(1, letter == '?' ? '' : letter)
          ..boolean(2, value: letter == '?'),
      ),
    );
  }
  writer
    ..uint32(7, bagCount)
    ..uint32(8, toMove)
    ..uint32(9, moveNumber);
  for (final record in history) {
    writer.message(10, record);
  }
});

/// A `MoveRefusal` message.
Uint8List refusalBytes(int reason, {String word = '', String detail = ''}) =>
    _message(
      (writer) => writer
        ..uint32(1, reason)
        ..text(2, word)
        ..text(5, detail),
    );

/// A `MovePreview` message of words with their scores.
Uint8List previewBytes(
  Map<String, int> words, {
  required int score,
  bool wordsChecked = true,
}) => _message((writer) {
  for (final entry in words.entries) {
    writer.message(
      1,
      _message(
        (word) => word
          ..text(1, entry.key)
          ..uint32(5, entry.value),
      ),
    );
  }
  writer
    ..uint32(2, score)
    ..boolean(3, value: wordsChecked);
});
