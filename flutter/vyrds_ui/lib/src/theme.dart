import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import 'models/ruleset.dart';

/// Every colour and text style of the Vyrds widgets.
///
/// The widgets take their colours from here and from nowhere else. A host
/// that wants another look passes its own theme to the game screen.
@immutable
class VyrdsTheme {
  const VyrdsTheme({
    this.ground = const Color(0xFF07130F),
    this.boardGround = const Color(0xFF030A07),
    this.cell = const Color(0xFF123A2E),
    this.cellHover = const Color(0x66D9FF4A),
    this.letterMultiplier2 = const Color(0xFF7FD6BC),
    this.letterMultiplier3 = const Color(0xFF0E9F7E),
    this.wordMultiplier2 = const Color(0xFFF0A92B),
    this.wordMultiplier3 = const Color(0xFF6B2499),
    this.bonusMarkDark = const Color(0xFF06140F),
    this.bonusMarkPale = const Color(0xFFF3ECFB),
    this.centreRing = const Color(0xFFB9D8CC),
    this.tileFace = const Color(0xFF2B2F33),
    this.tileEdge = const Color(0xFF4A5158),
    this.tileLetter = const Color(0xFFE9F0EC),
    this.tilePoints = const Color(0xFFB4C0BA),
    this.waitingEdge = const Color(0xFFD9FF4A),
    this.lastMoveEdge = const Color(0xFF9BB3A8),
    this.panel = const Color(0xFF0D211A),
    this.panelEdge = const Color(0xFF1F4033),
    this.rackGap = const Color(0xFF16332A),
    this.text = const Color(0xFFE9F0EC),
    this.textMuted = const Color(0xFF93AA9F),
    this.accent = const Color(0xFFD9FF4A),
    this.warning = const Color(0xFFFFC266),
    this.buttonFace = const Color(0xFF1B4638),
    this.buttonText = const Color(0xFFE9F0EC),
    this.buttonPrimaryFace = const Color(0xFFD9FF4A),
    this.buttonPrimaryText = const Color(0xFF07130F),
    this.buttonDisabledFace = const Color(0xFF10261F),
    this.buttonDisabledText = const Color(0xFF5F776D),
    this.buttonPressed = const Color(0x33E9F0EC),
    this.scrim = const Color(0xB3000000),
  });

  static const VyrdsTheme standard = VyrdsTheme();

  /// The screen behind everything.
  final Color ground;

  /// The darker ground the cells stand on; it shows between them.
  final Color boardGround;

  /// A plain cell: deep ink green.
  final Color cell;

  /// Laid over a cell while a dragged tile is above it.
  final Color cellHover;

  /// Letter multiplier ×2: light teal-green.
  final Color letterMultiplier2;

  /// Letter multiplier ×3 and above: strong teal-green.
  final Color letterMultiplier3;

  /// Word multiplier ×2: amber.
  final Color wordMultiplier2;

  /// Word multiplier ×3 and above: deep violet.
  final Color wordMultiplier3;

  /// The mark on a light bonus cell.
  final Color bonusMarkDark;

  /// The mark on a dark bonus cell.
  final Color bonusMarkPale;

  /// The ring of a centre cell that is a plain cell.
  final Color centreRing;

  /// The face of a tile: graphite.
  final Color tileFace;
  final Color tileEdge;
  final Color tileLetter;
  final Color tilePoints;

  /// The bright edge of a tile that waits on the board.
  final Color waitingEdge;

  /// The edge of the tiles of the last move.
  final Color lastMoveEdge;

  /// The table bar, the rack tray, dialogs.
  final Color panel;
  final Color panelEdge;

  /// The place in the rack of a tile that is on the board.
  final Color rackGap;

  final Color text;
  final Color textMuted;

  /// The seat to move, a chosen tile.
  final Color accent;

  /// The reason a move is refused.
  final Color warning;

  final Color buttonFace;
  final Color buttonText;
  final Color buttonPrimaryFace;
  final Color buttonPrimaryText;
  final Color buttonDisabledFace;
  final Color buttonDisabledText;
  final Color buttonPressed;

  /// The veil behind a dialog.
  final Color scrim;

  /// The theme of the nearest [VyrdsThemeScope], or [standard].
  static VyrdsTheme of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<VyrdsThemeScope>()?.theme ??
      standard;

  /// The four bonus colours, in the order ×2 letter, ×3 letter, ×2 word,
  /// ×3 word.
  List<Color> get bonusColours => [
    letterMultiplier2,
    letterMultiplier3,
    wordMultiplier2,
    wordMultiplier3,
  ];

  /// The colour of a cell with [bonus]. A word multiplier wins over a letter
  /// multiplier on the same cell.
  Color cellColour(CellBonusView bonus) {
    if (bonus.word > 1) {
      return bonus.word == 2 ? wordMultiplier2 : wordMultiplier3;
    }
    if (bonus.letter > 1) {
      return bonus.letter == 2 ? letterMultiplier2 : letterMultiplier3;
    }
    return cell;
  }

  /// The colour of the mark and of the centre ring on a cell with [bonus].
  Color markColour(CellBonusView bonus) {
    if (!bonus.isBonus) return centreRing;
    return bonus.word > 2 ? bonusMarkPale : bonusMarkDark;
  }

  Color tileEdgeColour({required bool waiting, required bool lastMove}) {
    if (waiting) return waitingEdge;
    return lastMove ? lastMoveEdge : tileEdge;
  }

  TextStyle tileLetterStyle(double tileSize) => _style(
    colour: tileLetter,
    size: tileSize * 0.6,
    weight: FontWeight.w700,
    height: 1,
  );

  /// The letter of a blank: an outline, not filled.
  TextStyle blankLetterStyle(double tileSize) => TextStyle(
    fontSize: tileSize * 0.6,
    fontWeight: FontWeight.w700,
    height: 1,
    decoration: TextDecoration.none,
    foreground: Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = math.max(0.9, tileSize * 0.035)
      ..color = tileLetter,
  );

  TextStyle tilePointsStyle(double tileSize) => _style(
    colour: tilePoints,
    size: tileSize * 0.27,
    weight: FontWeight.w600,
    height: 1,
  );

  TextStyle bonusMarkStyle(CellBonusView bonus, double cellSize) => _style(
    colour: markColour(bonus),
    size: cellSize * 0.3,
    weight: FontWeight.w700,
    height: 1,
  );

  TextStyle get seatNameStyle =>
      _style(colour: text, size: 14, weight: FontWeight.w600);

  TextStyle get seatScoreStyle =>
      _style(colour: text, size: 20, weight: FontWeight.w700);

  TextStyle get seatNoteStyle =>
      _style(colour: textMuted, size: 11, weight: FontWeight.w500);

  TextStyle get turnStyle =>
      _style(colour: accent, size: 14, weight: FontWeight.w600);

  TextStyle get statusStyle =>
      _style(colour: textMuted, size: 14, weight: FontWeight.w500);

  TextStyle get previewStyle =>
      _style(colour: text, size: 14, weight: FontWeight.w600);

  TextStyle get warningStyle =>
      _style(colour: warning, size: 14, weight: FontWeight.w600);

  TextStyle get messageStyle =>
      _style(colour: text, size: 18, weight: FontWeight.w600);

  TextStyle get buttonStyle =>
      _style(colour: buttonText, size: 14, weight: FontWeight.w600);

  TextStyle get dialogTitleStyle =>
      _style(colour: text, size: 18, weight: FontWeight.w700);

  TextStyle get dialogBodyStyle =>
      _style(colour: textMuted, size: 14, weight: FontWeight.w400);

  static TextStyle _style({
    required Color colour,
    required double size,
    required FontWeight weight,
    double? height,
  }) => TextStyle(
    color: colour,
    fontSize: size,
    fontWeight: weight,
    height: height,
    decoration: TextDecoration.none,
  );

  List<Color> get _colours => [
    ground,
    boardGround,
    cell,
    cellHover,
    letterMultiplier2,
    letterMultiplier3,
    wordMultiplier2,
    wordMultiplier3,
    bonusMarkDark,
    bonusMarkPale,
    centreRing,
    tileFace,
    tileEdge,
    tileLetter,
    tilePoints,
    waitingEdge,
    lastMoveEdge,
    panel,
    panelEdge,
    rackGap,
    text,
    textMuted,
    accent,
    warning,
    buttonFace,
    buttonText,
    buttonPrimaryFace,
    buttonPrimaryText,
    buttonDisabledFace,
    buttonDisabledText,
    buttonPressed,
    scrim,
  ];

  @override
  bool operator ==(Object other) {
    if (identical(this, other)) return true;
    if (other is! VyrdsTheme) return false;
    final mine = _colours;
    final theirs = other._colours;
    for (var i = 0; i < mine.length; i++) {
      if (mine[i] != theirs[i]) return false;
    }
    return true;
  }

  @override
  int get hashCode => Object.hashAll(_colours);
}

/// Gives a [VyrdsTheme] to the widgets below it.
class VyrdsThemeScope extends InheritedWidget {
  const VyrdsThemeScope({super.key, required this.theme, required super.child});

  final VyrdsTheme theme;

  @override
  bool updateShouldNotify(VyrdsThemeScope oldWidget) =>
      oldWidget.theme != theme;
}
