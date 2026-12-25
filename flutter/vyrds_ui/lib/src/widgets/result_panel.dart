import 'package:flutter/widgets.dart';

import '../models/moves.dart';
import '../models/snapshot.dart';
import '../strings.dart';
import '../theme.dart';

/// The end of a game: who won, who resigned, and every final score.
class ResultPanel extends StatelessWidget {
  const ResultPanel({super.key, required this.snapshot});

  final GameSnapshot snapshot;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final result = snapshot.result;
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: theme.panel,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: theme.panelEdge),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            result == null ? VyrdsStrings.gameOver : _headline(result),
            key: const Key('result-headline'),
            style: theme.messageStyle,
            textAlign: TextAlign.center,
          ),
          if (result != null) ...[
            for (final detail in _details(result))
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Text(
                  detail,
                  style: theme.statusStyle,
                  textAlign: TextAlign.center,
                ),
              ),
            const SizedBox(height: 10),
            Text(VyrdsStrings.finalScores, style: theme.seatNoteStyle),
            for (var seat = 0; seat < result.finalScores.length; seat++)
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Row(
                  key: ValueKey('final-score-$seat'),
                  children: [
                    Expanded(
                      child: Text(
                        _name(seat),
                        style: theme.seatNameStyle,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    Text(
                      '${result.finalScores[seat]}',
                      style: theme.seatScoreStyle,
                    ),
                  ],
                ),
              ),
          ],
        ],
      ),
    );
  }

  String _name(int seat) => VyrdsStrings.seatName(
    seat >= 0 && seat < snapshot.seats.length
        ? snapshot.seats[seat].name
        : null,
    seat,
  );

  String _headline(GameOutcome result) {
    final winners = result.winners.map(_name).toList();
    return switch (winners.length) {
      0 => VyrdsStrings.noWinner,
      1 => VyrdsStrings.wins(winners.single),
      _ => VyrdsStrings.sharedWin(winners),
    };
  }

  List<String> _details(GameOutcome result) {
    final resigned = result.resigned;
    final wentOut = result.wentOut;
    return [
      if (resigned != null) VyrdsStrings.resigned(_name(resigned)),
      if (wentOut != null) VyrdsStrings.wentOut(_name(wentOut)),
    ];
  }
}
