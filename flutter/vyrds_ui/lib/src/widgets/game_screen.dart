import 'package:flutter/material.dart';

import '../game_controller.dart';
import '../models/game_backend.dart';
import '../models/snapshot.dart';
import '../strings.dart';
import '../theme.dart';
import 'action_bar.dart';
import 'blank_letter_dialog.dart';
import 'board.dart';
import 'confirm_dialog.dart';
import 'exchange_dialog.dart';
import 'preview_line.dart';
import 'rack.dart';
import 'result_panel.dart';
import 'table_bar.dart';

/// The game screen of Vyrds: one seat in one game, as [backend] gives it.
///
/// It needs a `Navigator` above it for its dialogs, as any app widget gives.
class VyrdsGameScreen extends StatefulWidget {
  const VyrdsGameScreen({
    super.key,
    required this.backend,
    this.theme = VyrdsTheme.standard,
  });

  final GameBackend backend;
  final VyrdsTheme theme;

  @override
  State<VyrdsGameScreen> createState() => _VyrdsGameScreenState();
}

class _VyrdsGameScreenState extends State<VyrdsGameScreen> {
  late GameController _controller;

  @override
  void initState() {
    super.initState();
    _controller = GameController(widget.backend);
  }

  @override
  void didUpdateWidget(VyrdsGameScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!identical(oldWidget.backend, widget.backend)) {
      _controller.dispose();
      _controller = GameController(widget.backend);
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _onDrop(int tileId, int row, int col) async {
    final controller = _controller;
    final snapshot = controller.snapshot;
    if (snapshot == null) return;
    if (!controller.needsLetter(tileId)) {
      controller.place(tileId, row, col);
      return;
    }
    final letter = await chooseBlankLetter(
      context,
      theme: widget.theme,
      letters: snapshot.ruleset.letters,
    );
    if (letter != null) controller.place(tileId, row, col, letter: letter);
  }

  Future<void> _onExchange() async {
    final controller = _controller;
    final snapshot = controller.snapshot;
    if (snapshot == null) return;
    controller.recall();
    final picked = await chooseExchange(
      context,
      theme: widget.theme,
      ruleset: snapshot.ruleset,
      rack: controller.rack,
    );
    if (picked != null) await controller.exchange(picked);
  }

  Future<void> _onPass() async {
    final controller = _controller;
    final confirmed = await confirmMove(
      context,
      theme: widget.theme,
      title: VyrdsStrings.passTitle,
      body: VyrdsStrings.passBody,
      confirmLabel: VyrdsStrings.pass,
    );
    if (confirmed) await controller.pass();
  }

  Future<void> _onResign() async {
    final controller = _controller;
    final confirmed = await confirmMove(
      context,
      theme: widget.theme,
      title: VyrdsStrings.resignTitle,
      body: VyrdsStrings.resignBody,
      confirmLabel: VyrdsStrings.resign,
    );
    if (confirmed) await controller.resign();
  }

  @override
  Widget build(BuildContext context) {
    final theme = widget.theme;
    return VyrdsThemeScope(
      theme: theme,
      child: Material(
        color: theme.ground,
        child: SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(8),
            child: ListenableBuilder(
              listenable: _controller,
              builder: (context, _) {
                final snapshot = _controller.snapshot;
                if (snapshot == null) {
                  return Center(
                    child: Text(
                      VyrdsStrings.loading,
                      key: const Key('loading-message'),
                      style: theme.messageStyle,
                    ),
                  );
                }
                return Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    TableBar(snapshot: snapshot),
                    const SizedBox(height: 8),
                    Expanded(
                      child: Align(
                        alignment: Alignment.topCenter,
                        child: BoardView(
                          key: const Key('board'),
                          ruleset: snapshot.ruleset,
                          controller: _controller,
                          onDrop: _onDrop,
                        ),
                      ),
                    ),
                    ..._below(snapshot, theme),
                  ],
                );
              },
            ),
          ),
        ),
      ),
    );
  }

  List<Widget> _below(GameSnapshot snapshot, VyrdsTheme theme) {
    final controller = _controller;
    switch (snapshot.phase) {
      case GamePhase.waiting:
        return [
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 24),
            child: Text(
              VyrdsStrings.waitingForPlayers,
              key: const Key('waiting-message'),
              style: theme.messageStyle,
              textAlign: TextAlign.center,
            ),
          ),
        ];
      case GamePhase.active:
        if (snapshot.watching) {
          return [
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 24),
              child: Text(
                VyrdsStrings.watching,
                key: const Key('watching-message'),
                style: theme.messageStyle,
                textAlign: TextAlign.center,
              ),
            ),
          ];
        }
        return [
          PreviewLine(controller: controller),
          RackView(ruleset: snapshot.ruleset, controller: controller),
          const SizedBox(height: 10),
          ActionBar(
            onRecall: controller.canRecall ? controller.recall : null,
            onShuffle: controller.canShuffle ? controller.shuffle : null,
            onPlay: controller.canPlay ? controller.play : null,
            onExchange: controller.canExchange ? _onExchange : null,
            onPass: controller.canPass ? _onPass : null,
            onResign: controller.canResign ? _onResign : null,
          ),
        ];
      case GamePhase.ended:
        return [
          const SizedBox(height: 10),
          ResultPanel(key: const Key('result-panel'), snapshot: snapshot),
        ];
    }
  }
}
