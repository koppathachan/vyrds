import 'dart:typed_data';

import '../rust/api/values.dart' as wire;

/// The calls the app makes on the Rust side before it holds a seat.
///
/// The app reaches the generated bindings only through this door, so that
/// its screens can be tested with no native library.
abstract interface class GameBridge {
  /// Connects to the server at [address] over TLS that trusts exactly
  /// [certificatePem].
  Future<ServerLink> connect({
    required String address,
    required String certificatePem,
  });

  /// The 32 bytes of a new root secret.
  Uint8List newRootSecret();

  /// The invite in [text] as the client writes it. Throws when the text is
  /// not an invite.
  String readInvite(String text);
}

/// The link to one server.
abstract interface class ServerLink {
  /// Opens a game and gives the invite text to it.
  Future<String> openGame({required int players});

  /// Takes a seat in the invite's game for the holder of [rootSecret].
  Future<SeatHandle> join({
    required Uint8List rootSecret,
    required String invite,
    required String name,
  });
}

/// One seat in one game, in the bridge's own values.
abstract interface class SeatHandle {
  /// The game as the server last showed it to this seat.
  wire.Snapshot snapshot();

  /// The held snapshot first, then one for each change. It ends after the
  /// snapshot of an ended game, and when the link fails.
  Stream<wire.Snapshot> watch();

  wire.Preview preview(List<wire.Placement> placements);

  Future<wire.MoveResult> place(List<wire.Placement> placements);

  Future<wire.MoveResult> exchange(List<wire.RackTile> tiles);

  Future<wire.MoveResult> pass();

  Future<wire.MoveResult> resign();
}
