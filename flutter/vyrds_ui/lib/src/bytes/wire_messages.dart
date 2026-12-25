/// The layout of the `vyrds.v1` messages the widget reads and writes: a
/// ruleset, a view, a refusal and a preview in, a move out. The field
/// numbers are those of `proto/vyrds/v1/game.proto`.
///
/// Bytes from outside are untrusted: bytes that are not the message, or a
/// message that cannot be the game, throw a [FormatException]. No message
/// of one names a tile of the rack.
library;

import 'dart:typed_data';

import '../models/moves.dart';
import '../models/preview.dart';
import '../models/refusal.dart';
import '../models/ruleset.dart';
import '../models/seat.dart';
import '../models/snapshot.dart';
import '../models/tiles.dart';
import 'wire.dart';

/// Reads a seat's name from the bytes its view carries. Null is unknown.
typedef SeatNameReader = String? Function(int seat, Uint8List name);

const int _minSeats = 2;
const int _maxSeats = 4;

/// The `Ruleset` message as the numbers the screen draws with.
RulesetView decodeRuleset(Uint8List bytes) {
  final board = <List<CellBonusView>>[];
  final letterPoints = <String, int>{};
  var rackSize = 0;
  var allTilesBonus = 0;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        board.add([
          for (final cell in readFields(field.bytes))
            if (cell.number == 1) _cellBonus(cell.bytes),
        ]);
      case 2:
        var letter = '';
        var points = 0;
        for (final part in readFields(field.bytes)) {
          switch (part.number) {
            case 1:
              letter = part.text;
            case 3:
              points = part.uint32;
          }
        }
        letterPoints[_oneLetter(letter)] = points;
      case 4:
        rackSize = field.uint32;
      case 5:
        allTilesBonus = field.uint32;
    }
  }
  if (board.isEmpty || board.first.isEmpty) {
    throw const FormatException('the ruleset has no board');
  }
  if (board.any((row) => row.length != board.first.length)) {
    throw const FormatException('the rows of the board differ in length');
  }
  if (letterPoints.isEmpty) {
    throw const FormatException('the ruleset has no letters');
  }
  return RulesetView(
    board: board,
    letterPoints: letterPoints,
    rackSize: rackSize,
    allTilesBonus: allTilesBonus,
  );
}

/// The `GameView` message as a snapshot of the game with [ruleset]. Each
/// joined seat's name comes from [nameOf]; without it every name is unknown.
/// A view read for a watcher is marked so, and its `seat` is not checked.
GameSnapshot decodeView(
  Uint8List bytes, {
  required RulesetView ruleset,
  SeatNameReader? nameOf,
  bool watching = false,
}) {
  var state = 0;
  var seat = 0;
  final seats = <SeatView>[];
  final board = <BoardTile>[];
  final rack = <RackTile>[];
  var bagCount = 0;
  var toMove = 0;
  var moveNumber = 0;
  Uint8List? lastRecord;
  Uint8List? resultBytes;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 2:
        state = field.uint32;
      case 3:
        seat = field.uint32;
      case 4:
        seats.add(_seat(field.bytes, seats.length, nameOf));
      case 5:
        final placement = _placement(field.bytes);
        board.add(
          BoardTile(
            row: placement.row,
            col: placement.col,
            letter: placement.letter,
            isBlank: placement.isBlank,
          ),
        );
      case 6:
        rack.add(_rackTile(field.bytes));
      case 7:
        bagCount = field.uint32;
      case 8:
        toMove = field.uint32;
      case 9:
        moveNumber = field.uint32;
      case 10:
        lastRecord = field.bytes;
      case 11:
        resultBytes = field.bytes;
    }
  }

  final phase = switch (state) {
    1 => GamePhase.waiting,
    2 => GamePhase.active,
    3 => GamePhase.ended,
    _ => throw FormatException('the view names the unknown state $state'),
  };
  if (seats.length < _minSeats || seats.length > _maxSeats) {
    throw FormatException('the view shows ${seats.length} seats');
  }
  void checkSeat(int number, String field) {
    if (number >= seats.length) {
      throw FormatException('the view names seat $number in $field');
    }
  }

  if (!watching) checkSeat(seat, 'seat');
  checkSeat(toMove, 'to_move');
  final taken = <(int, int)>{};
  for (final tile in board) {
    if (!ruleset.contains(tile.row, tile.col)) {
      throw const FormatException('the view has a tile off the board');
    }
    if (!taken.add((tile.row, tile.col))) {
      throw const FormatException('the view has two tiles on one cell');
    }
  }
  if (rack.length > ruleset.rackSize) {
    throw FormatException('the rack of the view holds ${rack.length} tiles');
  }
  for (final tile in rack) {
    final letter = tile.letter;
    if (letter != null && ruleset.pointsOf(letter) == null) {
      throw const FormatException('the rack holds a letter the ruleset lacks');
    }
  }
  final lastMove = lastRecord == null ? null : _lastMove(lastRecord);
  if (lastMove != null) checkSeat(lastMove.seat, 'history');
  final result = resultBytes == null ? null : _result(resultBytes);
  if ((phase == GamePhase.ended) != (result != null)) {
    throw const FormatException('the state and the result of the view differ');
  }
  if (result != null) {
    if (result.finalScores.length != seats.length) {
      throw const FormatException('the result has not one score per seat');
    }
    for (final winner in result.winners) {
      checkSeat(winner, 'winners');
    }
    final wentOut = result.wentOut;
    if (wentOut != null) checkSeat(wentOut, 'went_out');
    final resigned = result.resigned;
    if (resigned != null) checkSeat(resigned, 'resigned');
  }

  return GameSnapshot(
    ruleset: ruleset,
    phase: phase,
    seat: seat,
    seats: seats,
    board: board,
    rack: rack,
    bagCount: bagCount,
    toMove: toMove,
    moveNumber: moveNumber,
    lastMove: lastMove,
    result: result,
    watching: watching,
  );
}

/// The `MoveRefusal` message. A reason this package does not know is
/// unknown, and its sentence is kept.
MoveRefusal decodeRefusal(Uint8List bytes) {
  var reason = 0;
  var word = '';
  int? row;
  int? col;
  var detail = '';
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        reason = field.uint32;
      case 2:
        word = field.text;
      case 3:
        row = field.uint32;
      case 4:
        col = field.uint32;
      case 5:
        detail = field.text;
    }
  }
  return MoveRefusal(
    reason: reason > 0 && reason <= _reasons.length
        ? _reasons[reason - 1]
        : MoveRefusalReason.unknown,
    word: word.isEmpty ? null : word,
    row: row,
    col: col,
    detail: detail,
  );
}

/// The `MovePreview` message.
MovePreview decodePreview(Uint8List bytes) {
  final words = <PreviewWord>[];
  var score = 0;
  var wordsChecked = false;
  MoveRefusal? refusal;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        final word = _scoredWord(field.bytes);
        words.add(PreviewWord(word: word.word, score: word.score));
      case 2:
        score = field.uint32;
      case 3:
        wordsChecked = field.boolean;
      case 4:
        refusal = decodeRefusal(field.bytes);
    }
  }
  if (refusal != null) return MovePreview(refusal: refusal);
  return MovePreview(score: score, words: words, wordsChecked: wordsChecked);
}

/// The `Move` message of a placement.
Uint8List encodePlace(List<TilePlacement> placements) {
  final place = WireWriter();
  for (final placement in placements) {
    place.message(
      1,
      (WireWriter()
            ..uint32(1, placement.row)
            ..uint32(2, placement.col)
            ..text(3, placement.letter)
            ..boolean(4, value: placement.isBlank))
          .done(),
    );
  }
  return (WireWriter()..message(1, place.done())).done();
}

/// The `Move` message of an exchange of [tiles].
Uint8List encodeExchange(List<RackTile> tiles) {
  final exchange = WireWriter();
  for (final tile in tiles) {
    exchange.message(
      1,
      (WireWriter()
            ..text(1, tile.letter ?? '')
            ..boolean(2, value: tile.isBlank))
          .done(),
    );
  }
  return (WireWriter()..message(2, exchange.done())).done();
}

/// The `Move` message of a pass.
Uint8List encodePass() => (WireWriter()..message(3, Uint8List(0))).done();

/// The `Move` message of a resignation.
Uint8List encodeResign() => (WireWriter()..message(4, Uint8List(0))).done();

/// The reasons of `MoveRefusalReason`, from the value 1 on.
const List<MoveRefusalReason> _reasons = [
  MoveRefusalReason.notStarted,
  MoveRefusalReason.gameOver,
  MoveRefusalReason.notYourTurn,
  MoveRefusalReason.stale,
  MoveRefusalReason.noTiles,
  MoveRefusalReason.offBoard,
  MoveRefusalReason.occupied,
  MoveRefusalReason.duplicateCell,
  MoveRefusalReason.notOneLine,
  MoveRefusalReason.gap,
  MoveRefusalReason.missesCentre,
  MoveRefusalReason.firstMoveTooShort,
  MoveRefusalReason.notConnected,
  MoveRefusalReason.unknownLetter,
  MoveRefusalReason.noWordFormed,
  MoveRefusalReason.notAWord,
  MoveRefusalReason.tooManyTiles,
  MoveRefusalReason.notInRack,
  MoveRefusalReason.exchangeEmpty,
  MoveRefusalReason.bagTooLow,
  MoveRefusalReason.malformed,
];

String _oneLetter(String text) {
  if (text.runes.length != 1) {
    throw const FormatException('a letter is not one character');
  }
  return text;
}

CellBonusView _cellBonus(Uint8List bytes) {
  var letter = 0;
  var word = 0;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        letter = field.uint32;
      case 2:
        word = field.uint32;
    }
  }
  if (letter < 1 || word < 1) {
    throw const FormatException('a cell has a multiplier below 1');
  }
  return CellBonusView(letter: letter, word: word);
}

SeatView _seat(Uint8List bytes, int index, SeatNameReader? nameOf) {
  var joined = false;
  var name = Uint8List(0);
  var score = 0;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        joined = field.boolean;
      case 2:
        name = field.bytes;
      case 3:
        score = field.int32;
    }
  }
  return SeatView(
    name: joined && nameOf != null ? nameOf(index, name) : null,
    score: score,
    joined: joined,
  );
}

TilePlacement _placement(Uint8List bytes) {
  var row = 0;
  var col = 0;
  var letter = '';
  var blank = false;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        row = field.uint32;
      case 2:
        col = field.uint32;
      case 3:
        letter = field.text;
      case 4:
        blank = field.boolean;
    }
  }
  return TilePlacement(
    row: row,
    col: col,
    letter: _oneLetter(letter),
    isBlank: blank,
  );
}

RackTile _rackTile(Uint8List bytes) {
  var letter = '';
  var blank = false;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        letter = field.text;
      case 2:
        blank = field.boolean;
    }
  }
  if (!blank) return RackTile(letter: _oneLetter(letter));
  if (letter.isNotEmpty) {
    throw const FormatException('a blank of the rack carries a letter');
  }
  return const RackTile();
}

({String word, int score}) _scoredWord(Uint8List bytes) {
  var word = '';
  var score = 0;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        word = field.text;
      case 5:
        score = field.uint32;
    }
  }
  return (word: word, score: score);
}

LastMove _lastMove(Uint8List bytes) {
  var seat = 0;
  MoveKind? kind;
  var placements = const <TilePlacement>[];
  var score = 0;
  var exchanged = 0;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        seat = field.uint32;
      case 2:
        kind = MoveKind.place;
        final placed = <TilePlacement>[];
        for (final part in readFields(field.bytes)) {
          switch (part.number) {
            case 1:
              placed.add(_placement(part.bytes));
            case 3:
              score = part.uint32;
          }
        }
        placements = placed;
      case 3:
        kind = MoveKind.exchange;
        for (final part in readFields(field.bytes)) {
          if (part.number == 1) exchanged = part.uint32;
        }
      case 4:
        kind = MoveKind.pass;
      case 5:
        kind = MoveKind.resign;
    }
  }
  if (kind == null) {
    throw const FormatException('the last move of the view has no kind');
  }
  return LastMove(
    seat: seat,
    kind: kind,
    placements: kind == MoveKind.place ? placements : const [],
    score: kind == MoveKind.place ? score : 0,
    exchanged: kind == MoveKind.exchange ? exchanged : 0,
  );
}

GameOutcome _result(Uint8List bytes) {
  final finalScores = <int>[];
  final winners = <int>[];
  int? wentOut;
  int? resigned;
  for (final field in readFields(bytes)) {
    switch (field.number) {
      case 1:
        finalScores.addAll(field.int32s);
      case 2:
        winners.addAll(field.uint32s);
      case 3:
        wentOut = field.uint32;
      case 4:
        resigned = field.uint32;
    }
  }
  return GameOutcome(
    finalScores: finalScores,
    winners: winners,
    wentOut: wentOut,
    resigned: resigned,
  );
}
