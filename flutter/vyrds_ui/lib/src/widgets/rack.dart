import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import '../game_controller.dart';
import '../models/ruleset.dart';
import '../strings.dart';
import '../theme.dart';
import 'draggable_tile.dart';

/// The seat's rack. A tile that waits on the board leaves its place empty,
/// and comes back to it when it is dropped anywhere on the rack.
class RackView extends StatelessWidget {
  const RackView({super.key, required this.ruleset, required this.controller});

  static const double _maxTile = 52;
  static const double _gap = 4;
  static const double _padding = 8;

  final RulesetView ruleset;
  final GameController controller;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final rack = controller.rack;
    final places = math.max(rack.length, ruleset.rackSize);
    return Semantics(
      label: VyrdsStrings.rackLabel,
      container: true,
      child: DragTarget<int>(
        key: const Key('rack'),
        onWillAcceptWithDetails: (details) =>
            controller.canMove && controller.isWaiting(details.data),
        onAcceptWithDetails: (details) => controller.returnToRack(details.data),
        builder: (context, candidates, rejected) => Container(
          padding: const EdgeInsets.all(_padding),
          decoration: BoxDecoration(
            color: theme.panel,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(
              color: candidates.isEmpty ? theme.panelEdge : theme.waitingEdge,
            ),
          ),
          child: LayoutBuilder(
            builder: (context, constraints) {
              final tile = math.min(
                _maxTile,
                constraints.maxWidth / math.max(1, places) - _gap,
              );
              return SizedBox(
                height: tile,
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    for (var place = 0; place < rack.length; place++)
                      Padding(
                        padding: const EdgeInsets.symmetric(
                          horizontal: _gap / 2,
                        ),
                        child: controller.isWaiting(rack[place].id)
                            ? RackGap(
                                key: ValueKey('rack-gap-$place'),
                                size: tile,
                              )
                            : DraggableTile(
                                key: ValueKey('rack-tile-$place'),
                                tileId: rack[place].id,
                                size: tile,
                                enabled: controller.canMove,
                                letter: rack[place].tile.letter,
                                points: _points(rack[place].tile.letter),
                                isBlank: rack[place].tile.isBlank,
                              ),
                      ),
                  ],
                ),
              );
            },
          ),
        ),
      ),
    );
  }

  int? _points(String? letter) =>
      letter == null ? null : ruleset.pointsOf(letter);
}

/// The empty place of a rack tile that waits on the board.
class RackGap extends StatelessWidget {
  const RackGap({super.key, required this.size});

  final double size;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return Semantics(
      label: VyrdsStrings.emptyRackPlace,
      child: Container(
        width: size,
        height: size,
        decoration: BoxDecoration(
          color: theme.rackGap,
          borderRadius: BorderRadius.circular(size * 0.16),
        ),
      ),
    );
  }
}
