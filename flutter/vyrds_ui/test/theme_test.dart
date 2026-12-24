import 'dart:io';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

const VyrdsTheme _theme = VyrdsTheme.standard;

double _hue(Color colour) => HSLColor.fromColor(colour).hue;

bool _isRedToPink(double hue) => hue >= 320 || hue <= 25;

bool _isBlue(double hue) => hue >= 190 && hue <= 265;

/// A cream or a wood colour: a hue from orange to yellow that is not dark
/// and not grey.
bool _isLightYellowBrown(Color colour) {
  final hsl = HSLColor.fromColor(colour);
  return hsl.hue >= 20 &&
      hsl.hue <= 70 &&
      hsl.lightness > 0.45 &&
      hsl.saturation > 0.15;
}

void main() {
  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('no bonus colour is a red, a pink or a blue', () {
    expect(_theme.bonusColours, hasLength(4));
    expect(_theme.bonusColours.toSet(), hasLength(4));
    for (final colour in _theme.bonusColours) {
      final hue = _hue(colour);
      expect(_isRedToPink(hue), isFalse, reason: '$colour has hue $hue');
      expect(_isBlue(hue), isFalse, reason: '$colour has hue $hue');
      expect(HSLColor.fromColor(colour).saturation, greaterThan(0.3));
    }
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the letter multipliers are teal-green, the word multipliers amber '
      'and violet', () {
    expect(_hue(_theme.letterMultiplier2), inInclusiveRange(150, 180));
    expect(_hue(_theme.letterMultiplier3), inInclusiveRange(150, 180));
    expect(
      HSLColor.fromColor(_theme.letterMultiplier2).lightness,
      greaterThan(HSLColor.fromColor(_theme.letterMultiplier3).lightness),
    );
    expect(_hue(_theme.wordMultiplier2), inInclusiveRange(30, 50));
    expect(_hue(_theme.wordMultiplier3), inInclusiveRange(268, 290));
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the tile face is graphite, not a light yellow-brown', () {
    final face = HSLColor.fromColor(_theme.tileFace);

    expect(_isLightYellowBrown(_theme.tileFace), isFalse);
    expect(face.lightness, lessThan(0.3));
    expect(face.saturation, lessThan(0.15));
    expect(_isLightYellowBrown(const Color(0xFFF2E2B8)), isTrue);
    expect(_isLightYellowBrown(const Color(0xFFC9A26B)), isTrue);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the letter of a tile is pale on its face', () {
    expect(HSLColor.fromColor(_theme.tileLetter).lightness, greaterThan(0.85));
    expect(_theme.tileLetterStyle(40).color, _theme.tileLetter);
    expect(_theme.tilePointsStyle(40).color, _theme.tilePoints);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the letter of a blank is drawn in outline', () {
    final style = _theme.blankLetterStyle(40);

    expect(style.foreground?.style, PaintingStyle.stroke);
    expect(style.foreground?.color.toARGB32(), _theme.tileLetter.toARGB32());
    expect(_theme.tileLetterStyle(40).foreground, isNull);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the board is a deep ink green on a darker ground', () {
    final cell = HSLColor.fromColor(_theme.cell);
    final ground = HSLColor.fromColor(_theme.boardGround);

    expect(cell.hue, inInclusiveRange(140, 180));
    expect(cell.lightness, lessThan(0.25));
    expect(ground.lightness, lessThan(cell.lightness));
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('a waiting tile has a brighter edge than a played one', () {
    final waiting = _theme.tileEdgeColour(waiting: true, lastMove: false);
    final played = _theme.tileEdgeColour(waiting: false, lastMove: false);
    final last = _theme.tileEdgeColour(waiting: false, lastMove: true);

    expect(waiting, _theme.waitingEdge);
    expect(waiting.computeLuminance(), greaterThan(0.7));
    expect(waiting.computeLuminance(), greaterThan(last.computeLuminance()));
    expect(last.computeLuminance(), greaterThan(played.computeLuminance()));
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('a cell takes the colour of its multiplier', () {
    expect(_theme.cellColour(const CellBonusView()), _theme.cell);
    expect(
      _theme.cellColour(const CellBonusView(letter: 2)),
      _theme.letterMultiplier2,
    );
    expect(
      _theme.cellColour(const CellBonusView(letter: 3)),
      _theme.letterMultiplier3,
    );
    expect(
      _theme.cellColour(const CellBonusView(word: 2)),
      _theme.wordMultiplier2,
    );
    expect(
      _theme.cellColour(const CellBonusView(word: 3)),
      _theme.wordMultiplier3,
    );
    expect(
      _theme.cellColour(const CellBonusView(letter: 2, word: 2)),
      _theme.wordMultiplier2,
    );
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('two themes with the same colours are equal', () {
    expect(const VyrdsTheme(), VyrdsTheme.standard);
    expect(const VyrdsTheme().hashCode, VyrdsTheme.standard.hashCode);
    expect(
      const VyrdsTheme(tileFace: Color(0xFF202020)),
      isNot(VyrdsTheme.standard),
    );
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('only the theme file names a colour', () {
    final literal = RegExp(r'\bColors\.|\bColor(\.\w+)?\(|\bHSLColor\b');
    for (final file in Directory('lib').listSync(recursive: true)) {
      if (file is! File || file.path.endsWith('theme.dart')) continue;
      expect(
        literal.hasMatch(file.readAsStringSync()),
        isFalse,
        reason: '${file.path} names a colour of its own',
      );
    }
  });
}
