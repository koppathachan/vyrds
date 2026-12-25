import 'dart:async';
import 'dart:typed_data';

import '../models/game_backend.dart';
import '../models/preview.dart';
import '../models/refusal.dart';
import '../models/ruleset.dart';
import '../models/snapshot.dart';
import '../models/tiles.dart';
import 'game_channel.dart';
import 'wire_messages.dart';

/// A [GameBackend] on a [GameChannel]: view bytes in, move bytes out.
///
/// The host carries the bytes and this class reads them, so a host's bridge
/// names no field of a game. A view that cannot be read, or that shows less
/// of the game than the last one, is dropped and the screen keeps what it
/// shows.
class ByteGameBackend implements GameBackend {
  ByteGameBackend(
    this.channel, {
    this.nameOf,
    this.watching = false,
    this.onUnreadable,
  });

  final GameChannel channel;

  /// Reads a joined seat's name from the bytes its view carries. Without
  /// it every name is unknown.
  final SeatNameReader? nameOf;

  /// True when the game is shown to someone who holds no seat. Every
  /// snapshot is then marked as watched, and no move is sent.
  final bool watching;

  /// Told about bytes of the channel that could not be read.
  final void Function(FormatException error)? onUnreadable;

  Future<RulesetView?>? _ruleset;
  GameSnapshot? _current;

  /// The game as the channel last showed it, once a view has been read.
  GameSnapshot? get current => _current;

  @override
  Stream<GameSnapshot> get snapshots => Stream.multi((listener) {
    StreamSubscription<Uint8List>? views;
    var cancelled = false;
    listener.onCancel = () {
      cancelled = true;
      return views?.cancel();
    };
    unawaited(
      (_ruleset ??= _readRuleset()).then((ruleset) {
        if (ruleset == null || cancelled) return;
        views = channel.views.listen((bytes) {
          final snapshot = _read(bytes, ruleset);
          if (snapshot != null) listener.addSync(snapshot);
        }, onDone: listener.closeSync);
      }),
    );
  });

  @override
  Future<MovePreview> preview(List<TilePlacement> placements) async {
    if (watching) return const MovePreview(refusal: _watcherRefusal);
    try {
      final answer = await channel.preview(encodePlace(placements));
      if (answer == null || answer.isEmpty) return _notChecked;
      return decodePreview(answer);
    } on FormatException catch (error) {
      onUnreadable?.call(error);
      return _notChecked;
    } on Object {
      return _notChecked;
    }
  }

  @override
  Future<MoveResult> place(List<TilePlacement> placements) =>
      _send(() => encodePlace(placements));

  @override
  Future<MoveResult> exchange(List<RackTile> tiles) =>
      _send(() => encodeExchange(tiles));

  @override
  Future<MoveResult> pass() => _send(encodePass);

  @override
  Future<MoveResult> resign() => _send(encodeResign);

  static const MovePreview _notChecked = MovePreview(wordsChecked: false);

  static const MoveRefusal _watcherRefusal = MoveRefusal(
    reason: MoveRefusalReason.unknown,
    detail: 'A watcher holds no seat and cannot move',
  );

  Future<RulesetView?> _readRuleset() async {
    try {
      return decodeRuleset(await channel.ruleset);
    } on FormatException catch (error) {
      onUnreadable?.call(error);
      return null;
    }
  }

  GameSnapshot? _read(Uint8List bytes, RulesetView ruleset) {
    final GameSnapshot next;
    try {
      next = decodeView(
        bytes,
        ruleset: ruleset,
        nameOf: nameOf,
        watching: watching,
      );
    } on FormatException catch (error) {
      onUnreadable?.call(error);
      return null;
    }
    final held = _current;
    if (held != null && _isBehind(next, held)) return null;
    _current = next;
    return next;
  }

  /// True when [next] shows less of the game than [held]: fewer moves, or
  /// with as many moves fewer seats taken.
  static bool _isBehind(GameSnapshot next, GameSnapshot held) {
    if (next.moveNumber != held.moveNumber) {
      return next.moveNumber < held.moveNumber;
    }
    int joined(GameSnapshot snapshot) =>
        snapshot.seats.where((seat) => seat.joined).length;
    return joined(next) < joined(held);
  }

  Future<MoveResult> _send(Uint8List Function() encode) async {
    if (watching) return const MoveResult(refusal: _watcherRefusal);
    final Uint8List? answer;
    try {
      answer = await channel.send(encode(), _current?.moveNumber ?? 0);
    } on Object catch (error) {
      return MoveResult(
        refusal: MoveRefusal(
          reason: MoveRefusalReason.linkFailed,
          detail: error.toString(),
        ),
      );
    }
    if (answer == null || answer.isEmpty) return const MoveResult();
    try {
      return MoveResult(refusal: decodeRefusal(answer));
    } on FormatException catch (error) {
      onUnreadable?.call(error);
      return MoveResult(
        refusal: MoveRefusal(
          reason: MoveRefusalReason.unknown,
          detail: error.message,
        ),
      );
    }
  }
}
