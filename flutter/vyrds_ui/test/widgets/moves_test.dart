import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/widgets/tile_face.dart';
import 'package:vyrds_ui/src/widgets/vyrds_button.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

Future<void> _tap(WidgetTester tester, Key key) async {
  await tester.tap(find.byKey(key));
  await tester.pumpAndSettle();
}

bool _canConfirm(WidgetTester tester) =>
    tester
        .widget<VyrdsButton>(find.byKey(const Key('confirm-button')))
        .onPressed !=
    null;

void main() {
  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('the two tiles picked in the exchange are sent', (tester) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);

    await _tap(tester, const Key('exchange-button'));
    expect(find.text(VyrdsStrings.exchangeTitle), findsOneWidget);
    expect(_canConfirm(tester), isFalse);
    await _tap(tester, const ValueKey('exchange-tile-6'));
    await _tap(tester, const ValueKey('exchange-tile-0'));
    expect(_canConfirm(tester), isTrue);
    await _tap(tester, const Key('confirm-button'));

    expect(backend.exchangeCalls, hasLength(1));
    expect(backend.exchangeCalls.single, const [
      RackTile(letter: 'H'),
      RackTile(letter: 'Q'),
    ]);
    expect(backend.movesSent, 1);
    expect(find.text(VyrdsStrings.exchangeTitle), findsNothing);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a blank can be exchanged, and a tile can be unpicked', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);

    await _tap(tester, const Key('exchange-button'));
    await _tap(tester, const ValueKey('exchange-tile-5'));
    await _tap(tester, const ValueKey('exchange-tile-2'));
    expect(
      tester
          .widget<TileFace>(
            find.descendant(
              of: find.byKey(const ValueKey('exchange-tile-2')),
              matching: find.byType(TileFace),
            ),
          )
          .selected,
      isTrue,
    );
    await _tap(tester, const ValueKey('exchange-tile-2'));
    await _tap(tester, const Key('confirm-button'));

    expect(backend.exchangeCalls.single, const [RackTile()]);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a cancelled exchange sends nothing', (tester) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);

    await _tap(tester, const Key('exchange-button'));
    await _tap(tester, const ValueKey('exchange-tile-1'));
    await _tap(tester, const Key('cancel-button'));

    expect(backend.movesSent, 0);
    expect(rackTiles, findsNWidgets(7));
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('the exchange is over the whole rack: waiting tiles come back', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(0), cell(7, 7));

    await _tap(tester, const Key('exchange-button'));

    expect(waitingTiles, findsNothing);
    for (var place = 0; place < 7; place++) {
      expect(find.byKey(ValueKey('exchange-tile-$place')), findsOneWidget);
    }
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a refused exchange shows the reason', (tester) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q', bagCount: 2));
    backend.exchangeResult = const MoveResult(
      refusal: MoveRefusal(reason: MoveRefusalReason.bagTooLow),
    );
    await pumpGame(tester, backend);

    await _tap(tester, const Key('exchange-button'));
    await _tap(tester, const ValueKey('exchange-tile-0'));
    await _tap(tester, const Key('confirm-button'));

    expect(
      textOf(tester, 'preview-line'),
      'The bag has too few tiles for an exchange',
    );
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a pass that is cancelled sends nothing', (tester) async {
    final backend = FakeBackend(snapshotOf());
    await pumpGame(tester, backend);

    await _tap(tester, const Key('pass-button'));
    expect(find.text(VyrdsStrings.passTitle), findsOneWidget);
    expect(backend.movesSent, 0);
    await _tap(tester, const Key('cancel-button'));

    expect(find.text(VyrdsStrings.passTitle), findsNothing);
    expect(backend.passCalls, 0);
    expect(backend.movesSent, 0);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a pass dismissed by a tap outside sends nothing', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf());
    await pumpGame(tester, backend);

    await _tap(tester, const Key('pass-button'));
    await tester.tapAt(const Offset(5, 5));
    await tester.pumpAndSettle();

    expect(find.text(VyrdsStrings.passTitle), findsNothing);
    expect(backend.movesSent, 0);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a pass that is confirmed is sent once', (tester) async {
    final backend = FakeBackend(snapshotOf());
    await pumpGame(tester, backend);

    await _tap(tester, const Key('pass-button'));
    await _tap(tester, const Key('confirm-button'));

    expect(backend.passCalls, 1);
    expect(backend.movesSent, 1);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a resignation is sent after it is confirmed', (tester) async {
    final backend = FakeBackend(snapshotOf());
    await pumpGame(tester, backend);

    await _tap(tester, const Key('resign-button'));
    expect(find.text(VyrdsStrings.resignTitle), findsOneWidget);
    expect(backend.resignCalls, 0);
    await _tap(tester, const Key('confirm-button'));

    expect(backend.resignCalls, 1);
    expect(backend.movesSent, 1);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a resignation that is cancelled sends nothing', (tester) async {
    final backend = FakeBackend(snapshotOf());
    await pumpGame(tester, backend);

    await _tap(tester, const Key('resign-button'));
    await _tap(tester, const Key('cancel-button'));

    expect(backend.movesSent, 0);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('a seat that is not to move can resign, and only resign', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(toMove: 1));
    await pumpGame(tester, backend);

    expect(isEnabled(tester, 'play-button'), isFalse);
    expect(isEnabled(tester, 'exchange-button'), isFalse);
    expect(isEnabled(tester, 'pass-button'), isFalse);
    expect(isEnabled(tester, 'resign-button'), isTrue);

    await tester.tap(find.byKey(const Key('pass-button')));
    await tester.tap(find.byKey(const Key('exchange-button')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('confirm-button')), findsNothing);

    await _tap(tester, const Key('resign-button'));
    await _tap(tester, const Key('confirm-button'));
    expect(backend.resignCalls, 1);
    expect(backend.movesSent, 1);
  });

  // spec: game-widget/a-seat-can-exchange-pass-and-resign
  testWidgets('the seat to move is offered exchange, pass and resign', (
    tester,
  ) async {
    await pumpGame(tester, FakeBackend(snapshotOf(toMove: 0)));

    expect(isEnabled(tester, 'exchange-button'), isTrue);
    expect(isEnabled(tester, 'pass-button'), isTrue);
    expect(isEnabled(tester, 'resign-button'), isTrue);
    expect(isEnabled(tester, 'shuffle-button'), isTrue);
  });
}
