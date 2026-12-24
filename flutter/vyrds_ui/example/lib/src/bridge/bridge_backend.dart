import 'dart:async';

import 'package:vyrds_ui/vyrds_ui.dart';

import '../rust/api/values.dart' as wire;
import 'game_bridge.dart';
import 'mapping.dart';

/// One seat of the client crate as the [GameBackend] of the game screen.
///
/// It follows the seat from the moment it is made until [dispose], so that
/// a screen that listens later starts from the present. When the link fails
/// it starts to follow again after [retryDelay].
class BridgeBackend implements GameBackend {
  BridgeBackend(this._seat, {this.retryDelay = const Duration(seconds: 2)})
    : _current = snapshotFromBridge(_seat.snapshot()) {
    _follow();
  }

  final SeatHandle _seat;
  final Duration retryDelay;

  final StreamController<GameSnapshot> _later = StreamController.broadcast(
    sync: true,
  );
  GameSnapshot _current;
  StreamSubscription<wire.Snapshot>? _watch;
  Timer? _retry;
  bool _disposed = false;

  /// The game as this seat last saw it.
  GameSnapshot get current => _current;

  @override
  Stream<GameSnapshot> get snapshots => Stream.multi((listener) {
    listener.add(_current);
    final subscription = _later.stream.listen(listener.addSync);
    listener.onCancel = subscription.cancel;
  });

  @override
  Future<MovePreview> preview(List<TilePlacement> placements) async {
    try {
      return previewFromBridge(
        _seat.preview([for (final tile in placements) placementToBridge(tile)]),
      );
    } on Object catch (error) {
      return MovePreview(refusal: refusalFromError(error));
    }
  }

  @override
  Future<MoveResult> place(List<TilePlacement> placements) => _send(
    () => _seat.place([for (final tile in placements) placementToBridge(tile)]),
  );

  @override
  Future<MoveResult> exchange(List<RackTile> tiles) => _send(
    () => _seat.exchange([for (final tile in tiles) rackTileToBridge(tile)]),
  );

  @override
  Future<MoveResult> pass() => _send(_seat.pass);

  @override
  Future<MoveResult> resign() => _send(_seat.resign);

  /// Stops following the seat.
  void dispose() {
    _disposed = true;
    _retry?.cancel();
    unawaited(_watch?.cancel());
    unawaited(_later.close());
  }

  Future<MoveResult> _send(Future<wire.MoveResult> Function() move) async {
    try {
      final answer = await move();
      _take(answer.snapshot);
      return moveResultFromBridge(answer);
    } on Object catch (error) {
      return MoveResult(refusal: refusalFromError(error));
    }
  }

  void _take(wire.Snapshot snapshot) {
    if (_disposed) return;
    final next = snapshotFromBridge(snapshot);
    if (next == _current) return;
    _current = next;
    _later.add(next);
  }

  void _follow() {
    if (_disposed) return;
    _watch = _seat.watch().listen(
      _take,
      onError: (Object _) => _followLater(),
      onDone: _followLater,
      cancelOnError: true,
    );
  }

  void _followLater() {
    if (_disposed || _current.phase == GamePhase.ended) return;
    _retry?.cancel();
    _retry = Timer(retryDelay, _follow);
  }
}
