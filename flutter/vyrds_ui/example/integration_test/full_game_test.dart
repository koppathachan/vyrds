import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';
import 'package:vyrds_ui_example/src/app.dart';
import 'package:vyrds_ui_example/src/bridge/bridge_backend.dart';
import 'package:vyrds_ui_example/src/bridge/rust_bridge.dart';
import 'package:vyrds_ui_example/src/rust/frb_generated.dart';
import 'package:vyrds_ui_example/src/settings.dart';

/// How long the test waits for the server or the screen to follow.
const Duration _patience = Duration(seconds: 30);

/// The most tiles a searched word puts down.
const int _mostTiles = 4;

/// The turns the players get to end the game.
const int _mostTurns = 40;

Finder _byKey(String key) => find.byKey(Key(key));

Finder _cell(int row, int col) => find.byKey(ValueKey('cell-$row-$col'));

Finder _rackTile(int place) => find.byKey(ValueKey('rack-tile-$place'));

String _textOf(WidgetTester tester, Finder finder) {
  final widget = tester.widget(finder);
  return switch (widget) {
    Text() => widget.data!,
    SelectableText() => widget.data!,
    _ => throw StateError('$widget is not a text'),
  };
}

/// Every text below the widget [finder] finds.
List<String> _textsIn(WidgetTester tester, Finder finder) => [
  for (final text in tester.widgetList<Text>(
    find.descendant(of: finder, matching: find.byType(Text)),
  ))
    text.data!,
];

/// Draws frames until [done] holds.
Future<void> _until(
  WidgetTester tester,
  String what,
  bool Function() done,
) async {
  final end = DateTime.now().add(_patience);
  while (!done()) {
    if (DateTime.now().isAfter(end)) fail('timed out waiting for $what');
    await tester.pump(const Duration(milliseconds: 50));
  }
  await tester.pump();
}

Future<void> _tap(WidgetTester tester, String key) async {
  await _until(tester, key, () => _byKey(key).evaluate().isNotEmpty);
  await tester.ensureVisible(_byKey(key));
  await tester.pump();
  await tester.tap(_byKey(key));
  await tester.pump();
}

bool _enabled(WidgetTester tester, String key) => tester
    .widgetList<TextButton>(
      find.descendant(
        of: _byKey(key),
        matching: find.byType(TextButton),
        matchRoot: true,
      ),
    )
    .any((button) => button.onPressed != null);

/// Shows the game screen of the profile with [index], through the lobby
/// when another screen is up.
Future<void> _showGameOf(WidgetTester tester, int index) async {
  final name = 'Player ${index + 1}';
  bool shown() =>
      _byKey('game-profile').evaluate().isNotEmpty &&
      _textOf(tester, _byKey('game-profile')) == name;
  if (shown()) return;
  if (_byKey('lobby-button').evaluate().isNotEmpty) {
    await _tap(tester, 'lobby-button');
  }
  await _tap(tester, 'profile-$index');
  await _tap(tester, 'resume-button');
  await _until(tester, 'the game screen of $name', shown);
}

/// Drags with a finger from the middle of [from] to the middle of [to].
Future<void> _drag(WidgetTester tester, Finder from, Finder to) async {
  final start = tester.getCenter(from);
  final end = tester.getCenter(to);
  final gesture = await tester.startGesture(start);
  await tester.pump(const Duration(milliseconds: 50));
  for (final part in [0.25, 0.5, 0.75, 1.0]) {
    await gesture.moveTo(Offset.lerp(start, end, part)!);
    await tester.pump(const Duration(milliseconds: 50));
  }
  await gesture.up();
  await tester.pump(const Duration(milliseconds: 50));
}

/// Every way to take [count] of [letters] in order, each place used once.
Iterable<List<String>> _arrangements(List<String> letters, int count) sync* {
  if (count == 0) {
    yield const [];
    return;
  }
  final tried = <String>{};
  for (var place = 0; place < letters.length; place++) {
    if (!tried.add(letters[place])) continue;
    final rest = [...letters]..removeAt(place);
    for (final tail in _arrangements(rest, count - 1)) {
      yield [letters[place], ...tail];
    }
  }
}

/// Looks for a word the seat of [backend] can open the game with: letters
/// of its rack along the centre row from the centre cell on, the longest
/// first, each asked of the backend's own preview. Blanks stay in the rack.
Future<(List<TilePlacement>, MovePreview)?> _findOpening(
  BridgeBackend backend,
) async {
  final snapshot = backend.current;
  expect(snapshot.board, isEmpty, reason: 'the search is for an empty board');
  final centre = snapshot.ruleset.centre;
  final letters = [
    for (final tile in snapshot.rack)
      if (tile.letter != null) tile.letter!,
  ];
  for (var count = _mostTiles; count >= 2; count--) {
    if (count > letters.length) continue;
    for (final word in _arrangements(letters, count)) {
      final placements = [
        for (var step = 0; step < count; step++)
          TilePlacement(
            row: centre.row,
            col: centre.col + step,
            letter: word[step],
          ),
      ];
      final preview = await backend.preview(placements);
      if (preview.refusal == null) return (placements, preview);
    }
  }
  return null;
}

/// Puts [placements] on the board by dragging a rack tile to each cell.
Future<void> _dragToBoard(
  WidgetTester tester,
  BridgeBackend backend,
  List<TilePlacement> placements,
) async {
  final rackSize = backend.current.rack.length;
  final used = <int>{};
  for (final placement in placements) {
    int? from;
    for (var place = 0; place < rackSize; place++) {
      if (used.contains(place)) continue;
      final letter = find.descendant(
        of: _rackTile(place),
        matching: _byKey('tile-letter'),
      );
      if (letter.evaluate().isEmpty) continue;
      if (_textOf(tester, letter.first) == placement.letter) {
        from = place;
        break;
      }
    }
    expect(from, isNotNull, reason: 'the rack shows ${placement.letter}');
    used.add(from!);
    final waiting = find.byKey(
      ValueKey('waiting-tile-${placement.row}-${placement.col}'),
    );
    await _drag(tester, _rackTile(from), _cell(placement.row, placement.col));
    await _until(
      tester,
      '${placement.letter} to wait on the board',
      () => waiting.evaluate().isNotEmpty,
    );
    expect(_rackTile(from), findsNothing);
  }
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(RustLib.init);

  // spec: example-app/the-example-app-plays-a-real-game-against-a-local-server
  testWidgets('two players finish a game on one device against a local '
      'server', (tester) async {
    final settings = ServerSettings.fromDefines();
    expect(
      settings,
      isNotNull,
      reason:
          'start tool/local_server.sh and pass the two --dart-define '
          'values it prints',
    );
    final seats = <int, BridgeBackend>{};
    await tester.pumpWidget(
      VyrdsExampleApp(
        bridge: const RustBridge(),
        settings: settings,
        onSeated: (profile, backend) => seats[profile] = backend,
      ),
    );
    await tester.pump();
    expect(_byKey('lobby-screen'), findsOneWidget);
    expect(_textOf(tester, _byKey('server-address')), settings!.address);

    await _tap(tester, 'open-game-button');
    await _until(
      tester,
      'the invite',
      () => _byKey('invite-text').evaluate().isNotEmpty,
    );
    final invite = _textOf(tester, _byKey('invite-text'));
    expect(invite, startsWith('vyrds1.'));

    await _tap(tester, 'join-button');
    await _until(tester, 'the seat of Player 1', () => seats[0] != null);
    final first = seats[0]!;
    expect(_textOf(tester, _byKey('game-profile')), 'Player 1');
    expect(_byKey('waiting-message'), findsOneWidget);
    expect(first.current.seat, 0);
    expect(first.current.phase, GamePhase.waiting);

    await _tap(tester, 'lobby-button');
    await _tap(tester, 'profile-1');
    expect(_byKey('resume-button'), findsNothing);
    await tester.enterText(_byKey('invite-field'), ' $invite\n');
    await tester.pump();
    await _tap(tester, 'join-button');
    await _until(tester, 'the seat of Player 2', () => seats[1] != null);
    final second = seats[1]!;
    final players = [first, second];
    expect(_textOf(tester, _byKey('game-profile')), 'Player 2');
    expect(second.current.seat, 1);
    expect(second.current.phase, GamePhase.active);
    expect(second.current.seats.map((seat) => seat.name), [
      'Player 1',
      'Player 2',
    ]);
    await _until(
      tester,
      'Player 1 to see the game start',
      () => first.current.phase == GamePhase.active,
    );
    expect(first.current.rack, hasLength(7));
    expect(second.current.rack, hasLength(7));

    var moves = 0;
    var wordsPlaced = 0;
    int? placedScore;
    for (var turn = 0; turn < _mostTurns; turn++) {
      await _until(
        tester,
        'both seats to see move $moves',
        () => players.every((seat) => seat.current.moveNumber == moves),
      );
      if (first.current.phase == GamePhase.ended) break;
      final mover = first.current.toMove;
      final backend = players[mover];
      await _showGameOf(tester, mover);
      await _until(
        tester,
        'the turn of Player ${mover + 1}',
        () => _enabled(tester, 'pass-button'),
      );

      final opening = wordsPlaced == 0 ? await _findOpening(backend) : null;
      if (opening != null) {
        final (placements, preview) = opening;
        expect(preview.wordsChecked, isTrue);
        await _dragToBoard(tester, backend, placements);
        await _until(
          tester,
          'the preview of the waiting word',
          () => _enabled(tester, 'play-button'),
        );
        expect(
          _textOf(tester, _byKey('preview-line')),
          contains(VyrdsStrings.points(preview.score!)),
        );
        await _tap(tester, 'play-button');
        await _until(
          tester,
          'the word to be played',
          () => backend.current.moveNumber == moves + 1,
        );
        final played = backend.current;
        expect(played.lastMove?.kind, MoveKind.place);
        expect(played.lastMove?.score, preview.score);
        expect(played.seats[mover].score, preview.score);
        for (final tile in placements) {
          expect(
            find.byKey(ValueKey('board-tile-${tile.row}-${tile.col}')),
            findsOneWidget,
          );
        }
        placedScore = preview.score;
        wordsPlaced++;
      } else if (wordsPlaced == 0 && backend.current.bagCount >= 7) {
        await _tap(tester, 'exchange-button');
        for (var place = 0; place < 4; place++) {
          await tester.tap(find.byKey(ValueKey('exchange-tile-$place')));
          await tester.pump();
        }
        await _tap(tester, 'confirm-button');
        await _until(
          tester,
          'the exchange',
          () => backend.current.moveNumber == moves + 1,
        );
        expect(backend.current.lastMove?.kind, MoveKind.exchange);
      } else {
        await _tap(tester, 'pass-button');
        await _tap(tester, 'confirm-button');
        await _until(
          tester,
          'the pass',
          () => backend.current.moveNumber == moves + 1,
        );
        expect(backend.current.lastMove?.kind, MoveKind.pass);
      }
      moves++;
    }

    expect(wordsPlaced, 1, reason: 'a word was placed by drag and drop');
    expect(first.current.phase, GamePhase.ended);
    expect(second.current.phase, GamePhase.ended);
    final result = first.current.result!;
    expect(second.current.result, result);
    expect(result.finalScores, hasLength(2));
    expect(result.winners, isNotEmpty);
    expect(placedScore, isNotNull);

    final names = ['Player 1', 'Player 2'];
    final winners = [for (final seat in result.winners) names[seat]];
    final headline = winners.length == 1
        ? VyrdsStrings.wins(winners.single)
        : VyrdsStrings.sharedWin(winners);
    for (var profile = 0; profile < 2; profile++) {
      await _showGameOf(tester, profile);
      await _until(
        tester,
        'the result on the screen of ${names[profile]}',
        () => _byKey('result-panel').evaluate().isNotEmpty,
      );
      expect(_textOf(tester, _byKey('result-headline')), headline);
      for (var seat = 0; seat < 2; seat++) {
        final row = find.byKey(ValueKey('final-score-$seat'));
        expect(row, findsOneWidget);
        expect(_textsIn(tester, row), [
          names[seat],
          '${result.finalScores[seat]}',
        ]);
      }
      expect(_byKey('play-button'), findsNothing);
    }
    debugPrint(
      'final scores: ${names[0]} ${result.finalScores[0]}, '
      '${names[1]} ${result.finalScores[1]}; $headline; '
      'the word scored $placedScore; $moves moves',
    );
  });
}
