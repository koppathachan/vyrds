import 'package:flutter/widgets.dart';

import '../game_controller.dart';
import '../models/snapshot.dart';
import '../strings.dart';
import '../theme.dart';

/// What the preview line says, and whether it is a reason for a refusal.
typedef PreviewMessage = ({String text, bool isWarning});

/// The message for the state of [controller]: the reason the last move was
/// refused, else the preview of the waiting tiles, else a hint.
PreviewMessage previewMessage(GameController controller) {
  final snapshot = controller.snapshot;
  final refusal = controller.refusal;
  if (refusal != null) return (text: describeRefusal(refusal), isWarning: true);
  if (controller.busy) return (text: VyrdsStrings.sending, isWarning: false);
  if (snapshot == null) return (text: '', isWarning: false);
  if (!controller.hasWaiting) {
    return (text: _idle(snapshot), isWarning: false);
  }
  if (controller.previewPending) {
    return (text: VyrdsStrings.checking, isWarning: false);
  }
  final preview = controller.preview;
  if (preview == null) {
    return (text: VyrdsStrings.readyToPlay, isWarning: false);
  }
  final previewRefusal = preview.refusal;
  if (previewRefusal != null) {
    return (text: describeRefusal(previewRefusal), isWarning: true);
  }
  final score = preview.score;
  final ruleset = snapshot.ruleset;
  final wholeRack =
      ruleset.allTilesBonus > 0 &&
      controller.placements.length == ruleset.rackSize;
  final notes = [
    if (wholeRack) VyrdsStrings.withAllTilesBonus(ruleset.allTilesBonus),
    if (!preview.wordsChecked) VyrdsStrings.wordsNotChecked,
  ];
  final head = score == null
      ? VyrdsStrings.readyToPlay
      : VyrdsStrings.previewScore(score, [
          for (final word in preview.words) word.word,
        ]);
  return (
    text: notes.isEmpty ? head : '$head. ${notes.join(' ')}',
    isWarning: false,
  );
}

String _idle(GameSnapshot snapshot) {
  if (snapshot.isMyTurn) return VyrdsStrings.dragHint;
  final seat = snapshot.toMove;
  final name = seat >= 0 && seat < snapshot.seats.length
      ? snapshot.seats[seat].name
      : null;
  return VyrdsStrings.waitingFor(VyrdsStrings.seatName(name, seat));
}

/// The line between the board and the rack: the score of the waiting move,
/// or the reason it is refused.
class PreviewLine extends StatelessWidget {
  const PreviewLine({super.key, required this.controller});

  final GameController controller;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final message = previewMessage(controller);
    return SizedBox(
      height: 54,
      child: Center(
        child: Semantics(
          liveRegion: true,
          child: Text(
            message.text,
            key: const Key('preview-line'),
            style: message.isWarning
                ? theme.warningStyle
                : controller.hasWaiting
                ? theme.previewStyle
                : theme.statusStyle,
            textAlign: TextAlign.center,
            maxLines: 3,
            overflow: TextOverflow.ellipsis,
          ),
        ),
      ),
    );
  }
}
