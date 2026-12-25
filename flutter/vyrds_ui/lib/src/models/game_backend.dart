import 'preview.dart';
import 'snapshot.dart';
import 'tiles.dart';

/// One seat in one game: the only door between the widget and a game.
///
/// A host app implements this over its own bridge. A move that is not
/// accepted completes with a refusal, never with an error.
abstract interface class GameBackend {
  /// The current snapshot on listen, then every later one.
  Stream<GameSnapshot> get snapshots;

  /// What [placements] would give if played now. Changes nothing.
  Future<MovePreview> preview(List<TilePlacement> placements);

  Future<MoveResult> place(List<TilePlacement> placements);

  Future<MoveResult> exchange(List<RackTile> tiles);

  Future<MoveResult> pass();

  Future<MoveResult> resign();
}
