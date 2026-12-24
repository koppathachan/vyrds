import 'package:flutter/widgets.dart';

import '../theme.dart';
import 'tile_face.dart';

/// A tile that can be picked up at once and carried to a cell or to the rack.
///
/// The drag carries [tileId]. The tile lands where the finger is, and is drawn
/// above the finger while it is carried.
class DraggableTile extends StatelessWidget {
  const DraggableTile({
    super.key,
    required this.tileId,
    required this.size,
    required this.enabled,
    this.letter,
    this.points,
    this.isBlank = false,
    this.waiting = false,
    this.onTap,
  });

  /// The size of the tile while it is carried.
  static const double carriedSize = 52;

  final int tileId;
  final double size;

  /// False when the tile must stay where it is.
  final bool enabled;
  final String? letter;
  final int? points;
  final bool isBlank;
  final bool waiting;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return GestureDetector(
      onTap: onTap,
      child: Draggable<int>(
        data: tileId,
        maxSimultaneousDrags: enabled ? 1 : 0,
        dragAnchorStrategy: _anchor,
        feedback: VyrdsThemeScope(
          theme: theme,
          child: DefaultTextStyle(
            style: DefaultTextStyle.of(context).style,
            child: TileFace(
              size: carriedSize,
              letter: letter,
              points: points,
              isBlank: isBlank,
              waiting: true,
            ),
          ),
        ),
        childWhenDragging: SizedBox.square(dimension: size),
        child: TileFace(
          size: size,
          letter: letter,
          points: points,
          isBlank: isBlank,
          waiting: waiting,
        ),
      ),
    );
  }

  static Offset _anchor(
    Draggable<Object> draggable,
    BuildContext context,
    Offset position,
  ) => const Offset(carriedSize / 2, carriedSize * 0.8);
}
