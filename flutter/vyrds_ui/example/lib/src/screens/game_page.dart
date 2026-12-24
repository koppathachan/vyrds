import 'package:flutter/material.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../widgets/controls.dart';

/// The game screen of `vyrds_ui` for one profile's seat, under a bar that
/// leads back to the lobby.
class GamePage extends StatelessWidget {
  const GamePage({
    super.key,
    required this.profile,
    required this.backend,
    required this.onLobby,
  });

  /// The name of the profile that holds the seat.
  final String profile;
  final GameBackend backend;
  final VoidCallback onLobby;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return SafeArea(
      key: const Key('game-page'),
      bottom: false,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(8, 6, 8, 0),
            child: Row(
              children: [
                ExampleButton(
                  key: const Key('lobby-button'),
                  label: 'Lobby',
                  onPressed: onLobby,
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Text(
                    profile,
                    key: const Key('game-profile'),
                    style: theme.seatNameStyle,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ),
          Expanded(
            child: VyrdsGameScreen(backend: backend, theme: theme),
          ),
        ],
      ),
    );
  }
}
