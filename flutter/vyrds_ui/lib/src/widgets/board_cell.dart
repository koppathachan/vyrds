import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import '../game_controller.dart';
import '../models/ruleset.dart';
import '../strings.dart';
import '../theme.dart';
import 'draggable_tile.dart';
import 'tile_face.dart';

/// One cell of the board: its ground, its bonus mark, and the tile on it,
/// played or waiting. An empty cell takes a dragged tile.
class BoardCell extends StatelessWidget {
  const BoardCell({
    super.key,
    required this.row,
    required this.col,
    required this.size,
    required this.ruleset,
    required this.controller,
    required this.onDrop,
  });

  final int row;
  final int col;
  final double size;
  final RulesetView ruleset;
  final GameController controller;

  /// Called when a tile is let go on this cell while it is empty.
  final void Function(int tileId, int row, int col) onDrop;

  @override
  Widget build(BuildContext context) {
    final bonus = ruleset.bonusAt(row, col);
    final isCentre = ruleset.isCentre(row, col);
    final gap = math.max(0.5, size * 0.03);
    final inner = size - 2 * gap;
    final played = controller.playedAt(row, col);
    final waiting = controller.waitingAt(row, col);

    final Widget content;
    if (played != null) {
      content = TileFace(
        key: ValueKey('board-tile-$row-$col'),
        size: inner,
        letter: played.letter,
        points: played.isBlank ? null : ruleset.pointsOf(played.letter),
        isBlank: played.isBlank,
        lastMove: controller.isLastMoveCell(row, col),
      );
    } else {
      content = DragTarget<int>(
        onWillAcceptWithDetails: (details) =>
            controller.canDropOn(details.data, row, col),
        onAcceptWithDetails: (details) => onDrop(details.data, row, col),
        builder: (context, candidates, rejected) => Stack(
          fit: StackFit.expand,
          children: [
            CellGround(
              bonus: bonus,
              isCentre: isCentre,
              size: inner,
              hovered: candidates.isNotEmpty,
            ),
            if (waiting != null)
              DraggableTile(
                key: ValueKey('waiting-tile-$row-$col'),
                tileId: waiting.id,
                size: inner,
                enabled: controller.canMove,
                letter: waiting.letter,
                points: waiting.isBlank
                    ? null
                    : ruleset.pointsOf(waiting.letter),
                isBlank: waiting.isBlank,
                waiting: true,
                onTap: () => controller.returnToRack(waiting.id),
              ),
          ],
        ),
      );
    }

    return Semantics(
      label: [
        VyrdsStrings.cellLabel(row, col),
        if (isCentre) VyrdsStrings.centreCell,
        if (bonus.isBonus) VyrdsStrings.bonusLabel(bonus),
      ].join(', '),
      child: SizedBox.square(
        dimension: size,
        child: Padding(padding: EdgeInsets.all(gap), child: content),
      ),
    );
  }
}

/// The ground of an empty cell: its colour, the ring of the centre cell and
/// the mark of a bonus cell.
class CellGround extends StatelessWidget {
  const CellGround({
    super.key,
    required this.bonus,
    required this.isCentre,
    required this.size,
    this.hovered = false,
  });

  final CellBonusView bonus;
  final bool isCentre;
  final double size;

  /// A dragged tile is above the cell and may be dropped on it.
  final bool hovered;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final radius = BorderRadius.circular(size * 0.1);
    return DecoratedBox(
      decoration: BoxDecoration(
        color: theme.cellColour(bonus),
        borderRadius: radius,
      ),
      child: DecoratedBox(
        position: DecorationPosition.foreground,
        decoration: BoxDecoration(
          color: hovered ? theme.cellHover : null,
          borderRadius: radius,
        ),
        child: Stack(
          fit: StackFit.expand,
          children: [
            if (isCentre) CentreRing(bonus: bonus, size: size),
            if (bonus.isBonus)
              BonusMark(bonus: bonus, size: size, inRing: isCentre),
          ],
        ),
      ),
    );
  }
}

/// The plain ring that marks the centre cell.
class CentreRing extends StatelessWidget {
  const CentreRing({super.key, required this.bonus, required this.size});

  final CellBonusView bonus;
  final double size;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return Padding(
      padding: EdgeInsets.all(size * 0.06),
      child: DecoratedBox(
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          border: Border.all(
            color: theme.markColour(bonus),
            width: math.max(1, size * 0.05),
          ),
        ),
      ),
    );
  }
}

/// The mark of a bonus cell: `2×L`, `3×L`, `2×W` or `3×W`.
class BonusMark extends StatelessWidget {
  const BonusMark({
    super.key,
    required this.bonus,
    required this.size,
    this.inRing = false,
  });

  final CellBonusView bonus;
  final double size;

  /// The mark stands inside the centre ring and must leave it room.
  final bool inRing;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return ExcludeSemantics(
      child: Padding(
        padding: EdgeInsets.all(size * (inRing ? 0.2 : 0.06)),
        child: FittedBox(
          fit: BoxFit.scaleDown,
          child: Text(
            VyrdsStrings.bonusMark(bonus),
            textAlign: TextAlign.center,
            style: theme.bonusMarkStyle(bonus, size),
            textScaler: TextScaler.noScaling,
          ),
        ),
      ),
    );
  }
}
