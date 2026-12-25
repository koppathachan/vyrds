/// The game widget of Vyrds: the models of a game, the [GameBackend] a host
/// implements, the theme, and the game screen.
///
/// A host that carries the game as bytes over a channel of its own
/// implements [GameChannel] and gives the screen a [ByteGameBackend].
library;

export 'src/bytes/byte_game_backend.dart';
export 'src/bytes/game_channel.dart';
export 'src/bytes/wire_messages.dart' show SeatNameReader;
export 'src/models/game_backend.dart';
export 'src/models/moves.dart';
export 'src/models/preview.dart';
export 'src/models/refusal.dart';
export 'src/models/ruleset.dart';
export 'src/models/seat.dart';
export 'src/models/snapshot.dart';
export 'src/models/tiles.dart';
export 'src/strings.dart';
export 'src/theme.dart';
export 'src/widgets/game_screen.dart';
