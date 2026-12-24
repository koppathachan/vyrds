import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui_example/src/settings.dart';

import 'support/app.dart';

/// The hand-written Dart files of the app: all of `lib` but the generated
/// bindings.
Iterable<File> _ownSources() => Directory('lib')
    .listSync(recursive: true)
    .whereType<File>()
    .where((file) => file.path.endsWith('.dart'))
    .where((file) => !file.path.contains('lib/src/rust/'));

void main() {
  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  test(
    'the settings of a scripted run come from the two build-time values',
    () {
      final certificate = base64.encode(
        utf8.encode(testSettings.certificatePem),
      );

      expect(
        ServerSettings.fromDefines(
          address: ' ${testSettings.address} ',
          certificateBase64: certificate,
        ),
        testSettings,
      );
    },
  );

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  test('without both build-time values there are no settings', () {
    final certificate = base64.encode(utf8.encode(testSettings.certificatePem));

    expect(ServerSettings.fromDefines(), isNull);
    expect(ServerSettings.fromDefines(address: testSettings.address), isNull);
    expect(ServerSettings.fromDefines(certificateBase64: certificate), isNull);
    expect(
      ServerSettings.fromDefines(
        address: testSettings.address,
        certificateBase64: 'not base64 at all!',
      ),
      isNull,
    );
    expect(
      ServerSettings.fromDefines(
        address: 'vyrds.example.invalid:4433',
        certificateBase64: certificate,
      ),
      isNull,
    );
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  test('settings say what is wrong with them', () {
    expect(testSettings.problem, isNull);
    expect(
      const ServerSettings(address: 'https://', certificatePem: '').problem,
      contains('address'),
    );
    expect(
      ServerSettings(
        address: testSettings.address,
        certificatePem: 'a certificate',
      ).problem,
      contains('certificate'),
    );
  });

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  test('no address is built into the app', () {
    final address = RegExp(r'''[a-z][a-z0-9+.\-]*://[^\s'"$`]*''');
    final ipv4 = RegExp(r'\b\d{1,3}(?:\.\d{1,3}){3}\b');
    var searched = 0;
    for (final file in _ownSources()) {
      searched++;
      final text = file.readAsStringSync();
      for (final match in address.allMatches(text)) {
        expect(
          ['https://', ServerSettings.addressHint],
          contains(match.group(0)),
          reason: file.path,
        );
      }
      expect(ipv4.hasMatch(text), isFalse, reason: file.path);
      expect(text.contains('localhost'), isFalse, reason: file.path);
    }
    expect(searched, greaterThan(8));
    expect(ServerSettings.addressHint, 'https://host:port');
  });
}
