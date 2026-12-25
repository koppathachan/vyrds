import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/bytes/wire.dart';
import 'package:vyrds_ui/src/bytes/wire_messages.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fixtures.dart';
import '../support/wire_builders.dart';

Uint8List bytesOf(List<int> values) => Uint8List.fromList(values);

void main() {
  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a message is read field by field', () {
    final fields = readFields(
      bytesOf([0x08, 0x96, 0x01, 0x12, 0x02, 0x48, 0x49, 0x18, 0x01]),
    );

    expect([for (final field in fields) field.number], [1, 2, 3]);
    expect(fields[0].uint32, 150);
    expect(fields[1].text, 'HI');
    expect(fields[2].boolean, isTrue);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a negative number is read from its ten bytes', () {
    final fields = readFields(
      bytesOf([
        0x18, 0xfc, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01, //
      ]),
    );

    expect(fields.single.int32, -4);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('repeated numbers are read packed and one by one', () {
    final packed = readFields(bytesOf([0x0a, 0x03, 0x1f, 0x00, 0x07]));
    final single = readFields(bytesOf([0x08, 0x1f, 0x08, 0x07]));

    expect(packed.single.uint32s, [31, 0, 7]);
    expect([for (final field in single) ...field.uint32s], [31, 7]);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('fixed-width fields the contract does not use are skipped', () {
    final fields = readFields(
      bytesOf([0x0d, 1, 2, 3, 4, 0x11, 1, 2, 3, 4, 5, 6, 7, 8, 0x18, 0x05]),
    );

    expect(fields.single.number, 3);
    expect(fields.single.uint32, 5);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('bytes that are no message are refused, never read past their end', () {
    const broken = [
      [0x08],
      [0x08, 0x80],
      [0x12, 0x05, 0x41],
      [0x0d, 1, 2],
      [0x00, 0x01],
      [0x0b],
      [0x0c],
      [0x08, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01],
    ];

    for (final bytes in broken) {
      expect(
        () => readFields(bytesOf(bytes)),
        throwsFormatException,
        reason: '$bytes',
      );
    }
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a field read as the wrong kind is refused', () {
    final number = readFields(bytesOf([0x08, 0x01])).single;
    final run = readFields(bytesOf([0x0a, 0x01, 0xff])).single;

    expect(() => number.bytes, throwsFormatException);
    expect(() => run.uint32, throwsFormatException);
    expect(() => run.text, throwsFormatException);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('the writer leaves out a zero, a false and an empty text', () {
    final writer = WireWriter()
      ..uint32(1, 0)
      ..boolean(2, value: false)
      ..text(3, '')
      ..uint32(4, 300)
      ..message(5, Uint8List(0));

    expect(writer.done(), [0x20, 0xac, 0x02, 0x2a, 0x00]);
    expect(() => WireWriter().uint32(1, -1), throwsArgumentError);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a view that cannot be the game is refused', () {
    final ruleset = decodeRuleset(rulesetBytes());
    const off = TilePlacement(row: 15, col: 0, letter: 'A');
    const centre = TilePlacement(row: 7, col: 7, letter: 'A');
    final refused = {
      'an unknown state': viewBytes(state: 9),
      'no state': viewBytes(state: 0),
      'one seat': viewBytes(seats: [seatBytes('Asha')]),
      'five seats': viewBytes(
        seats: [for (var i = 0; i < 5; i++) seatBytes('')],
      ),
      'a seat the game lacks': viewBytes(seat: 2),
      'a turn of a seat the game lacks': viewBytes(toMove: 4),
      'a tile off the board': viewBytes(board: [off]),
      'two tiles on one cell': viewBytes(board: [centre, centre]),
      'a rack that is too large': viewBytes(rack: 'ABCDEFGH'),
      'a rack letter the ruleset lacks': viewBytes(rack: 'É'),
      'a last move by a seat the game lacks': viewBytes(
        history: [
          placeRecordBytes(3, const [centre]),
        ],
      ),
      'an ended game with no result': viewBytes(state: 3),
    };

    for (final entry in refused.entries) {
      expect(
        () => decodeView(entry.value, ruleset: ruleset),
        throwsFormatException,
        reason: entry.key,
      );
    }
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a refusal of a view names no tile of the rack', () {
    final ruleset = decodeRuleset(rulesetBytes());

    for (final view in [viewBytes(rack: 'ZZZZZZZZ'), viewBytes(rack: 'É')]) {
      try {
        decodeView(view, ruleset: ruleset);
        fail('the view was read');
      } on FormatException catch (error) {
        expect(error.message, isNot(contains('Z')));
        expect(error.message, isNot(contains('É')));
      }
    }
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a ruleset that cannot be a board is refused', () {
    final refused = {
      'no rows': rulesetBytes(const []),
      'rows of two lengths': rulesetBytes(const ['...', '..']),
      'no bytes': Uint8List(0),
    };

    for (final entry in refused.entries) {
      expect(
        () => decodeRuleset(entry.value),
        throwsFormatException,
        reason: entry.key,
      );
    }
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('the ruleset bytes give the board and the letter points', () {
    final ruleset = decodeRuleset(rulesetBytes());

    expect(ruleset, classicRuleset);
    expect(ruleset.bonusAt(0, 0), const CellBonusView(word: 3));
    expect(ruleset.pointsOf('Q'), 10);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a reason the package does not know keeps its sentence', () {
    final refusal = decodeRefusal(refusalBytes(77, detail: 'a new rule'));

    expect(
      refusal,
      const MoveRefusal(
        reason: MoveRefusalReason.unknown,
        detail: 'a new rule',
      ),
    );
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('every reason of the wire contract has its value', () {
    final reasons = [
      for (var value = 1; value <= 21; value++)
        decodeRefusal(refusalBytes(value)).reason,
    ];

    expect(reasons, [
      for (final reason in MoveRefusalReason.values)
        if (reason != MoveRefusalReason.linkFailed &&
            reason != MoveRefusalReason.unknown)
          reason,
    ]);
    expect(decodeRefusal(Uint8List(0)).reason, MoveRefusalReason.unknown);
  });
}
