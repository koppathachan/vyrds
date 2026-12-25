import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:vyrds_ui/src/bytes/wire_messages.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../support/fake_channel.dart';
import '../support/fixtures.dart';
import '../support/wire_builders.dart';

const TilePlacement _h = TilePlacement(row: 7, col: 7, letter: 'H');
const TilePlacement _i = TilePlacement(
  row: 7,
  col: 8,
  letter: 'I',
  isBlank: true,
);

/// The snapshots [backend] gives from now on, once the events queued so far
/// have run.
Future<List<GameSnapshot>> _listen(ByteGameBackend backend) async {
  final seen = <GameSnapshot>[];
  final subscription = backend.snapshots.listen(seen.add);
  addTearDown(subscription.cancel);
  await pumpEventQueue();
  return seen;
}

void main() {
  // spec: game-widget/a-byte-channel-drives-the-widget
  test('view bytes become the snapshot', () async {
    final channel = FakeChannel(
      current: viewBytes(
        seats: [seatBytes('Asha', score: 14), seatBytes('Ben', score: 9)],
        board: const [_h, _i],
        rack: 'EATS?XR',
        bagCount: 79,
        toMove: 1,
        moveNumber: 1,
        history: [
          placeRecordBytes(0, const [_h, _i], score: 14),
        ],
      ),
    );
    final backend = ByteGameBackend(channel);

    final seen = await _listen(backend);

    expect(seen, [
      GameSnapshot(
        ruleset: classicRuleset,
        phase: GamePhase.active,
        seat: 0,
        seats: const [SeatView(score: 14), SeatView(score: 9)],
        board: const [
          BoardTile(row: 7, col: 7, letter: 'H'),
          BoardTile(row: 7, col: 8, letter: 'I', isBlank: true),
        ],
        rack: rackOf('EATS?XR'),
        bagCount: 79,
        toMove: 1,
        moveNumber: 1,
        lastMove: const LastMove(
          seat: 0,
          kind: MoveKind.place,
          placements: [_h, _i],
          score: 14,
        ),
      ),
    ]);
    expect(backend.current, seen.single);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a later view follows the first', () async {
    final channel = FakeChannel(current: viewBytes(state: 1, rack: ''));
    final backend = ByteGameBackend(channel);
    final seen = await _listen(backend);

    channel.give(viewBytes(moveNumber: 1, toMove: 1));
    await pumpEventQueue();

    expect(
      [for (final one in seen) one.phase],
      [GamePhase.waiting, GamePhase.active],
    );
    expect(seen.last.moveNumber, 1);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a placement goes out as bytes with the move number', () async {
    final channel = FakeChannel(current: viewBytes(moveNumber: 2));
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    final result = await backend.place(const [_h, _i]);

    expect(result.accepted, isTrue);
    expect(channel.sent.single.moveNumber, 2);
    expect(channel.sent.single.move, encodePlace(const [_h, _i]));
    expect(channel.sent.single.move, [
      0x0a, 0x14, //
      0x0a, 0x07, 0x08, 0x07, 0x10, 0x07, 0x1a, 0x01, 0x48, //
      0x0a, 0x09, 0x08, 0x07, 0x10, 0x08, 0x1a, 0x01, 0x49, 0x20, 0x01, //
    ]);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('every kind of move goes out', () async {
    final channel = FakeChannel(current: viewBytes(moveNumber: 5));
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    await backend.exchange(const [RackTile(letter: 'Q'), RackTile()]);
    await backend.pass();
    await backend.resign();

    expect(
      [for (final one in channel.sent) one.move],
      [
        [0x12, 0x09, 0x0a, 0x03, 0x0a, 0x01, 0x51, 0x0a, 0x02, 0x10, 0x01],
        [0x1a, 0x00],
        [0x22, 0x00],
      ],
    );
    expect([for (final one in channel.sent) one.moveNumber], [5, 5, 5]);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a refusal comes back as bytes', () async {
    final channel = FakeChannel(current: viewBytes())
      ..sendAnswer = refusalBytes(16, word: 'QAT', detail: 'QAT is no word');
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    final result = await backend.place(const [_h]);

    expect(
      result.refusal,
      const MoveRefusal(
        reason: MoveRefusalReason.notAWord,
        word: 'QAT',
        detail: 'QAT is no word',
      ),
    );
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('nothing back means accepted', () async {
    final channel = FakeChannel(current: viewBytes());
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    expect((await backend.pass()).accepted, isTrue);
    channel.sendAnswer = Uint8List(0);
    expect((await backend.pass()).accepted, isTrue);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('the host previews', () async {
    final channel = FakeChannel(current: viewBytes())
      ..previewAnswer = previewBytes({'HI': 14}, score: 14);
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    final preview = await backend.preview(const [_h, _i]);

    expect(
      preview,
      const MovePreview(score: 14, words: [PreviewWord(word: 'HI', score: 14)]),
    );
    expect(channel.previewed.single, encodePlace(const [_h, _i]));
    expect(channel.sent, isEmpty);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a refusal travels in the preview', () async {
    final previewWithRefusal = BytesBuilder()
      ..add([0x22, 0x02])
      ..add(refusalBytes(10));
    final channel = FakeChannel(current: viewBytes())
      ..previewAnswer = previewWithRefusal.takeBytes();
    final backend = ByteGameBackend(channel);

    final preview = await backend.preview(const [_h]);

    expect(
      preview,
      const MovePreview(refusal: MoveRefusal(reason: MoveRefusalReason.gap)),
    );
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a host that cannot preview leaves the words unchecked', () async {
    final channel = FakeChannel(current: viewBytes());
    final backend = ByteGameBackend(channel);

    final none = await backend.preview(const [_h]);
    channel.previewError = StateError('no core');
    final failed = await backend.preview(const [_h]);

    for (final preview in [none, failed]) {
      expect(preview.score, isNull);
      expect(preview.refusal, isNull);
      expect(preview.wordsChecked, isFalse);
    }
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a view that cannot be read is dropped and reported', () async {
    final unreadable = <FormatException>[];
    final channel = FakeChannel(current: viewBytes(moveNumber: 1));
    final backend = ByteGameBackend(channel, onUnreadable: unreadable.add);
    final seen = await _listen(backend);

    channel
      ..give(Uint8List.fromList([0x12, 0x7f, 0x00]))
      ..give(viewBytes(state: 9, moveNumber: 2));
    await pumpEventQueue();

    expect(seen, hasLength(1));
    expect(unreadable, hasLength(2));
    expect(backend.current?.moveNumber, 1);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a late view is dropped', () async {
    final channel = FakeChannel(current: viewBytes(moveNumber: 3));
    final backend = ByteGameBackend(channel);
    final seen = await _listen(backend);

    channel.give(viewBytes(moveNumber: 2));
    await pumpEventQueue();

    expect([for (final one in seen) one.moveNumber], [3]);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('with as many moves, a view with fewer seats taken is late', () async {
    final both = viewBytes(state: 2, rack: '');
    final one = viewBytes(
      state: 1,
      rack: '',
      seats: [seatBytes('Asha'), seatBytes('', joined: false)],
    );
    final channel = FakeChannel(current: one);
    final backend = ByteGameBackend(channel);
    final seen = await _listen(backend);

    channel
      ..give(both)
      ..give(one);
    await pumpEventQueue();

    expect(
      [for (final snapshot in seen) snapshot.phase],
      [GamePhase.waiting, GamePhase.active],
    );
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('the host names the seats', () async {
    final asked = <(int, String)>[];
    final channel = FakeChannel(
      current: viewBytes(
        state: 1,
        rack: '',
        seats: [
          seatBytes('id-asha'),
          seatBytes('id-ben'),
          seatBytes('', joined: false),
        ],
      ),
    );
    final backend = ByteGameBackend(
      channel,
      nameOf: (seat, name) {
        asked.add((seat, utf8.decode(name)));
        return seat == 0 ? 'Asha' : null;
      },
    );

    final seen = await _listen(backend);

    expect(
      [for (final seat in seen.single.seats) seat.name],
      ['Asha', null, null],
    );
    expect(asked, [(0, 'id-asha'), (1, 'id-ben')]);
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a channel that fails is a refusal', () async {
    final channel = FakeChannel(current: viewBytes())
      ..sendError = StateError('the chat is offline');
    final backend = ByteGameBackend(channel);
    await _listen(backend);

    final result = await backend.resign();

    expect(result.refusal?.reason, MoveRefusalReason.linkFailed);
    expect(result.refusal?.detail, contains('the chat is offline'));
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('an answer that is no refusal is an unknown refusal', () async {
    final unreadable = <FormatException>[];
    final channel = FakeChannel(current: viewBytes())
      ..sendAnswer = Uint8List.fromList([0x08]);
    final backend = ByteGameBackend(channel, onUnreadable: unreadable.add);

    final result = await backend.pass();

    expect(result.refusal?.reason, MoveRefusalReason.unknown);
    expect(unreadable, hasLength(1));
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('a ruleset that cannot be read gives no snapshot', () async {
    final unreadable = <FormatException>[];
    final channel = FakeChannel(
      ruleset: Uint8List.fromList([0xff]),
      current: viewBytes(),
    );
    final backend = ByteGameBackend(channel, onUnreadable: unreadable.add);

    final seen = await _listen(backend);

    expect(seen, isEmpty);
    expect(unreadable, hasLength(1));
  });

  // spec: game-widget/a-byte-channel-drives-the-widget
  test('every listener starts from the newest view', () async {
    final channel = FakeChannel(current: viewBytes(moveNumber: 1));
    final backend = ByteGameBackend(channel);
    final first = await _listen(backend);
    channel.give(viewBytes(moveNumber: 2));
    await pumpEventQueue();

    final second = await _listen(backend);

    expect([for (final one in first) one.moveNumber], [1, 2]);
    expect([for (final one in second) one.moveNumber], [2]);
  });

  // spec: game-widget/a-watcher-sees-the-table-and-cannot-move
  test('a backend made for a watcher marks every snapshot and sends '
      'nothing', () async {
    final channel = FakeChannel(
      current: viewBytes(seat: 3, rack: '', toMove: 1),
    );
    final backend = ByteGameBackend(channel, watching: true);

    final seen = await _listen(backend);
    final results = [
      await backend.place(const [_h]),
      await backend.exchange(const [RackTile()]),
      await backend.pass(),
      await backend.resign(),
    ];
    final preview = await backend.preview(const [_h]);

    expect(seen.single.watching, isTrue);
    expect(seen.single.isMyTurn, isFalse);
    expect([
      for (final result in results) result.accepted,
    ], everyElement(false));
    expect(preview.refusal, isNotNull);
    expect(channel.sent, isEmpty);
    expect(channel.previewed, isEmpty);
  });
}
