import 'package:vyrds_ui/vyrds_ui.dart';

/// The rows of the classic board, copied from the repository's ruleset data:
/// `.` plain, `l` and `L` letter ×2 and ×3, `w` and `W` word ×2 and ×3.
const List<String> classicRows = [
  'W..l...W...l..W',
  '.w...L...L...w.',
  '..w...l.l...w..',
  'l..w...l...w..l',
  '....w.....w....',
  '.L...L...L...L.',
  '..l...l.l...l..',
  'W..l...w...l..W',
  '..l...l.l...l..',
  '.L...L...L...L.',
  '....w.....w....',
  'l..w...l...w..l',
  '..w...l.l...w..',
  '.w...L...L...w.',
  'W..l...W...l..W',
];

const Map<String, int> classicLetterPoints = {
  'A': 1,
  'B': 3,
  'C': 3,
  'D': 2,
  'E': 1,
  'F': 4,
  'G': 2,
  'H': 4,
  'I': 1,
  'J': 8,
  'K': 5,
  'L': 1,
  'M': 3,
  'N': 1,
  'O': 1,
  'P': 3,
  'Q': 10,
  'R': 1,
  'S': 1,
  'T': 1,
  'U': 1,
  'V': 4,
  'W': 4,
  'X': 8,
  'Y': 4,
  'Z': 10,
};

const Map<String, CellBonusView> _legend = {
  '.': CellBonusView(),
  'l': CellBonusView(letter: 2),
  'L': CellBonusView(letter: 3),
  'w': CellBonusView(word: 2),
  'W': CellBonusView(word: 3),
};

/// A ruleset with the board of [rows], the classic letter points, a rack of
/// 7 and an all-tiles bonus of 50.
RulesetView rulesetOf(List<String> rows) => RulesetView(
  board: [
    for (final row in rows)
      [for (final symbol in row.split('')) _legend[symbol]!],
  ],
  letterPoints: classicLetterPoints,
  rackSize: 7,
  allTilesBonus: 50,
);

final RulesetView classicRuleset = rulesetOf(classicRows);

/// A rack from its letters; `?` is a blank.
List<RackTile> rackOf(String letters) => [
  for (final letter in letters.split(''))
    RackTile(letter: letter == '?' ? null : letter),
];

/// The tiles of [word] on the board, from the cell ([row], [col]) to the
/// right, or downwards when [down] is set.
List<BoardTile> wordOnBoard(
  String word,
  int row,
  int col, {
  bool down = false,
}) => [
  for (var index = 0; index < word.length; index++)
    BoardTile(
      row: down ? row + index : row,
      col: down ? col : col + index,
      letter: word[index],
    ),
];

/// A snapshot of a two-seat classic game. By default the game runs, this
/// seat is seat 0 and it is to move with the rack `HELLO?Q`.
GameSnapshot snapshotOf({
  RulesetView? ruleset,
  GamePhase phase = GamePhase.active,
  int seat = 0,
  List<SeatView> seats = const [
    SeatView(name: 'Asha', score: 14),
    SeatView(name: 'Ben', score: 9),
  ],
  List<BoardTile> board = const [],
  String rack = 'HELLO?Q',
  int bagCount = 86,
  int toMove = 0,
  int moveNumber = 0,
  LastMove? lastMove,
  GameOutcome? result,
  bool watching = false,
}) => GameSnapshot(
  ruleset: ruleset ?? classicRuleset,
  phase: phase,
  seat: seat,
  seats: seats,
  board: board,
  rack: rackOf(rack),
  bagCount: bagCount,
  toMove: toMove,
  moveNumber: moveNumber,
  lastMove: lastMove,
  result: result,
  watching: watching,
);
