import 'dart:typed_data';

import 'package:vyrds_ui_example/src/rust/api/values.dart' as wire;

/// A board of 15 rows of 15 cells whose centre doubles a word and whose
/// first cell triples a letter, with the points of a few letters.
wire.Ruleset wireRuleset() => wire.Ruleset(
  cols: 15,
  cells: [
    for (var place = 0; place < 15 * 15; place++)
      switch (place) {
        0 => const wire.CellBonus(letter: 3, word: 1),
        112 => const wire.CellBonus(letter: 1, word: 2),
        _ => const wire.CellBonus(letter: 1, word: 1),
      },
  ],
  letters: const [
    wire.LetterPoints(letter: 'A', points: 1),
    wire.LetterPoints(letter: 'C', points: 3),
    wire.LetterPoints(letter: 'T', points: 1),
    wire.LetterPoints(letter: 'X', points: 8),
  ],
  rackSize: 7,
  allTilesBonus: 50,
);

/// A rack from its letters; `?` is a blank.
List<wire.RackTile> wireRack(String letters) => [
  for (final letter in letters.split(''))
    wire.RackTile(letter: letter == '?' ? null : letter),
];

/// A snapshot of a game of two seats as the bridge gives it. By default the
/// game runs and seat 0, this seat, is to move.
wire.Snapshot wireSnapshot({
  wire.Phase phase = wire.Phase.active,
  int seat = 0,
  List<wire.SeatSnapshot> seats = const [
    wire.SeatSnapshot(name: 'Player 1', score: 0, joined: true),
    wire.SeatSnapshot(name: 'Player 2', score: 0, joined: true),
  ],
  List<wire.BoardTile> board = const [],
  String rack = 'CAT?XAA',
  int bagCount = 86,
  int toMove = 0,
  int moveNumber = 0,
  wire.LastMove? lastMove,
  wire.GameResult? result,
}) => wire.Snapshot(
  ruleset: wireRuleset(),
  phase: phase,
  seat: seat,
  seats: seats,
  board: board,
  rack: wireRack(rack),
  bagCount: bagCount,
  toMove: toMove,
  moveNumber: moveNumber,
  lastMove: lastMove,
  result: result,
);

wire.GameResult wireResult({
  required List<int> finalScores,
  required List<int> winners,
  int? wentOut,
  int? resigned,
}) => wire.GameResult(
  finalScores: Int32List.fromList(finalScores),
  winners: Uint32List.fromList(winners),
  wentOut: wentOut,
  resigned: resigned,
);
