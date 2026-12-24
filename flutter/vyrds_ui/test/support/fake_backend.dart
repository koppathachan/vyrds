import 'dart:async';

import 'package:vyrds_ui/vyrds_ui.dart';

/// A backend written for tests: it gives the snapshots a test sends, records
/// every call, and answers with what the test scripted.
class FakeBackend implements GameBackend {
  FakeBackend([this.current]);

  /// The snapshot a new listener gets first.
  GameSnapshot? current;

  final StreamController<GameSnapshot> _later = StreamController.broadcast(
    sync: true,
  );

  final List<List<TilePlacement>> previewCalls = [];
  final List<List<TilePlacement>> placeCalls = [];
  final List<List<RackTile>> exchangeCalls = [];
  int passCalls = 0;
  int resignCalls = 0;

  /// Answers a preview. The default accepts with no score.
  Future<MovePreview> Function(List<TilePlacement> placements) onPreview =
      (placements) async => const MovePreview();

  MoveResult placeResult = const MoveResult();
  MoveResult exchangeResult = const MoveResult();
  MoveResult passResult = const MoveResult();
  MoveResult resignResult = const MoveResult();

  /// The number of moves of any kind the backend was sent.
  int get movesSent =>
      placeCalls.length + exchangeCalls.length + passCalls + resignCalls;

  /// Makes [snapshot] the current one and gives it to every listener before
  /// it returns.
  void send(GameSnapshot snapshot) {
    current = snapshot;
    _later.add(snapshot);
  }

  @override
  Stream<GameSnapshot> get snapshots => Stream.multi((listener) {
    final first = current;
    if (first != null) listener.add(first);
    final subscription = _later.stream.listen(listener.addSync);
    listener.onCancel = subscription.cancel;
  });

  @override
  Future<MovePreview> preview(List<TilePlacement> placements) {
    previewCalls.add(placements);
    return onPreview(placements);
  }

  @override
  Future<MoveResult> place(List<TilePlacement> placements) async {
    placeCalls.add(placements);
    return placeResult;
  }

  @override
  Future<MoveResult> exchange(List<RackTile> tiles) async {
    exchangeCalls.add(tiles);
    return exchangeResult;
  }

  @override
  Future<MoveResult> pass() async {
    passCalls++;
    return passResult;
  }

  @override
  Future<MoveResult> resign() async {
    resignCalls++;
    return resignResult;
  }
}
