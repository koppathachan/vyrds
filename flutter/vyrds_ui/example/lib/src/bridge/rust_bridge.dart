import 'dart:typed_data';

import '../rust/api/link.dart' as rust;
import '../rust/api/seat.dart' as rust;
import '../rust/api/values.dart' as wire;
import 'game_bridge.dart';

/// The bridge to `crates/bridge`, through the generated bindings.
///
/// `RustLib.init` must have completed before any call.
class RustBridge implements GameBridge {
  const RustBridge();

  @override
  Future<ServerLink> connect({
    required String address,
    required String certificatePem,
  }) async => _RustLink(
    await rust.connect(address: address, certificatePem: certificatePem),
  );

  @override
  Uint8List newRootSecret() => rust.newRootSecret();

  @override
  String readInvite(String text) => rust.readInvite(text: text);
}

class _RustLink implements ServerLink {
  _RustLink(this._link);

  final rust.Link _link;

  @override
  Future<String> openGame({required int players}) =>
      _link.openGame(players: players);

  @override
  Future<SeatHandle> join({
    required Uint8List rootSecret,
    required String invite,
    required String name,
  }) async => _RustSeat(
    await _link.join(rootSecret: rootSecret, invite: invite, name: name),
  );
}

class _RustSeat implements SeatHandle {
  _RustSeat(this._seat);

  final rust.Seat _seat;

  @override
  wire.Snapshot snapshot() => _seat.snapshot();

  @override
  Stream<wire.Snapshot> watch() => _seat.watch();

  @override
  wire.Preview preview(List<wire.Placement> placements) =>
      _seat.preview(placements: placements);

  @override
  Future<wire.MoveResult> place(List<wire.Placement> placements) =>
      _seat.place(placements: placements);

  @override
  Future<wire.MoveResult> exchange(List<wire.RackTile> tiles) =>
      _seat.exchange(tiles: tiles);

  @override
  Future<wire.MoveResult> pass() => _seat.pass();

  @override
  Future<wire.MoveResult> resign() => _seat.resign();
}
