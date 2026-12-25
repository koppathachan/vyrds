import 'package:flutter_test/flutter_test.dart';
import 'support/app.dart';
import 'support/fake_bridge.dart';
import 'support/wire.dart';

void main() {
  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('started with no settings, the app asks for the server before '
      'anything else', (tester) async {
    final bridge = FakeBridge();
    await pumpApp(tester, bridge);

    expect(byKey('settings-screen'), findsOneWidget);
    expect(byKey('lobby-screen'), findsNothing);
    expect(byKey('cancel-settings-button'), findsNothing);
    expect(find.text(testSettings.address), findsNothing);
    expect(bridge.connections, isEmpty);

    await press(tester, 'save-settings-button');
    expect(byKey('settings-message'), findsOneWidget);
    expect(byKey('lobby-screen'), findsNothing);

    await type(tester, 'address-field', 'vyrds.example.invalid');
    await type(tester, 'certificate-field', testSettings.certificatePem);
    await press(tester, 'save-settings-button');
    expect(byKey('settings-message'), findsOneWidget);
    expect(byKey('lobby-screen'), findsNothing);

    await type(tester, 'address-field', testSettings.address);
    await press(tester, 'save-settings-button');

    expect(byKey('lobby-screen'), findsOneWidget);
    expect(textOf(tester, 'server-address'), testSettings.address);
    expect(bridge.connections, isEmpty);
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('given its settings, the app starts in the lobby and uses them', (
    tester,
  ) async {
    final bridge = FakeBridge();
    await pumpApp(tester, bridge, settings: testSettings);

    expect(byKey('lobby-screen'), findsOneWidget);
    expect(byKey('settings-screen'), findsNothing);
    expect(bridge.connections, isEmpty);

    await press(tester, 'open-game-button');

    expect(bridge.connections, [
      (
        address: testSettings.address,
        certificatePem: testSettings.certificatePem,
      ),
    ]);
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('one profile opens a game and joins it, the other joins with '
      'the invite, and each keeps its own seat', (tester) async {
    final bridge = FakeBridge();
    final seated = await pumpApp(tester, bridge, settings: testSettings);
    expect(bridge.secrets, hasLength(2));
    expect(textOf(tester, 'profile-status'), 'Player 1 has no game yet.');

    await press(tester, 'open-game-button');
    final invite = textOf(tester, 'invite-text');
    expect(invite, 'vyrds1.game1for2');
    expect(byKey('copy-invite-button'), findsOneWidget);

    await press(tester, 'join-button');
    expect(byKey('game-page'), findsOneWidget);
    expect(textOf(tester, 'game-profile'), 'Player 1');
    expect(byKey('waiting-message'), findsOneWidget);
    expect(byKey('board'), findsOneWidget);

    await press(tester, 'lobby-button');
    expect(textOf(tester, 'profile-status'), 'Player 1 has a seat in a game.');
    await press(tester, 'profile-1');
    expect(textOf(tester, 'profile-status'), 'Player 2 has no game yet.');
    expect(byKey('resume-button'), findsNothing);
    await type(tester, 'invite-field', '  $invite\n');
    await press(tester, 'join-button');

    expect(textOf(tester, 'game-profile'), 'Player 2');
    expect(byKey('waiting-message'), findsNothing);
    expect(byKey('rack-tile-0'), findsOneWidget);
    expect(bridge.link.joins, [
      (rootSecret: bridge.secrets[0], invite: invite, name: 'Player 1'),
      (rootSecret: bridge.secrets[1], invite: invite, name: 'Player 2'),
    ]);
    expect(bridge.secrets[0], isNot(bridge.secrets[1]));
    expect(seated.keys, [0, 1]);
    expect(seated[0], isNot(same(seated[1])));
    expect(seated[0]!.current.seat, 0);
    expect(seated[1]!.current.seat, 1);

    await press(tester, 'lobby-button');
    await press(tester, 'profile-0');
    await press(tester, 'resume-button');
    expect(textOf(tester, 'game-profile'), 'Player 1');
    expect(byKey('waiting-message'), findsOneWidget);
    expect(bridge.connections, hasLength(1));
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('the game screen plays through the seat of its profile', (
    tester,
  ) async {
    final bridge = FakeBridge();
    await pumpApp(tester, bridge, settings: testSettings);
    await press(tester, 'open-game-button');
    await press(tester, 'join-button');
    await press(tester, 'lobby-button');
    await press(tester, 'profile-1');
    await press(tester, 'join-button');
    final second = bridge.link.seats[1];
    second.send(wireSnapshot(seat: 1, toMove: 1));
    await tester.pump();

    await press(tester, 'pass-button');
    await press(tester, 'confirm-button');

    expect(second.calls, ['pass']);
    expect(bridge.link.seats[0].calls, isEmpty);
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('a text that is not an invite is refused in the lobby and '
      'nothing is joined', (tester) async {
    final bridge = FakeBridge();
    await pumpApp(tester, bridge, settings: testSettings);

    await type(tester, 'invite-field', 'come and play');
    await press(tester, 'join-button');

    expect(byKey('lobby-screen'), findsOneWidget);
    expect(
      textOf(tester, 'lobby-message'),
      'an invite starts with vyrds1. and this text does not',
    );
    expect(bridge.link.joins, isEmpty);
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('a server that is not reached is said in the lobby, and the '
      'next try connects again', (tester) async {
    final bridge = FakeBridge()..connectFailure = linkDown;
    await pumpApp(tester, bridge, settings: testSettings);

    await press(tester, 'open-game-button');
    expect(textOf(tester, 'lobby-message'), 'the server cannot be reached');
    expect(byKey('invite-text'), findsNothing);

    await press(tester, 'open-game-button');
    expect(byKey('lobby-message'), findsNothing);
    expect(byKey('invite-text'), findsOneWidget);
    expect(bridge.connections, hasLength(2));
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('new settings are used for the next call to the server', (
    tester,
  ) async {
    final bridge = FakeBridge();
    await pumpApp(tester, bridge, settings: testSettings);
    await press(tester, 'open-game-button');

    await press(tester, 'settings-button');
    expect(byKey('cancel-settings-button'), findsOneWidget);
    await type(tester, 'address-field', 'https://other.example.invalid:4433');
    await press(tester, 'save-settings-button');
    await press(tester, 'open-game-button');

    expect(bridge.connections.map((connection) => connection.address), [
      testSettings.address,
      'https://other.example.invalid:4433',
    ]);
  });
}
