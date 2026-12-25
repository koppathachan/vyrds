import 'dart:typed_data';

/// One game as bytes, carried by a host over a channel of its own. The host
/// implements this and reads none of the bytes: each is a message of the
/// wire contract `vyrds.v1`, and `ByteGameBackend` reads and writes them.
abstract interface class GameChannel {
  /// The bytes of the game's `Ruleset` message.
  Future<Uint8List> get ruleset;

  /// The bytes of a `GameView` message: the newest one the host holds on
  /// listen, then every later one. For a seat, each is a view made for
  /// that seat; for a watcher, each is a view without a rack.
  Stream<Uint8List> get views;

  /// Sends the bytes of a `Move` message made on a view with [moveNumber]
  /// accepted moves. It completes when the referee has answered: with null
  /// or no bytes when the move was accepted, else with the bytes of the
  /// `MoveRefusal` message. It throws when the move could not be carried.
  Future<Uint8List?> send(Uint8List move, int moveNumber);

  /// What the placement in the bytes of a `Move` message would give on the
  /// newest view: the bytes of a `MovePreview` message, or null when the
  /// host cannot preview. Scoring a placement is the rules crate's work, so
  /// a host answers this from its Rust core: `Table::preview_bytes` of the
  /// crate `vyrds-table`.
  Future<Uint8List?> preview(Uint8List move);
}
