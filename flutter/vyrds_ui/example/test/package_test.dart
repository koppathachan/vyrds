import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// The names listed under the top-level [section] of `pubspec.yaml`, each
/// with the lines below it.
Map<String, List<String>> _section(String section) {
  final entries = <String, List<String>>{};
  var inside = false;
  String? entry;
  for (final line in File('pubspec.yaml').readAsLinesSync()) {
    if (line.trim().isEmpty || line.trimLeft().startsWith('#')) continue;
    if (!line.startsWith(' ')) {
      inside = line.trim() == '$section:';
      continue;
    }
    if (!inside) continue;
    final name = RegExp(r'^  (\w+):').firstMatch(line)?.group(1);
    if (name != null) {
      entry = name;
      entries[name] = [line.substring(line.indexOf(':') + 1).trim()];
    } else if (entry != null) {
      entries[entry]!.add(line.trim());
    }
  }
  return entries;
}

Iterable<File> _dartFiles(String folder) => Directory(folder)
    .listSync(recursive: true)
    .whereType<File>()
    .where((file) => file.path.endsWith('.dart'));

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

void main() {
  // spec: example-app/the-bridge-holds-glue-only
  test('pubspec.yaml names the generator at exactly 2.12.0', () {
    expect(_section('dependencies')['flutter_rust_bridge'], ['2.12.0']);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('the app depends on the widget, the bridge and nothing of another '
      'app', () {
    final dependencies = _section('dependencies');
    expect(dependencies.keys.toSet(), {
      'flutter',
      'vyrds_ui',
      'vyrds_bridge',
      'flutter_rust_bridge',
    });
    expect(dependencies['vyrds_ui'], ['', 'path: ../']);
    expect(dependencies['vyrds_bridge'], ['', 'path: rust_builder']);
    expect(_section('dev_dependencies').keys.toSet(), {
      'flutter_test',
      'integration_test',
      'flutter_lints',
    });
    expect(_section('dependency_overrides'), isEmpty);
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('every import is dart:, Flutter, the widget, the generator or the '
      'app itself', () {
    final directive = RegExp(
      r'''^\s*(?:import|export|part)\s+['"]([^'"]+)['"]''',
      multiLine: true,
    );
    const packages = [
      'package:flutter/',
      'package:flutter_test/',
      'package:integration_test/',
      'package:flutter_rust_bridge/',
      'package:vyrds_ui/vyrds_ui.dart',
      'package:vyrds_ui_example/',
    ];
    var directives = 0;
    for (final folder in ['lib', 'test', 'integration_test']) {
      for (final file in _dartFiles(folder)) {
        for (final match in directive.allMatches(file.readAsStringSync())) {
          final target = match.group(1)!;
          directives++;
          final allowed =
              target.startsWith('dart:') ||
              !target.contains(':') ||
              packages.any(target.startsWith);
          expect(allowed, isTrue, reason: '${file.path} imports $target');
        }
      }
    }
    expect(directives, greaterThan(40));
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('only the bridge folder and the entry point name the generated '
      'bindings', () {
    for (final file in _dartFiles('lib')) {
      final path = file.path;
      if (path.contains('lib/src/rust/') ||
          path.contains('lib/src/bridge/') ||
          path == 'lib/main.dart') {
        continue;
      }
      final text = file.readAsStringSync();
      expect(text.contains('rust/'), isFalse, reason: path);
      expect(text.contains('flutter_rust_bridge'), isFalse, reason: path);
    }
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('the app draws with the colours of the Vyrds theme and no other', () {
    const own = ['Color(', 'Colors.', 'Color.from', 'Icons.star', '★', '☆'];
    var searched = 0;
    for (final file in _dartFiles('lib')) {
      if (file.path.contains('lib/src/rust/')) continue;
      searched++;
      final text = file.readAsStringSync();
      for (final colour in own) {
        expect(text.contains(colour), isFalse, reason: '${file.path}: $colour');
      }
    }
    expect(searched, greaterThan(8));
  });

  // spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
  test('no file of the app holds a phrase the wording rule forbids', () {
    final phrases = _forbidden();
    expect(phrases, hasLength(6));
    final files = [
      for (final folder in [
        'lib',
        'test',
        'integration_test',
        'tool',
        'rust_builder',
      ])
        ...Directory(folder).listSync(recursive: true).whereType<File>(),
      File('README.md'),
      File('pubspec.yaml'),
      File('flutter_rust_bridge.yaml'),
      File('analysis_options.yaml'),
    ];
    var searched = 0;
    for (final file in files) {
      final String text;
      try {
        text = file.readAsStringSync();
      } on FileSystemException {
        continue;
      }
      searched++;
      final lower = '${file.path}\n$text'.toLowerCase();
      final spaced = lower.replaceAll(RegExp(r'[\s_\-]+'), ' ');
      final joined = lower.replaceAll(RegExp(r'[\s_\-]+'), '');
      for (final phrase in phrases) {
        expect(spaced.contains(phrase), isFalse, reason: file.path);
        expect(
          joined.contains(phrase.replaceAll(' ', '')),
          isFalse,
          reason: file.path,
        );
      }
    }
    expect(searched, greaterThan(40));
  });
}
