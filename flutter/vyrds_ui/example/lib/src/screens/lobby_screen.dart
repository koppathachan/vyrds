import 'package:flutter/material.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../widgets/controls.dart';

/// The lobby: who plays on this device now, a new game and its invite, and
/// the way into a game.
class LobbyScreen extends StatelessWidget {
  const LobbyScreen({
    super.key,
    required this.profiles,
    required this.active,
    required this.inGame,
    required this.address,
    required this.invite,
    required this.inviteField,
    required this.message,
    required this.busy,
    required this.onProfile,
    required this.onOpenGame,
    required this.onCopyInvite,
    required this.onJoin,
    required this.onResume,
    required this.onSettings,
  });

  /// The names of the profiles.
  final List<String> profiles;

  /// The index of the profile that plays now.
  final int active;

  /// True when the active profile holds a seat.
  final bool inGame;
  final String address;

  /// The invite of the game opened last, if any.
  final String? invite;
  final TextEditingController inviteField;

  /// What went wrong last, if anything.
  final String? message;

  /// A call to the server has no answer yet.
  final bool busy;

  final ValueChanged<int> onProfile;
  final VoidCallback onOpenGame;
  final VoidCallback onCopyInvite;
  final VoidCallback onJoin;
  final VoidCallback onResume;
  final VoidCallback onSettings;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final invite = this.invite;
    final message = this.message;
    return SafeArea(
      key: const Key('lobby-screen'),
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('Vyrds', style: theme.dialogTitleStyle),
            const SizedBox(height: 4),
            Row(
              children: [
                Expanded(
                  child: Text(
                    address,
                    key: const Key('server-address'),
                    style: theme.statusStyle,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                ExampleButton(
                  key: const Key('settings-button'),
                  label: 'Server',
                  onPressed: busy ? null : onSettings,
                ),
              ],
            ),
            const SizedBox(height: 16),
            ExamplePanel(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text('Who plays now', style: theme.seatNoteStyle),
                  const SizedBox(height: 8),
                  Row(
                    children: [
                      for (var index = 0; index < profiles.length; index++) ...[
                        if (index > 0) const SizedBox(width: 12),
                        Expanded(
                          child: ExampleButton(
                            key: ValueKey('profile-$index'),
                            label: profiles[index],
                            chosen: index == active,
                            onPressed: busy ? null : () => onProfile(index),
                          ),
                        ),
                      ],
                    ],
                  ),
                  const SizedBox(height: 10),
                  Text(
                    inGame
                        ? '${profiles[active]} has a seat in a game.'
                        : '${profiles[active]} has no game yet.',
                    key: const Key('profile-status'),
                    style: theme.statusStyle,
                  ),
                  if (inGame) ...[
                    const SizedBox(height: 10),
                    ExampleButton(
                      key: const Key('resume-button'),
                      label: 'Go to the game',
                      primary: true,
                      onPressed: busy ? null : onResume,
                    ),
                  ],
                ],
              ),
            ),
            const SizedBox(height: 12),
            ExamplePanel(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text('New game', style: theme.seatNoteStyle),
                  const SizedBox(height: 8),
                  ExampleButton(
                    key: const Key('open-game-button'),
                    label: 'Open a game for two',
                    onPressed: busy ? null : onOpenGame,
                  ),
                  if (invite != null) ...[
                    const SizedBox(height: 10),
                    Text(
                      'Give this invite to the other player:',
                      style: theme.statusStyle,
                    ),
                    const SizedBox(height: 6),
                    SelectableText(
                      invite,
                      key: const Key('invite-text'),
                      style: theme.previewStyle,
                    ),
                    const SizedBox(height: 8),
                    ExampleButton(
                      key: const Key('copy-invite-button'),
                      label: 'Copy the invite',
                      onPressed: onCopyInvite,
                    ),
                  ],
                ],
              ),
            ),
            const SizedBox(height: 12),
            ExamplePanel(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text('Join a game', style: theme.seatNoteStyle),
                  const SizedBox(height: 8),
                  ExampleField(
                    key: const Key('invite-field'),
                    controller: inviteField,
                    label: 'Invite',
                    lines: 3,
                  ),
                  const SizedBox(height: 10),
                  ExampleButton(
                    key: const Key('join-button'),
                    label: 'Join as ${profiles[active]}',
                    primary: !inGame,
                    onPressed: busy ? null : onJoin,
                  ),
                ],
              ),
            ),
            if (busy) ...[
              const SizedBox(height: 12),
              Text(
                'Asking the server…',
                key: const Key('lobby-busy'),
                style: theme.statusStyle,
                textAlign: TextAlign.center,
              ),
            ],
            if (message != null) ...[
              const SizedBox(height: 12),
              Text(
                message,
                key: const Key('lobby-message'),
                style: theme.warningStyle,
              ),
            ],
          ],
        ),
      ),
    );
  }
}
