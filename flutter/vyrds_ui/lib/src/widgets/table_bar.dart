import 'package:flutter/widgets.dart';

import '../models/snapshot.dart';
import '../strings.dart';
import '../theme.dart';

/// The table: every seat with its name and score, whose turn it is, and the
/// number of tiles in the bag.
class TableBar extends StatelessWidget {
  const TableBar({super.key, required this.snapshot});

  final GameSnapshot snapshot;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final active = snapshot.phase == GamePhase.active;
    final finalScores = snapshot.phase == GamePhase.ended
        ? snapshot.result?.finalScores
        : null;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            for (var seat = 0; seat < snapshot.seats.length; seat++)
              Expanded(
                child: Padding(
                  padding: EdgeInsets.only(left: seat == 0 ? 0 : 6),
                  child: SeatChip(
                    key: ValueKey('seat-$seat'),
                    name: VyrdsStrings.seatName(
                      snapshot.seats[seat].name,
                      seat,
                    ),
                    score: finalScores != null && seat < finalScores.length
                        ? finalScores[seat]
                        : snapshot.seats[seat].score,
                    joined: snapshot.seats[seat].joined,
                    isYou: snapshot.isOwnSeat(seat),
                    toMove: active && seat == snapshot.toMove,
                  ),
                ),
              ),
          ],
        ),
        const SizedBox(height: 6),
        Row(
          children: [
            Expanded(
              child: Text(
                _turn(),
                key: const Key('turn-line'),
                style: snapshot.isMyTurn ? theme.turnStyle : theme.statusStyle,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            Semantics(
              label: VyrdsStrings.bagLabel(snapshot.bagCount),
              child: ExcludeSemantics(
                child: Text(
                  VyrdsStrings.bag(snapshot.bagCount),
                  key: const Key('bag-count'),
                  style: theme.statusStyle,
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }

  String _turn() {
    switch (snapshot.phase) {
      case GamePhase.waiting:
        return '';
      case GamePhase.ended:
        return VyrdsStrings.gameOver;
      case GamePhase.active:
        if (snapshot.isMyTurn) return VyrdsStrings.yourTurn;
        final seat = snapshot.toMove;
        final name = seat >= 0 && seat < snapshot.seats.length
            ? snapshot.seats[seat].name
            : null;
        return VyrdsStrings.turnOf(VyrdsStrings.seatName(name, seat));
    }
  }
}

/// One seat of the table bar.
class SeatChip extends StatelessWidget {
  const SeatChip({
    super.key,
    required this.name,
    required this.score,
    required this.joined,
    required this.isYou,
    required this.toMove,
  });

  final String name;
  final int score;
  final bool joined;
  final bool isYou;
  final bool toMove;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final note = !joined
        ? VyrdsStrings.openSeat
        : isYou
        ? VyrdsStrings.you
        : null;
    return Semantics(
      label: VyrdsStrings.seatLabel(
        name: name,
        score: score,
        isYou: isYou,
        toMove: toMove,
      ),
      container: true,
      child: ExcludeSemantics(
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
          decoration: BoxDecoration(
            color: theme.panel,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(
              color: toMove ? theme.accent : theme.panelEdge,
              width: toMove ? 2 : 1,
            ),
          ),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      name,
                      style: theme.seatNameStyle,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                    if (note != null)
                      Text(note, style: theme.seatNoteStyle, maxLines: 1),
                  ],
                ),
              ),
              const SizedBox(width: 6),
              if (joined) Text('$score', style: theme.seatScoreStyle),
            ],
          ),
        ),
      ),
    );
  }
}
