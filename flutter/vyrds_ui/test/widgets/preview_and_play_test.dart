import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_backend.dart';
import '../support/fixtures.dart';
import '../support/screen.dart';

const MoveRefusal _qzx = MoveRefusal(
  reason: MoveRefusalReason.notAWord,
  word: 'QZX',
);

void main() {
  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('the preview shows the score and Play can be pressed', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async => const MovePreview(
      score: 14,
      words: [PreviewWord(word: 'HE', score: 14)],
    );
    await pumpGame(tester, backend);
    expect(isEnabled(tester, 'play-button'), isFalse);
    expect(textOf(tester, 'preview-line'), VyrdsStrings.dragHint);

    await dragTile(tester, rackTile(0), cell(7, 7));
    await dragTile(tester, rackTile(1), cell(7, 8));

    expect(textOf(tester, 'preview-line'), '14 points for HE');
    expect(isEnabled(tester, 'play-button'), isTrue);
    expect(backend.previewCalls.last, const [
      TilePlacement(row: 7, col: 7, letter: 'H'),
      TilePlacement(row: 7, col: 8, letter: 'E'),
    ]);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('Play waits for the preview of the tiles as they are', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    final answer = Completer<MovePreview>();
    backend.onPreview = (placements) => answer.future;
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(0), cell(7, 7));
    expect(textOf(tester, 'preview-line'), VyrdsStrings.checking);
    expect(isEnabled(tester, 'play-button'), isFalse);

    answer.complete(const MovePreview(score: 4));
    await tester.pump();
    expect(textOf(tester, 'preview-line'), '4 points');
    expect(isEnabled(tester, 'play-button'), isTrue);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('a refused preview shows the word and that it is not allowed', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'QZXLO?H'));
    backend.onPreview = (placements) async => const MovePreview(refusal: _qzx);
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(0), cell(7, 7));

    expect(textOf(tester, 'preview-line'), 'QZX is not an allowed word');
    expect(isEnabled(tester, 'play-button'), isFalse);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('a first word off the centre is told in plain words', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async => const MovePreview(
      refusal: MoveRefusal(reason: MoveRefusalReason.missesCentre),
    );
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(0), cell(0, 0));

    expect(
      textOf(tester, 'preview-line'),
      'The first word must cover the centre',
    );
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('words that were not checked are said to be checked on play', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    backend.onPreview = (placements) async =>
        const MovePreview(score: 9, wordsChecked: false);
    await pumpGame(tester, backend);

    await dragTile(tester, rackTile(0), cell(7, 7));

    expect(textOf(tester, 'preview-line'), contains('9 points'));
    expect(
      textOf(tester, 'preview-line'),
      contains(VyrdsStrings.wordsNotChecked),
    );
    expect(isEnabled(tester, 'play-button'), isTrue);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('a move of the whole rack names the all-tiles bonus', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLOAS'));
    backend.onPreview = (placements) async =>
        MovePreview(score: placements.length == 7 ? 70 : 8);
    await pumpGame(tester, backend);

    for (var place = 0; place < 6; place++) {
      await dragTile(tester, rackTile(place), cell(7, 4 + place));
    }
    expect(textOf(tester, 'preview-line'), '8 points');

    await dragTile(tester, rackTile(6), cell(7, 10));
    expect(
      textOf(tester, 'preview-line'),
      '70 points. This includes the all-tiles bonus of 50.',
    );
    expect(rackTiles, findsNothing);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('an accepted move clears the waiting tiles', (tester) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(1), cell(7, 8));
    await dragTile(tester, rackTile(0), cell(7, 7));

    await press(tester, 'play-button');

    expect(backend.placeCalls, hasLength(1));
    expect(backend.placeCalls.single, const [
      TilePlacement(row: 7, col: 7, letter: 'H'),
      TilePlacement(row: 7, col: 8, letter: 'E'),
    ]);
    expect(waitingTiles, findsNothing);
    expect(rackLetters(tester), ['L', 'L', 'O', '?', 'Q']);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('the snapshot after a played move shows its tiles as played', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(0), cell(7, 7));
    await dragTile(tester, rackTile(1), cell(7, 8));
    await press(tester, 'play-button');

    backend.send(
      snapshotOf(
        board: wordOnBoard('HE', 7, 7),
        rack: 'LLO?QAB',
        toMove: 1,
        moveNumber: 1,
        bagCount: 84,
      ),
    );
    await tester.pump();

    expect(faceIn(tester, boardTile(7, 7)).letter, 'H');
    expect(faceIn(tester, boardTile(7, 7)).waiting, isFalse);
    expect(faceIn(tester, boardTile(7, 8)).letter, 'E');
    expect(rackLetters(tester), ['L', 'L', 'O', '?', 'Q', 'A', 'B']);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('a refused move keeps the tiles and shows the reason', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'QZXLO?H'));
    backend.placeResult = const MoveResult(refusal: _qzx);
    await pumpGame(tester, backend);
    await dragTile(tester, rackTile(0), cell(7, 7));
    await dragTile(tester, rackTile(1), cell(7, 8));
    await dragTile(tester, rackTile(2), cell(7, 9));

    await press(tester, 'play-button');

    expect(backend.placeCalls, hasLength(1));
    expect(waitingTiles, findsNWidgets(3));
    expect(faceIn(tester, waitingTile(7, 7)).letter, 'Q');
    expect(faceIn(tester, waitingTile(7, 8)).letter, 'Z');
    expect(faceIn(tester, waitingTile(7, 9)).letter, 'X');
    expect(textOf(tester, 'preview-line'), 'QZX is not an allowed word');
    expect(rackTiles, findsNWidgets(4));
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('Recall puts all three waiting tiles back in the rack', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    expect(isEnabled(tester, 'recall-button'), isFalse);
    await dragTile(tester, rackTile(0), cell(7, 7));
    await dragTile(tester, rackTile(1), cell(7, 8));
    await dragTile(tester, rackTile(2), cell(7, 9));
    expect(waitingTiles, findsNWidgets(3));

    await press(tester, 'recall-button');

    expect(waitingTiles, findsNothing);
    expect(rackLetters(tester), ['H', 'E', 'L', 'L', 'O', '?', 'Q']);
    expect(textOf(tester, 'preview-line'), VyrdsStrings.dragHint);
    expect(isEnabled(tester, 'play-button'), isFalse);
    expect(backend.movesSent, 0);
  });

  // spec: game-widget/a-waiting-move-is-previewed-and-played
  testWidgets('Shuffle reorders the rack on screen and sends nothing', (
    tester,
  ) async {
    final backend = FakeBackend(snapshotOf(rack: 'HELLO?Q'));
    await pumpGame(tester, backend);
    final before = rackLetters(tester);

    await press(tester, 'shuffle-button');

    final after = rackLetters(tester);
    expect(after, isNot(before));
    expect([...after]..sort(), [...before]..sort());
    expect(backend.movesSent, 0);
    expect(backend.previewCalls, isEmpty);
  });
}
