import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

void main() {
  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a word that is not in the list is named in the reason', () {
    expect(
      describeRefusal(
        const MoveRefusal(reason: MoveRefusalReason.notAWord, word: 'QZX'),
      ),
      'QZX is not an allowed word',
    );
    expect(
      describeRefusal(const MoveRefusal(reason: MoveRefusalReason.notAWord)),
      'A word is not an allowed word',
    );
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a first word off the centre is said in plain words', () {
    expect(
      describeRefusal(
        const MoveRefusal(reason: MoveRefusalReason.missesCentre),
      ),
      'The first word must cover the centre',
    );
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('every reason has a sentence of its own', () {
    final sentences = {
      for (final reason in MoveRefusalReason.values)
        reason: describeRefusal(MoveRefusal(reason: reason)),
    };

    expect(
      sentences.values.toSet(),
      hasLength(MoveRefusalReason.values.length),
    );
    for (final entry in sentences.entries) {
      expect(entry.value, isNotEmpty);
      expect(entry.value, contains(' '), reason: entry.key.name);
      expect(entry.value[0], entry.value[0].toUpperCase());
    }
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('an unknown reason shows what the backend said', () {
    expect(
      describeRefusal(
        const MoveRefusal(
          reason: MoveRefusalReason.unknown,
          detail: 'The table is closed',
        ),
      ),
      'The table is closed',
    );
  });

  // spec: game-widget/the-board-and-the-rack-are-drawn-from-a-snapshot
  test('a seat with no name is called by its number', () {
    expect(VyrdsStrings.seatName(null, 1), 'Player 2');
    expect(VyrdsStrings.seatName('Ben', 1), 'Ben');
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('bonus cells are marked as letter and word multipliers', () {
    expect(VyrdsStrings.bonusMark(const CellBonusView(letter: 2)), '2×L');
    expect(VyrdsStrings.bonusMark(const CellBonusView(letter: 3)), '3×L');
    expect(VyrdsStrings.bonusMark(const CellBonusView(word: 2)), '2×W');
    expect(VyrdsStrings.bonusMark(const CellBonusView(word: 3)), '3×W');
    expect(VyrdsStrings.bonusMark(const CellBonusView()), '');
    expect(
      VyrdsStrings.bonusLabel(const CellBonusView(letter: 2)),
      'letter multiplier 2',
    );
    expect(
      VyrdsStrings.bonusLabel(const CellBonusView(word: 3)),
      'word multiplier 3',
    );
    expect(VyrdsStrings.allTilesBonus, 'all-tiles bonus');
  });

  // spec: game-widget/the-game-screen-follows-the-backend
  test('a win and a shared win are told apart', () {
    expect(VyrdsStrings.wins('Asha'), 'Asha wins');
    expect(
      VyrdsStrings.sharedWin(['Asha', 'Ben']),
      'Asha and Ben share the win',
    );
    expect(
      VyrdsStrings.sharedWin(['Asha', 'Ben', 'Player 3']),
      'Asha, Ben and Player 3 share the win',
    );
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  test('a score is written with its words', () {
    expect(VyrdsStrings.previewScore(1, const []), '1 point');
    expect(VyrdsStrings.previewScore(14, const []), '14 points');
    expect(
      VyrdsStrings.previewScore(14, const ['HELLO', 'HE']),
      '14 points for HELLO, HE',
    );
  });
}
