import 'dart:math' as math;

import 'package:flutter/widgets.dart';

import '../strings.dart';
import '../theme.dart';

/// One tile: a graphite face, its letter, and its points at the top right.
///
/// A blank shows its letter in outline and no points; a blank that has no
/// letter yet shows an empty face.
class TileFace extends StatelessWidget {
  const TileFace({
    super.key,
    required this.size,
    this.letter,
    this.points,
    this.isBlank = false,
    this.waiting = false,
    this.lastMove = false,
    this.selected = false,
  });

  final double size;
  final String? letter;
  final int? points;
  final bool isBlank;

  /// On the board and not played yet: drawn with a bright edge.
  final bool waiting;

  /// Part of the last move: drawn with a paler edge.
  final bool lastMove;

  /// Chosen in a picker.
  final bool selected;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final letter = this.letter;
    final points = isBlank ? null : this.points;
    final marked = waiting || selected;
    return Semantics(
      label: _label(letter, points),
      container: true,
      selected: selected ? true : null,
      child: ExcludeSemantics(
        child: Container(
          width: size,
          height: size,
          decoration: BoxDecoration(
            color: theme.tileFace,
            borderRadius: BorderRadius.circular(size * 0.16),
            border: Border.all(
              color: selected
                  ? theme.accent
                  : theme.tileEdgeColour(waiting: waiting, lastMove: lastMove),
              width: marked
                  ? math.max(1.5, size * 0.07)
                  : math.max(1, size * 0.035),
            ),
          ),
          child: Stack(
            children: [
              if (letter != null)
                Align(
                  alignment: const Alignment(-0.12, 0.35),
                  child: Text(
                    letter,
                    key: const Key('tile-letter'),
                    style: isBlank
                        ? theme.blankLetterStyle(size)
                        : theme.tileLetterStyle(size),
                    textScaler: TextScaler.noScaling,
                  ),
                ),
              if (points != null)
                Positioned(
                  top: size * 0.04,
                  right: size * 0.07,
                  child: Text(
                    '$points',
                    key: const Key('tile-points'),
                    style: theme.tilePointsStyle(size),
                    textScaler: TextScaler.noScaling,
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  String _label(String? letter, int? points) {
    if (letter == null) return VyrdsStrings.blankTile;
    if (waiting) return VyrdsStrings.waitingTileLabel(letter);
    return VyrdsStrings.tileLabel(letter, points);
  }
}
