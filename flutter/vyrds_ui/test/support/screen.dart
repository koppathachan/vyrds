import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/widgets/draggable_tile.dart';
import 'package:vyrds_ui/src/widgets/tile_face.dart';
import 'package:vyrds_ui/src/widgets/vyrds_button.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import 'fake_backend.dart';

/// The size of a phone held upright, in logical pixels.
const Size phone = Size(390, 844);

/// Longer than the wait before a preview is asked.
const Duration afterPreview = Duration(milliseconds: 200);

/// Shows the game screen for [backend] on a phone-sized surface.
Future<void> pumpGame(
  WidgetTester tester,
  FakeBackend backend, {
  VyrdsTheme theme = VyrdsTheme.standard,
}) async {
  tester.view.physicalSize = phone;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      home: VyrdsGameScreen(backend: backend, theme: theme),
    ),
  );
  await tester.pump();
}

Finder cell(int row, int col) => find.byKey(ValueKey('cell-$row-$col'));

Finder rackTile(int place) => find.byKey(ValueKey('rack-tile-$place'));

Finder waitingTile(int row, int col) =>
    find.byKey(ValueKey('waiting-tile-$row-$col'));

Finder boardTile(int row, int col) =>
    find.byKey(ValueKey('board-tile-$row-$col'));

/// Every tile the rack shows.
Finder get rackTiles => find.descendant(
  of: find.byKey(const Key('rack')),
  matching: find.byType(DraggableTile),
);

/// Every tile that waits on the board.
Finder get waitingTiles => find.descendant(
  of: find.byKey(const Key('board')),
  matching: find.byType(DraggableTile),
);

/// The letters of the tiles the rack shows, left to right; a blank is `?`.
List<String> rackLetters(WidgetTester tester) => [
  for (final tile in tester.widgetList<DraggableTile>(rackTiles))
    tile.letter ?? '?',
];

TileFace faceIn(WidgetTester tester, Finder finder) => tester.widget<TileFace>(
  find.descendant(of: finder, matching: find.byType(TileFace), matchRoot: true),
);

String textOf(WidgetTester tester, String key) =>
    tester.widget<Text>(find.byKey(Key(key))).data!;

bool isEnabled(WidgetTester tester, String key) =>
    tester.widget<VyrdsButton>(find.byKey(Key(key))).onPressed != null;

/// Drags with a finger from the middle of [from] to the middle of [to], and
/// lets the screen settle and the preview come.
Future<void> dragTile(WidgetTester tester, Finder from, Finder to) async {
  final gesture = await tester.startGesture(tester.getCenter(from));
  await tester.pump();
  final target = tester.getCenter(to);
  await gesture.moveTo(Offset.lerp(tester.getCenter(from), target, 0.5)!);
  await tester.pump();
  await gesture.moveTo(target);
  await tester.pump();
  await gesture.up();
  await tester.pump();
  await tester.pump(afterPreview);
}

/// Taps the button with [key] and lets the answer come.
Future<void> press(WidgetTester tester, String key) async {
  await tester.tap(find.byKey(Key(key)));
  await tester.pump();
  await tester.pump(afterPreview);
}
