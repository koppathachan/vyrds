import 'models/refusal.dart';
import 'models/ruleset.dart';

/// Every text the widget shows or gives to a screen reader. English only.
abstract final class VyrdsStrings {
  static const String loading = 'Loading the game…';
  static const String waitingForPlayers = 'Waiting for players';
  static const String watching = 'You are watching this game';
  static const String gameOver = 'Game over';
  static const String yourTurn = 'Your turn';
  static const String you = 'You';
  static const String openSeat = 'Open seat';

  static const String play = 'Play';
  static const String recall = 'Recall';
  static const String shuffle = 'Shuffle';
  static const String exchange = 'Exchange';
  static const String pass = 'Pass';
  static const String resign = 'Resign';
  static const String cancel = 'Cancel';
  static const String dismiss = 'Dismiss';

  static const String dragHint = 'Drag tiles from your rack to the board';
  static const String checking = 'Checking…';
  static const String sending = 'Sending…';
  static const String readyToPlay = 'Ready to play';
  static const String wordsNotChecked =
      'The words will be checked when the move is played.';

  static const String passTitle = 'Pass this turn?';
  static const String passBody = 'You place no tiles and score nothing.';
  static const String resignTitle = 'Resign the game?';
  static const String resignBody = 'The game ends at once and cannot go on.';
  static const String exchangeTitle = 'Exchange tiles';
  static const String exchangeBody =
      'Tap the tiles to put back in the bag. You draw as many new ones and '
      'your turn ends.';
  static const String blankTitle = 'Which letter is this blank?';

  static const String finalScores = 'Final scores';
  static const String noWinner = 'Nobody won';

  static const String rackLabel = 'Your rack';
  static const String blankTile = 'Blank tile';
  static const String emptyRackPlace = 'Empty place in the rack';
  static const String centreCell = 'centre';
  static const String letterMultiplier = 'letter multiplier';
  static const String wordMultiplier = 'word multiplier';
  static const String allTilesBonus = 'all-tiles bonus';

  /// The name of a seat on screen: its name, or its number when unknown.
  static String seatName(String? name, int index) =>
      name ?? 'Player ${index + 1}';

  static String turnOf(String name) => '$name’s turn';

  static String waitingFor(String name) => 'Waiting for $name to move';

  static String bag(int count) => 'Bag $count';

  static String bagLabel(int count) =>
      count == 1 ? '1 tile in the bag' : '$count tiles in the bag';

  static String points(int score) => score == 1 ? '1 point' : '$score points';

  static String previewScore(int score, List<String> words) => words.isEmpty
      ? points(score)
      : '${points(score)} for ${words.join(', ')}';

  static String exchangeConfirm(int count) =>
      count == 0 ? exchange : '$exchange $count';

  static String wins(String name) => '$name wins';

  static String sharedWin(List<String> names) =>
      '${_joined(names)} share the win';

  static String resigned(String name) => '$name resigned';

  static String wentOut(String name) => '$name played their last tile';

  static String seatLabel({
    required String name,
    required int score,
    required bool isYou,
    required bool toMove,
  }) => [name, if (isYou) you, points(score), if (toMove) 'to move'].join(', ');

  static String tileLabel(String letter, int? points) => points == null
      ? '$letter, blank'
      : '$letter, ${VyrdsStrings.points(points)}';

  static String waitingTileLabel(String letter) =>
      '$letter, not played yet. Tap to take it back';

  static String cellLabel(int row, int col) =>
      'Row ${row + 1}, column ${col + 1}';

  /// The short mark drawn on a bonus cell, such as `2×L` or `3×W`.
  static String bonusMark(CellBonusView bonus) => [
    if (bonus.letter > 1) '${bonus.letter}×L',
    if (bonus.word > 1) '${bonus.word}×W',
  ].join('\n');

  static String bonusLabel(CellBonusView bonus) => [
    if (bonus.letter > 1) '$letterMultiplier ${bonus.letter}',
    if (bonus.word > 1) '$wordMultiplier ${bonus.word}',
  ].join(', ');

  static String withAllTilesBonus(int points) =>
      'This includes the $allTilesBonus of $points.';

  static String _joined(List<String> names) => names.length < 2
      ? names.join()
      : '${names.sublist(0, names.length - 1).join(', ')} and ${names.last}';
}

/// The reason of [refusal] as a sentence a player can read.
String describeRefusal(MoveRefusal refusal) {
  final word = refusal.word;
  return switch (refusal.reason) {
    MoveRefusalReason.notStarted => 'The game has not started yet',
    MoveRefusalReason.gameOver => 'The game is over',
    MoveRefusalReason.notYourTurn => 'It is not your turn',
    MoveRefusalReason.stale => 'The board has changed. Look again and retry',
    MoveRefusalReason.noTiles => 'Put at least one tile on the board',
    MoveRefusalReason.offBoard => 'A tile is off the board',
    MoveRefusalReason.occupied => 'A tile is on a cell that is taken',
    MoveRefusalReason.duplicateCell => 'Two tiles are on the same cell',
    MoveRefusalReason.notOneLine => 'The tiles must be in one row or column',
    MoveRefusalReason.gap => 'The tiles must form one word with no gap',
    MoveRefusalReason.missesCentre => 'The first word must cover the centre',
    MoveRefusalReason.firstMoveTooShort =>
      'The first word needs at least two letters',
    MoveRefusalReason.notConnected =>
      'The tiles must touch a tile already on the board',
    MoveRefusalReason.unknownLetter => 'A tile has a letter this game lacks',
    MoveRefusalReason.noWordFormed => 'The tiles do not form a word',
    MoveRefusalReason.notAWord =>
      word == null || word.isEmpty
          ? 'A word is not an allowed word'
          : '$word is not an allowed word',
    MoveRefusalReason.tooManyTiles => 'That is more tiles than a rack holds',
    MoveRefusalReason.notInRack => 'A tile is not in your rack',
    MoveRefusalReason.exchangeEmpty => 'Choose at least one tile to exchange',
    MoveRefusalReason.bagTooLow => 'The bag has too few tiles for an exchange',
    MoveRefusalReason.malformed => 'The move could not be read',
    MoveRefusalReason.linkFailed => 'The game could not be reached. Try again',
    MoveRefusalReason.unknown =>
      refusal.detail.isEmpty ? 'The move did not go through' : refusal.detail,
  };
}
