import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/widgets/board_cell.dart';
import 'package:vyrds_ui/src/widgets/tile_face.dart';
import 'package:vyrds_ui/src/widgets/vyrds_button.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

const VyrdsTheme _theme = VyrdsTheme.standard;

Finder _in(Finder parent, Finder child) =>
    find.descendant(of: parent, matching: child, matchRoot: true);

BoxDecoration _tileBox(WidgetTester tester, Finder tile) =>
    tester.widget<Container>(_in(tile, find.byType(Container))).decoration!
        as BoxDecoration;

Color? _groundOf(WidgetTester tester, Finder cell) =>
    (tester
                .widget<DecoratedBox>(
                  _in(cell, find.byType(DecoratedBox)).first,
                )
                .decoration
            as BoxDecoration)
        .color;

/// Every text on screen, whatever widget draws it.
Iterable<String> _texts(WidgetTester tester) => tester
    .widgetList<Text>(find.byType(Text))
    .map((text) => text.data ?? text.textSpan?.toPlainText() ?? '');

void main() {
  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the bonus cells of a classic board read 2×L, 3×L, 2×W, 3×W', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf()));

    final marks = tester
        .widgetList<Text>(_in(find.byType(BonusMark), find.byType(Text)))
        .map((text) => text.data)
        .toSet();
    expect(marks, {'2×L', '3×L', '2×W', '3×W'});
    expect(_in(cell(0, 0), find.text('3×W')), findsOneWidget);
    expect(_in(cell(0, 3), find.text('2×L')), findsOneWidget);
    expect(_in(cell(1, 1), find.text('2×W')), findsOneWidget);
    expect(_in(cell(1, 5), find.text('3×L')), findsOneWidget);
    expect(_in(cell(0, 1), find.byType(Text)), findsNothing);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the centre cell holds a plain ring and no star', (tester) async {
    await pumpGame(tester, FakeBackend(snapshotOf()));

    final centre = cell(7, 7);
    expect(find.byType(CentreRing), findsOneWidget);
    expect(_in(centre, find.byType(CentreRing)), findsOneWidget);
    final ring =
        tester
                .widget<DecoratedBox>(
                  _in(find.byType(CentreRing), find.byType(DecoratedBox)),
                )
                .decoration
            as BoxDecoration;
    expect(ring.shape, BoxShape.circle);
    expect(ring.color, isNull);
    expect(ring.border, isNotNull);
    expect(_in(centre, find.text('2×W')), findsOneWidget);
    expect(_in(centre, find.byType(Text)), findsOneWidget);
    final board = find.byKey(const Key('board'));
    expect(_in(board, find.byType(Icon)), findsNothing);
    expect(_in(board, find.byType(Image)), findsNothing);
    expect(_in(board, find.byType(CustomPaint)), findsNothing);
    final stars = RegExp('[\u2605\u2606\u2b50\u2726\u272a\u272f\u2736*]');
    for (final text in _texts(tester)) {
      expect(stars.hasMatch(text), isFalse, reason: text);
    }
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('a centre cell with no bonus shows the ring alone', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(snapshotOf(ruleset: rulesetOf(['...', '...', '...']))),
    );

    expect(_in(cell(1, 1), find.byType(CentreRing)), findsOneWidget);
    expect(_in(cell(1, 1), find.byType(Text)), findsNothing);
    expect(find.byType(BonusMark), findsNothing);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the centre ring gives way to a tile on the centre cell', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(snapshotOf(board: wordOnBoard('CAT', 7, 6))),
    );

    expect(find.byType(CentreRing), findsNothing);
    expect(faceIn(tester, boardTile(7, 7)).letter, 'A');
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the points of a tile are at its top right', (tester) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: const [BoardTile(row: 7, col: 7, letter: 'Q')],
          rack: 'HELLO?Q',
        ),
      ),
    );
    await dragTile(tester, rackTile(0), cell(8, 7));

    for (final tile in [boardTile(7, 7), waitingTile(8, 7), rackTile(6)]) {
      final face = tester.getRect(_in(tile, find.byType(TileFace)));
      final points = tester.getRect(
        _in(tile, find.byKey(const Key('tile-points'))),
      );
      final letter = tester.getRect(
        _in(tile, find.byKey(const Key('tile-letter'))),
      );
      expect(points.center.dx, greaterThan(face.center.dx));
      expect(points.bottom, lessThanOrEqualTo(face.center.dy));
      expect(points.right, lessThanOrEqualTo(face.right));
      expect(points.top, greaterThanOrEqualTo(face.top));
      expect(points.center.dy, lessThan(letter.center.dy));
    }
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('a blank shows its letter in outline and no points', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: const [
            BoardTile(row: 7, col: 7, letter: 'E', isBlank: true),
            BoardTile(row: 7, col: 8, letter: 'E'),
          ],
        ),
      ),
    );

    final blank = tester.widget<Text>(
      _in(boardTile(7, 7), find.byKey(const Key('tile-letter'))),
    );
    final plain = tester.widget<Text>(
      _in(boardTile(7, 8), find.byKey(const Key('tile-letter'))),
    );
    expect(blank.data, 'E');
    expect(blank.style?.foreground?.style, PaintingStyle.stroke);
    expect(
      blank.style?.foreground?.color.toARGB32(),
      _theme.tileLetter.toARGB32(),
    );
    expect(plain.style?.foreground, isNull);
    expect(plain.style?.color, _theme.tileLetter);
    expect(
      _in(boardTile(7, 7), find.byKey(const Key('tile-points'))),
      findsNothing,
    );
    expect(
      _in(boardTile(7, 8), find.byKey(const Key('tile-points'))),
      findsOneWidget,
    );
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('tiles are graphite; a waiting tile has the bright edge', (
    tester,
  ) async {
    await pumpGame(
      tester,
      FakeBackend(
        snapshotOf(
          board: wordOnBoard('CAT', 7, 6),
          rack: 'HELLO?Q',
          lastMove: const LastMove(
            seat: 1,
            kind: MoveKind.place,
            placements: [TilePlacement(row: 7, col: 6, letter: 'C')],
          ),
        ),
      ),
    );
    await dragTile(tester, rackTile(0), cell(8, 7));

    final waiting = _tileBox(tester, waitingTile(8, 7));
    final played = _tileBox(tester, boardTile(7, 7));
    final last = _tileBox(tester, boardTile(7, 6));
    final inRack = _tileBox(tester, rackTile(1));
    for (final box in [waiting, played, last, inRack]) {
      expect(box.color, _theme.tileFace);
    }
    expect((waiting.border! as Border).top.color, _theme.waitingEdge);
    expect((played.border! as Border).top.color, _theme.tileEdge);
    expect((last.border! as Border).top.color, _theme.lastMoveEdge);
    expect((inRack.border! as Border).top.color, _theme.tileEdge);
    expect(
      (waiting.border! as Border).top.width,
      greaterThan((played.border! as Border).top.width),
    );
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('each cell has the colour of its multiplier', (tester) async {
    await pumpGame(tester, FakeBackend(snapshotOf()));

    expect(_groundOf(tester, cell(0, 1)), _theme.cell);
    expect(_groundOf(tester, cell(0, 3)), _theme.letterMultiplier2);
    expect(_groundOf(tester, cell(1, 5)), _theme.letterMultiplier3);
    expect(_groundOf(tester, cell(1, 1)), _theme.wordMultiplier2);
    expect(_groundOf(tester, cell(7, 7)), _theme.wordMultiplier2);
    expect(_groundOf(tester, cell(0, 0)), _theme.wordMultiplier3);
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the widgets take their colours from the theme they are given', (
    tester,
  ) async {
    const mine = VyrdsTheme(
      ground: Color(0xFF101010),
      cell: Color(0xFF202020),
      tileFace: Color(0xFF303030),
      waitingEdge: Color(0xFF40FF40),
      wordMultiplier3: Color(0xFF505000),
      panel: Color(0xFF606060),
      buttonPrimaryFace: Color(0xFF707070),
    );
    await pumpGame(tester, FakeBackend(snapshotOf()), theme: mine);
    await dragTile(tester, rackTile(0), cell(7, 7));

    expect(_groundOf(tester, cell(0, 1)), mine.cell);
    expect(_groundOf(tester, cell(0, 0)), mine.wordMultiplier3);
    expect(_tileBox(tester, rackTile(1)).color, mine.tileFace);
    expect(
      (_tileBox(tester, waitingTile(7, 7)).border! as Border).top.color,
      mine.waitingEdge,
    );
    expect(
      tester
          .widget<Material>(
            _in(find.byType(VyrdsGameScreen), find.byType(Material)).first,
          )
          .color,
      mine.ground,
    );
    final play = tester.widget<TextButton>(
      _in(find.byKey(const Key('play-button')), find.byType(TextButton)),
    );
    expect(play.style?.backgroundColor?.resolve({}), mine.buttonPrimaryFace);

    await tester.tap(find.byKey(const Key('pass-button')));
    await tester.pumpAndSettle();
    final dialog = tester.widget<Material>(
      find
          .ancestor(
            of: find.text(VyrdsStrings.passTitle),
            matching: find.byType(Material),
          )
          .first,
    );
    expect(dialog.color, mine.panel);
    expect(
      tester
          .widget<VyrdsButton>(find.byKey(const Key('confirm-button')))
          .primary,
      isTrue,
    );
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  testWidgets('the screen speaks of an all-tiles bonus and of multipliers', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    final backend = FakeBackend(snapshotOf(rack: 'HELLOAS'));
    backend.onPreview = (placements) async => const MovePreview(score: 70);
    await pumpGame(tester, backend);
    for (var place = 0; place < 7; place++) {
      await dragTile(tester, rackTile(place), cell(7, 4 + place));
    }

    expect(textOf(tester, 'preview-line'), contains('all-tiles bonus'));
    expect(find.bySemanticsLabel(RegExp('letter multiplier 2')), findsWidgets);
    expect(find.bySemanticsLabel(RegExp('word multiplier 3')), findsWidgets);
    semantics.dispose();
  });
}
