import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import '../game_controller.dart';
import '../models/ruleset.dart';
import '../theme.dart';
import 'board_cell.dart';

/// The board, as large as the space allows with square cells.
///
/// Its size and its bonus cells come from [ruleset].
class BoardView extends StatelessWidget {
  const BoardView({
    super.key,
    required this.ruleset,
    required this.controller,
    required this.onDrop,
  });

  static const double _edge = 3;

  final RulesetView ruleset;
  final GameController controller;
  final void Function(int tileId, int row, int col) onDrop;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final rows = ruleset.rows;
    final cols = ruleset.cols;
    if (rows == 0 || cols == 0) return const SizedBox.shrink();
    return LayoutBuilder(
      builder: (context, constraints) {
        final byWidth = (constraints.maxWidth - 2 * _edge) / cols;
        final byHeight = (constraints.maxHeight - 2 * _edge) / rows;
        final cell = math.max(0.0, math.min(byWidth, byHeight));
        return Container(
          padding: const EdgeInsets.all(_edge),
          decoration: BoxDecoration(
            color: theme.boardGround,
            borderRadius: BorderRadius.circular(6),
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              for (var row = 0; row < rows; row++)
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    for (var col = 0; col < cols; col++)
                      BoardCell(
                        key: ValueKey('cell-$row-$col'),
                        row: row,
                        col: col,
                        size: cell,
                        ruleset: ruleset,
                        controller: controller,
                        onDrop: onDrop,
                      ),
                  ],
                ),
            ],
          ),
        );
      },
    );
  }
}
