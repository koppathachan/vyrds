import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/bytes/wire.dart';
import 'package:vyrds_ui/src/bytes/wire_messages.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fixtures.dart';

/// The folder a Rust test keeps current: each file is one message as the
/// Rust code encodes it (`crates/table/tests/wire_fixtures.rs`).
const String _folder = 'test/fixtures/wire';

Uint8List _fixture(String name) => File('$_folder/$name.bin').readAsBytesSync();

String? _plainName(int seat, Uint8List name) => utf8.decode(name);

GameSnapshot _view(String name, {bool watching = false}) => decodeView(
  _fixture(name),
  ruleset: classicRuleset,
  nameOf: _plainName,
  watching: watching,
);

const List<TilePlacement> _hel = [
  TilePlacement(row: 7, col: 6, letter: 'H'),
  TilePlacement(row: 7, col: 7, letter: 'E'),
  TilePlacement(row: 7, col: 8, letter: 'L', isBlank: true),
];

const List<BoardTile> _helOnBoard = [
  BoardTile(row: 7, col: 6, letter: 'H'),
  BoardTile(row: 7, col: 7, letter: 'E'),
  BoardTile(row: 7, col: 8, letter: 'L', isBlank: true),
];

void main() {
  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the folder holds the fixtures this test reads, and no other', () {
    final names = [
      for (final file in Directory(_folder).listSync().whereType<File>())
        file.uri.pathSegments.last,
    ]..sort();

    expect(names, [
      'move_exchange.bin',
      'move_pass.bin',
      'move_place.bin',
      'move_place_corner.bin',
      'move_resign.bin',
      'preview_checked.bin',
      'preview_refused.bin',
      'preview_unchecked.bin',
      'refusal_cell.bin',
      'refusal_stale.bin',
      'refusal_word.bin',
      'ruleset.bin',
      'view_active.bin',
      'view_ended.bin',
      'view_public.bin',
      'view_waiting.bin',
    ]);
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the classic ruleset decodes', () {
    final ruleset = decodeRuleset(_fixture('ruleset'));

    expect(ruleset, classicRuleset);
    expect(ruleset.rows, 15);
    expect(ruleset.rackSize, 7);
    expect(ruleset.allTilesBonus, 50);
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the view of a waiting game decodes', () {
    expect(
      _view('view_waiting'),
      GameSnapshot(
        ruleset: classicRuleset,
        phase: GamePhase.waiting,
        seat: 0,
        seats: const [
          SeatView(name: 'Asha'),
          SeatView(joined: false),
        ],
        bagCount: 100,
      ),
    );
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the view of a running game decodes', () {
    expect(
      _view('view_active'),
      GameSnapshot(
        ruleset: classicRuleset,
        phase: GamePhase.active,
        seat: 0,
        seats: const [
          SeatView(name: 'Asha', score: 10),
          SeatView(name: 'Ben'),
        ],
        board: _helOnBoard,
        rack: rackOf('Q?ERTYU'),
        bagCount: 83,
        moveNumber: 2,
        lastMove: const LastMove(
          seat: 1,
          kind: MoveKind.exchange,
          exchanged: 3,
        ),
      ),
    );
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the view without a rack decodes for a watcher', () {
    final seat = _view('view_active');
    final watched = _view('view_public', watching: true);

    expect(watched.rack, isEmpty);
    expect(watched.watching, isTrue);
    expect(watched.board, seat.board);
    expect(watched.seats, seat.seats);
    expect(
      (watched.bagCount, watched.toMove, watched.moveNumber),
      (seat.bagCount, seat.toMove, seat.moveNumber),
    );
    expect(watched.lastMove, seat.lastMove);
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the view of an ended game decodes, with a score below zero', () {
    expect(
      _view('view_ended'),
      GameSnapshot(
        ruleset: classicRuleset,
        phase: GamePhase.ended,
        seat: 1,
        seats: const [
          SeatView(name: 'Asha', score: 31),
          SeatView(name: 'Ben', score: -4),
        ],
        board: _helOnBoard,
        rack: rackOf('Z'),
        moveNumber: 3,
        lastMove: const LastMove(seat: 1, kind: MoveKind.resign),
        result: const GameOutcome(
          finalScores: [31, -4],
          winners: [0],
          resigned: 1,
        ),
      ),
    );
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the refusals decode', () {
    final word = decodeRefusal(_fixture('refusal_word'));
    final cell = decodeRefusal(_fixture('refusal_cell'));
    final stale = decodeRefusal(_fixture('refusal_stale'));

    expect(
      (word.reason, word.word, word.row, word.col),
      (MoveRefusalReason.notAWord, 'QAT', null, null),
    );
    expect(
      (cell.reason, cell.word, cell.row, cell.col),
      (MoveRefusalReason.occupied, null, 7, 7),
    );
    expect(stale.reason, MoveRefusalReason.stale);
    for (final refusal in [word, cell, stale]) {
      expect(refusal.detail, isNotEmpty);
    }
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the previews decode', () {
    final refused = decodePreview(_fixture('preview_refused'));

    expect(
      decodePreview(_fixture('preview_checked')),
      const MovePreview(
        score: 25,
        words: [
          PreviewWord(word: 'HELLO', score: 16),
          PreviewWord(word: 'OX', score: 9),
        ],
      ),
    );
    expect(
      decodePreview(_fixture('preview_unchecked')),
      const MovePreview(
        score: 29,
        words: [PreviewWord(word: 'QZX', score: 29)],
        wordsChecked: false,
      ),
    );
    expect(refused.score, isNull);
    expect(refused.words, isEmpty);
    expect(
      (refused.refusal?.reason, refused.refusal?.row, refused.refusal?.col),
      (MoveRefusalReason.gap, 7, 9),
    );
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('every move encodes to its fixture', () {
    expect(
      encodePlace(const [
        TilePlacement(row: 7, col: 9, letter: 'L'),
        TilePlacement(row: 7, col: 10, letter: 'O', isBlank: true),
      ]),
      _fixture('move_place'),
    );
    expect(
      encodePlace(const [TilePlacement(row: 0, col: 0, letter: 'A')]),
      _fixture('move_place_corner'),
    );
    expect(
      encodeExchange(const [RackTile(letter: 'Q'), RackTile()]),
      _fixture('move_exchange'),
    );
    expect(encodePass(), _fixture('move_pass'));
    expect(encodeResign(), _fixture('move_resign'));
  });

  // spec: game-widget/the-widget-reads-the-bytes-the-rust-code-writes
  test('the last move of a placement decodes from a fixture’s history', () {
    final bytes = _fixture('view_active');
    final placed = readFields(
      bytes,
    ).firstWhere((field) => field.number == 10).bytes;
    final cut = BytesBuilder()
      ..add(bytes)
      ..add((WireWriter()..message(10, placed)).done());

    final snapshot = decodeView(cut.takeBytes(), ruleset: classicRuleset);

    expect(
      snapshot.lastMove,
      const LastMove(
        seat: 0,
        kind: MoveKind.place,
        placements: _hel,
        score: 10,
      ),
    );
  });
}
