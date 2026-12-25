import 'package:flutter/widgets.dart';

import '../strings.dart';
import '../theme.dart';
import 'dialog_frame.dart';
import 'tile_face.dart';

/// Asks which of [letters] a blank stands for. Completes with the letter, or
/// null when the dialog was cancelled.
Future<String?> chooseBlankLetter(
  BuildContext context, {
  required VyrdsTheme theme,
  required List<String> letters,
}) {
  return showVyrdsDialog<String>(
    context,
    theme: theme,
    builder: (context) => DialogFrame(
      title: VyrdsStrings.blankTitle,
      body: Wrap(
        alignment: WrapAlignment.center,
        spacing: 6,
        runSpacing: 6,
        children: [
          for (final letter in letters)
            Semantics(
              button: true,
              child: GestureDetector(
                key: ValueKey('blank-letter-$letter'),
                onTap: () => Navigator.of(context).pop(letter),
                child: TileFace(size: 40, letter: letter, isBlank: true),
              ),
            ),
        ],
      ),
    ),
  );
}
