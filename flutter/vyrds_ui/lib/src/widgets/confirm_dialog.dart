import 'package:flutter/widgets.dart';

import '../theme.dart';
import 'dialog_frame.dart';

/// Asks before a move that cannot be taken back. Completes with true only
/// when the confirming button was pressed.
Future<bool> confirmMove(
  BuildContext context, {
  required VyrdsTheme theme,
  required String title,
  required String body,
  required String confirmLabel,
}) async {
  final confirmed = await showVyrdsDialog<bool>(
    context,
    theme: theme,
    builder: (context) => DialogFrame(
      title: title,
      body: Text(body, style: theme.dialogBodyStyle),
      confirmLabel: confirmLabel,
      onConfirm: () => Navigator.of(context).pop(true),
    ),
  );
  return confirmed ?? false;
}
