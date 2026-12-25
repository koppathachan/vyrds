import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import 'bridge/bridge_backend.dart';
import 'bridge/game_bridge.dart';
import 'bridge/mapping.dart';
import 'screens/game_page.dart';
import 'screens/lobby_screen.dart';
import 'screens/settings_screen.dart';
import 'settings.dart';

/// A player on this device: a name, a root secret that lives only as long
/// as the app runs, and the seat it holds, if any.
class _Profile {
  _Profile(this.name);

  final String name;
  Uint8List? rootSecret;
  BridgeBackend? backend;
}

enum _Screen { settings, lobby, game }

/// The example app: settings, a lobby for two profiles, and the game
/// screen of `vyrds_ui` over a seat of the client crate.
class VyrdsExampleApp extends StatefulWidget {
  const VyrdsExampleApp({
    super.key,
    required this.bridge,
    this.settings,
    this.theme = VyrdsTheme.standard,
    this.onSeated,
  });

  final GameBridge bridge;

  /// The server to play on. With null the app asks before anything else.
  final ServerSettings? settings;
  final VyrdsTheme theme;

  /// Called each time a profile takes a seat, with the profile's index and
  /// the backend of its game. A test follows the game through it.
  final void Function(int profile, BridgeBackend backend)? onSeated;

  @override
  State<VyrdsExampleApp> createState() => _VyrdsExampleAppState();
}

class _VyrdsExampleAppState extends State<VyrdsExampleApp> {
  final List<_Profile> _profiles = [_Profile('Player 1'), _Profile('Player 2')];
  final TextEditingController _inviteField = TextEditingController();

  late ServerSettings? _settings = widget.settings;
  late _Screen _screen = _settings == null ? _Screen.settings : _Screen.lobby;
  Future<ServerLink>? _link;
  int _active = 0;
  String? _invite;
  String? _message;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    try {
      for (final profile in _profiles) {
        profile.rootSecret = widget.bridge.newRootSecret();
      }
    } on Object catch (error) {
      _message = describeError(error);
    }
  }

  @override
  void dispose() {
    for (final profile in _profiles) {
      profile.backend?.dispose();
    }
    _inviteField.dispose();
    super.dispose();
  }

  /// The link to the server of the settings, made at the first call and
  /// made again after a failure.
  Future<ServerLink> _connect(ServerSettings settings) {
    final link = _link ??= widget.bridge.connect(
      address: settings.address,
      certificatePem: settings.certificatePem,
    );
    return link.onError<Object>((error, stackTrace) {
      if (identical(_link, link)) _link = null;
      throw error;
    });
  }

  /// Runs one call to the server and shows why it failed, if it did.
  Future<void> _ask(Future<void> Function(ServerLink link) call) async {
    final settings = _settings;
    if (settings == null || _busy) return;
    setState(() {
      _busy = true;
      _message = null;
    });
    String? message;
    try {
      await call(await _connect(settings));
    } on Object catch (error) {
      message = describeError(error);
    }
    if (!mounted) return;
    setState(() {
      _busy = false;
      _message = message;
    });
  }

  Future<void> _openGame() => _ask((link) async {
    final invite = await link.openGame(players: _profiles.length);
    _invite = invite;
    _inviteField.text = invite;
  });

  Future<void> _join() => _ask((link) async {
    final index = _active;
    final profile = _profiles[index];
    final rootSecret = profile.rootSecret ??= widget.bridge.newRootSecret();
    final invite = widget.bridge.readInvite(_inviteField.text);
    final seat = await link.join(
      rootSecret: rootSecret,
      invite: invite,
      name: profile.name,
    );
    profile.backend?.dispose();
    final backend = profile.backend = BridgeBackend(seat);
    widget.onSeated?.call(index, backend);
    _screen = _Screen.game;
  });

  Future<void> _copyInvite() async {
    final invite = _invite;
    if (invite != null) await Clipboard.setData(ClipboardData(text: invite));
  }

  void _saveSettings(ServerSettings settings) {
    setState(() {
      if (settings != _settings) _link = null;
      _settings = settings;
      _message = null;
      _screen = _Screen.lobby;
    });
  }

  void _show(_Screen screen) => setState(() => _screen = screen);

  @override
  Widget build(BuildContext context) {
    final theme = widget.theme;
    return MaterialApp(
      title: 'Vyrds',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        brightness: Brightness.dark,
        scaffoldBackgroundColor: theme.ground,
        canvasColor: theme.ground,
        colorScheme: ColorScheme.dark(
          primary: theme.accent,
          onPrimary: theme.buttonPrimaryText,
          secondary: theme.accent,
          onSecondary: theme.buttonPrimaryText,
          surface: theme.panel,
          onSurface: theme.text,
          error: theme.warning,
          onError: theme.buttonPrimaryText,
        ),
        textSelectionTheme: TextSelectionThemeData(
          cursorColor: theme.accent,
          selectionColor: theme.cellHover,
          selectionHandleColor: theme.accent,
        ),
      ),
      home: VyrdsThemeScope(
        theme: theme,
        child: Material(color: theme.ground, child: _body()),
      ),
    );
  }

  Widget _body() {
    final settings = _settings;
    if (settings == null || _screen == _Screen.settings) {
      return SettingsScreen(
        current: settings,
        onSaved: _saveSettings,
        onCancelled: settings == null ? null : () => _show(_Screen.lobby),
      );
    }
    final profile = _profiles[_active];
    final backend = profile.backend;
    if (_screen == _Screen.game && backend != null) {
      return GamePage(
        key: ValueKey('game-of-profile-$_active'),
        profile: profile.name,
        backend: backend,
        onLobby: () => _show(_Screen.lobby),
      );
    }
    return LobbyScreen(
      profiles: [for (final profile in _profiles) profile.name],
      active: _active,
      inGame: backend != null,
      address: settings.address,
      invite: _invite,
      inviteField: _inviteField,
      message: _message,
      busy: _busy,
      onProfile: (index) => setState(() {
        _active = index;
        _message = null;
      }),
      onOpenGame: _openGame,
      onCopyInvite: _copyInvite,
      onJoin: _join,
      onResume: () => _show(_Screen.game),
      onSettings: () => _show(_Screen.settings),
    );
  }
}
