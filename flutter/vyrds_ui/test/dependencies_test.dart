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

Iterable<File> _libFiles() => Directory('lib')
    .listSync(recursive: true)
    .whereType<File>()
    .where((file) => file.path.endsWith('.dart'));

final RegExp _directive = RegExp(
  r'''^\s*(?:import|export|part)\s+['"]([^'"]+)['"]''',
  multiLine: true,
);

void main() {
  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  test('pubspec.yaml depends on the Flutter SDK alone', () {
    final dependencies = _section('dependencies');
    expect(dependencies.keys, ['flutter']);
    expect(dependencies['flutter'], ['', 'sdk: flutter']);

    final devDependencies = _section('dev_dependencies');
    expect(
      devDependencies.keys.toSet().difference({
        'flutter_test',
        'flutter_lints',
      }),
      isEmpty,
    );
    expect(devDependencies['flutter_test'], ['', 'sdk: flutter']);
    expect(_section('dependency_overrides'), isEmpty);
  });

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  test('every import under lib/ is dart:, Flutter or the package itself', () {
    final lib = Directory('lib').absolute.uri;
    var directives = 0;
    for (final file in _libFiles()) {
      for (final match in _directive.allMatches(file.readAsStringSync())) {
        final target = match.group(1)!;
        directives++;
        final allowed =
            target.startsWith('dart:') ||
            target.startsWith('package:flutter/') ||
            target.startsWith('package:vyrds_ui/') ||
            (!target.contains(':') &&
                file.absolute.uri.resolve(target).path.startsWith(lib.path));
        expect(allowed, isTrue, reason: '${file.path} imports $target');
      }
    }
    expect(directives, greaterThan(20));
  });

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  test('nothing under lib/ reaches files, the network or native code', () {
    const forbidden = ['dart:io', 'dart:ffi', 'dart:isolate', 'dart:html'];
    for (final file in _libFiles()) {
      for (final match in _directive.allMatches(file.readAsStringSync())) {
        expect(forbidden, isNot(contains(match.group(1))), reason: file.path);
      }
    }
  });

  // spec: game-widget/the-widget-talks-only-to-a-gamebackend
  test('the package has no generated code, and its library knows neither the '
      'example app nor the bridge', () {
    final generated = _libFiles().where(
      (file) =>
          file.path.endsWith('.g.dart') || file.path.endsWith('.freezed.dart'),
    );
    expect(generated, isEmpty);
    for (final file in _libFiles()) {
      final text = file.readAsStringSync();
      for (final name in ['vyrds_ui_example', 'flutter_rust_bridge']) {
        expect(text.contains(name), isFalse, reason: '${file.path}: $name');
      }
    }
  });
}
