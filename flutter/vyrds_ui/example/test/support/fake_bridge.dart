import 'dart:async';
import 'dart:typed_data';

import 'package:vyrds_ui_example/src/bridge/game_bridge.dart';
import 'package:vyrds_ui_example/src/rust/api/error.dart';
import 'package:vyrds_ui_example/src/rust/api/values.dart' as wire;

import 'wire.dart';

const BridgeError linkDown = BridgeError(
  kind: BridgeErrorKind.linkFailed,
  message: 'the server cannot be reached',
);

/// A seat written for tests: it gives the snapshots a test sends, records
/// every call, and answers moves with what the test scripted.
class FakeSeat implements SeatHandle {
  FakeSeat(this.current);

  wire.Snapshot current;

  /// The refusal every move is answered with; null accepts.
  wire.Refusal? refusal;

  /// Thrown by every move and preview while it is set.
  Object? failure;

  /// The answer to a preview.
  wire.Preview previewAnswer = const wire.Preview(
    score: 5,
    words: [wire.ScoredWord(word: 'CAT', score: 5)],
    wordsChecked: true,
  );

  final List<String> calls = [];
  final List<List<wire.Placement>> placed = [];
  final List<List<wire.RackTile>> exchanged = [];
  int watches = 0;
  StreamController<wire.Snapshot>? _watch;

  /// Makes [snapshot] the held one and gives it to the watch.
  void send(wire.Snapshot snapshot) {
    current = snapshot;
    _watch?.add(snapshot);
  }

  /// Ends the watch, as a failed link does.
  Future<void> endWatch() async => _watch?.close();

  @override
  wire.Snapshot snapshot() => current;

  @override
  Stream<wire.Snapshot> watch() {
    watches++;
    final watch = _watch = StreamController<wire.Snapshot>();
    watch.add(current);
    return watch.stream;
  }

  @override
  wire.Preview preview(List<wire.Placement> placements) {
    calls.add('preview');
    final failure = this.failure;
    if (failure != null) throw failure;
    return previewAnswer;
  }

  Future<wire.MoveResult> _answer(String call) async {
    calls.add(call);
    final failure = this.failure;
    if (failure != null) throw failure;
    return wire.MoveResult(refusal: refusal, snapshot: current);
  }

  @override
  Future<wire.MoveResult> place(List<wire.Placement> placements) {
    placed.add(placements);
    return _answer('place');
  }

  @override
  Future<wire.MoveResult> exchange(List<wire.RackTile> tiles) {
    exchanged.add(tiles);
    return _answer('exchange');
  }

  @override
  Future<wire.MoveResult> pass() => _answer('pass');

  @override
  Future<wire.MoveResult> resign() => _answer('resign');
}

typedef Join = ({Uint8List rootSecret, String invite, String name});

/// A link written for tests: each join takes the next seat of one game of
/// two, which runs once both are taken.
class FakeLink implements ServerLink {
  int opened = 0;
  final List<Join> joins = [];
  final List<FakeSeat> seats = [];

  @override
  Future<String> openGame({required int players}) async =>
      'vyrds1.game${++opened}for$players';

  @override
  Future<SeatHandle> join({
    required Uint8List rootSecret,
    required String invite,
    required String name,
  }) async {
    joins.add((rootSecret: rootSecret, invite: invite, name: name));
    final index = seats.length;
    final seat = FakeSeat(
      wireSnapshot(
        phase: index == 0 ? wire.Phase.waiting : wire.Phase.active,
        seat: index,
        seats: [
          for (var other = 0; other < 2; other++)
            wire.SeatSnapshot(
              name: other <= index ? 'Player ${other + 1}' : null,
              score: 0,
              joined: other <= index,
            ),
        ],
        rack: index == 0 ? '' : 'CAT?XAA',
      ),
    );
    seats.add(seat);
    return seat;
  }
}

typedef Connection = ({String address, String certificatePem});

/// A bridge written for tests: no native library and no network.
class FakeBridge implements GameBridge {
  final FakeLink link = FakeLink();
  final List<Connection> connections = [];
  final List<Uint8List> secrets = [];

  /// Thrown by the next connect, once.
  Object? connectFailure;

  @override
  Future<ServerLink> connect({
    required String address,
    required String certificatePem,
  }) async {
    connections.add((address: address, certificatePem: certificatePem));
    final failure = connectFailure;
    if (failure != null) {
      connectFailure = null;
      throw failure;
    }
    return link;
  }

  @override
  Uint8List newRootSecret() {
    final secret = Uint8List.fromList(List.filled(32, secrets.length + 1));
    secrets.add(secret);
    return secret;
  }

  @override
  String readInvite(String text) {
    final invite = text.trim();
    if (!invite.startsWith('vyrds1.')) {
      throw const BridgeError(
        kind: BridgeErrorKind.badInput,
        message: 'an invite starts with vyrds1. and this text does not',
      );
    }
    return invite;
  }
}
