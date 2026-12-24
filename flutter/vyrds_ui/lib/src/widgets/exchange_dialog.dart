import 'package:flutter/widgets.dart';

import '../game_controller.dart';
import '../models/ruleset.dart';
import '../strings.dart';
import '../theme.dart';
import 'dialog_frame.dart';
import 'tile_face.dart';

/// Lets the seat pick the tiles of [rack] to exchange. Completes with the ids
/// of the picked tiles, or null when the dialog was cancelled.
Future<List<int>?> chooseExchange(
  BuildContext context, {
  required VyrdsTheme theme,
  required RulesetView ruleset,
  required List<HeldTile> rack,
}) {
  return showVyrdsDialog<List<int>>(
    context,
    theme: theme,
    builder: (context) => ExchangePicker(ruleset: ruleset, rack: rack),
  );
}

/// The picker of the exchange dialog: every rack tile, tapped to choose it.
class ExchangePicker extends StatefulWidget {
  const ExchangePicker({super.key, required this.ruleset, required this.rack});

  final RulesetView ruleset;
  final List<HeldTile> rack;

  @override
  State<ExchangePicker> createState() => _ExchangePickerState();
}

class _ExchangePickerState extends State<ExchangePicker> {
  final Set<int> _picked = {};

  void _toggle(int tileId) {
    setState(() {
      if (!_picked.remove(tileId)) _picked.add(tileId);
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final rack = widget.rack;
    return DialogFrame(
      title: VyrdsStrings.exchangeTitle,
      confirmLabel: VyrdsStrings.exchangeConfirm(_picked.length),
      onConfirm: _picked.isEmpty
          ? null
          : () => Navigator.of(context).pop([
              for (final held in rack)
                if (_picked.contains(held.id)) held.id,
            ]),
      body: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(VyrdsStrings.exchangeBody, style: theme.dialogBodyStyle),
          const SizedBox(height: 12),
          Wrap(
            alignment: WrapAlignment.center,
            spacing: 6,
            runSpacing: 6,
            children: [
              for (var place = 0; place < rack.length; place++)
                Semantics(
                  button: true,
                  child: GestureDetector(
                    key: ValueKey('exchange-tile-$place'),
                    onTap: () => _toggle(rack[place].id),
                    child: TileFace(
                      size: 38,
                      letter: rack[place].tile.letter,
                      points: _points(rack[place].tile.letter),
                      isBlank: rack[place].tile.isBlank,
                      selected: _picked.contains(rack[place].id),
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }

  int? _points(String? letter) =>
      letter == null ? null : widget.ruleset.pointsOf(letter);
}
