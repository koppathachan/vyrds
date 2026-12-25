import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

String _whole(String first, String second) => first + second;

/// The phrases the wording rule forbids, each put together from halves when
/// the test runs, so that this file does not hold one.
List<String> _forbidden() => [
  _whole('scra', 'bble'),
  _whole('bin', 'go'),
  for (final times in [_whole('dou', 'ble'), _whole('tri', 'ple')])
    for (final what in ['word', 'letter'])
      _whole('$times $what ', _whole('sco', 're')),
];

/// [text] in lower case, with every run of spaces, hyphens, underscores and
/// line breaks as one space, and once more with those runs taken out.
List<String> _forms(String text) {
  final lower = text.toLowerCase();
  return [
    lower.replaceAll(RegExp(r'[\s_\-]+'), ' '),
    lower.replaceAll(RegExp(r'[\s_\-]+'), ''),
  ];
}

Iterable<File> _filesToSearch() => [
  for (final folder in ['lib', 'test'])
    ...Directory(folder).listSync(recursive: true).whereType<File>(),
  File('README.md'),
  File('pubspec.yaml'),
  File('LICENSE'),
  File('analysis_options.yaml'),
];

void main() {
  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('no file of the package holds a phrase the wording rule forbids', () {
    final phrases = _forbidden();
    expect(phrases, hasLength(6));
    var searched = 0;
    for (final file in _filesToSearch()) {
      searched++;
      final text = utf8.decode(file.readAsBytesSync(), allowMalformed: true);
      final forms = _forms('${file.path}\n$text');
      for (final phrase in phrases) {
        expect(forms[0].contains(phrase), isFalse, reason: file.path);
        expect(
          forms[1].contains(phrase.replaceAll(' ', '')),
          isFalse,
          reason: file.path,
        );
      }
    }
    expect(searched, greaterThan(30));
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('the search finds a forbidden phrase however it is spaced', () {
    final phrase = _forbidden().last;
    final spaced = phrase.toUpperCase().replaceAll(' ', '-\n ');
    final joined = phrase.replaceAll(' ', '');

    expect(_forms('a $spaced b')[0], contains(phrase));
    expect(_forms('a${joined}B')[1], contains(joined));
  });

  // spec: game-widget/vyrds-has-its-own-look-and-wording
  test('no file under lib/ draws a star', () {
    const stars = ['★', '☆', '⭐', '✦', '✪', '✯', 'Icons.star', 'StarBorder'];
    for (final file in Directory('lib').listSync(recursive: true)) {
      if (file is! File) continue;
      final text = file.readAsStringSync();
      for (final star in stars) {
        expect(text.contains(star), isFalse, reason: '${file.path}: $star');
      }
    }
  });
}
