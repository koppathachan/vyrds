import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui_example/src/app.dart';
import 'package:vyrds_ui_example/src/bridge/bridge_backend.dart';
import 'package:vyrds_ui_example/src/settings.dart';

import 'fake_bridge.dart';

/// Settings no server answers to: the name is reserved for examples.
const ServerSettings testSettings = ServerSettings(
  address: 'https://vyrds.example.invalid:4433',
  certificatePem:
      '-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----',
);

/// The backends the app made, by profile.
typedef Seated = Map<int, BridgeBackend>;

/// Shows the app on a phone-sized surface over [bridge].
Future<Seated> pumpApp(
  WidgetTester tester,
  FakeBridge bridge, {
  ServerSettings? settings,
}) async {
  tester.view.physicalSize = const Size(390, 844);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final seated = <int, BridgeBackend>{};
  await tester.pumpWidget(
    VyrdsExampleApp(
      bridge: bridge,
      settings: settings,
      onSeated: (profile, backend) => seated[profile] = backend,
    ),
  );
  await tester.pump();
  return seated;
}

Finder byKey(String key) => find.byKey(Key(key));

String textOf(WidgetTester tester, String key) {
  final widget = tester.widget(byKey(key));
  return switch (widget) {
    Text() => widget.data!,
    SelectableText() => widget.data!,
    _ => throw StateError('$key is not a text'),
  };
}

/// Taps the control with [key], scrolled into view, and lets the answer
/// come.
Future<void> press(WidgetTester tester, String key) async {
  await tester.ensureVisible(byKey(key));
  await tester.pump();
  await tester.tap(byKey(key));
  await tester.pumpAndSettle();
}

Future<void> type(WidgetTester tester, String key, String text) async {
  await tester.ensureVisible(byKey(key));
  await tester.enterText(byKey(key), text);
  await tester.pump();
}
